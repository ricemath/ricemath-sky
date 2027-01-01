// Copyright (c) 2026 Kevin J. Rice
//! The pyo3 extension module `pyrmathsky._native_pyo3`.
//!
//! This part holds the exception classes. They have the names, bases, fields and status
//! numbers of `python/pyrmathsky/_errors.py`, and a Rust [`Error`] maps to the class that the
//! ctypes layer raises for the same C status. The public functions come in a later part.
#![forbid(unsafe_code)]

use core::cell::RefCell;

use pyo3::IntoPyObjectExt;
use pyo3::exceptions::PyTypeError;
use pyo3::exceptions::{PyArithmeticError, PyException, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_sky::Error;

mod keep;

/// C status of an input that is not valid (`RM_SKY_INVALID_INPUT`).
const INVALID_INPUT: i32 = 1;
/// C status of a valid input with no value (`RM_SKY_NO_VALUE`).
const NO_VALUE: i32 = 2;
/// C status of an iteration that did not converge (`RM_SKY_NO_CONVERGENCE`).
const NO_CONVERGENCE: i32 = 3;
/// C status of an error kind that this layer does not know (`RM_SKY_UNKNOWN_ERROR`).
const UNKNOWN_ERROR: i32 = 6;

/// The kind name of a status, as `rm_sky_error_kind_name` gives it.
fn kind_name(code: i32) -> &'static str {
    match code & 255 {
        0 => "ok",
        INVALID_INPUT => "invalid_input",
        NO_VALUE => "no_value",
        NO_CONVERGENCE => "no_convergence",
        4 => "null_pointer",
        5 => "panic",
        UNKNOWN_ERROR => "unknown_error",
        _ => "unknown",
    }
}

/// The C code of `e`: the kind, plus `256 * (k + 1)` when the error names input `k`.
fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => {
            let extra = inputs
                .iter()
                .position(|n| n == name)
                .and_then(|k| i32::try_from(k).ok())
                .map_or(0, |k| 256 * (k + 1));
            INVALID_INPUT + extra
        }
        Error::NoValue { .. } => NO_VALUE,
        Error::NoConvergence { .. } => NO_CONVERGENCE,
        _ => UNKNOWN_ERROR,
    }
}

/// The field name and reason text of `e`.
fn field_and_reason(e: &Error) -> (&'static str, &'static str) {
    match e {
        Error::InvalidInput { name, reason } => (name, reason),
        Error::NoValue { reason } | Error::NoConvergence { reason } => ("", reason),
        _ => ("", ""),
    }
}

/// Makes the class `name` with `bases`, and the status number `status` when it has one.
fn make_class<'py>(
    py: Python<'py>,
    name: &str,
    bases: &Bound<'py, PyTuple>,
    status: Option<i32>,
) -> PyResult<Bound<'py, PyAny>> {
    let body = PyDict::new(py);
    body.set_item("__module__", "pyrmathsky._native_pyo3")?;
    if let Some(s) = status {
        body.set_item("status", s)?;
    }
    py.get_type::<PyType>().call1((name, bases, body))
}

/// The class of the module `m` for the C status `code`: `SkyError` when the kind has no class.
fn class_of<'py>(m: &Bound<'py, PyModule>, code: i32) -> PyResult<Bound<'py, PyAny>> {
    let name = match code & 255 {
        INVALID_INPUT => "InvalidInputError",
        NO_VALUE => "NoValueError",
        NO_CONVERGENCE => "NoConvergenceError",
        _ => "SkyError",
    };
    m.getattr(name)
}

/// The Python exception for the Rust error `e` of a call with the argument names `inputs`.
fn to_py_err(m: &Bound<'_, PyModule>, e: &Error, inputs: &[&str]) -> PyResult<PyErr> {
    let code = error_code(e, inputs);
    let (field, reason) = field_and_reason(e);
    let kind = kind_name(code);
    let instance = class_of(m, code)?.call1((format!("{kind}: {field}: {reason}"),))?;
    instance.setattr("code", code)?;
    instance.setattr("kind", code & 255)?;
    instance.setattr("kind_name", kind)?;
    instance.setattr("position", ((code >> 8) - 1).max(-1))?;
    instance.setattr("field", field)?;
    instance.setattr("reason", reason)?;
    Ok(PyErr::from_value(instance))
}

/// Test hook: the class for the C status `code`.
#[pyfunction(pass_module)]
#[pyo3(name = "_class_for_status")]
fn class_for_status<'py>(module: &Bound<'py, PyModule>, code: i32) -> PyResult<Bound<'py, PyAny>> {
    class_of(module, code)
}

/// Test hook: raises the Python exception of a Rust error of C status `kind` (1, 2 or 3).
/// An invalid input names the argument `"latitude"` of the inputs `["jd_utc", "latitude"]`.
#[pyfunction(pass_module)]
#[pyo3(name = "_raise_rust_error")]
fn raise_rust_error(module: &Bound<'_, PyModule>, kind: i32) -> PyResult<()> {
    let e = match kind {
        INVALID_INPUT => Error::InvalidInput {
            name: "latitude",
            reason: "must be finite and in [-pi/2, pi/2]",
        },
        NO_VALUE => Error::NoValue {
            reason: "no finite value",
        },
        NO_CONVERGENCE => Error::NoConvergence {
            reason: "step limit reached",
        },
        _ => return Err(PyValueError::new_err("kind must be 1, 2 or 3")),
    };
    Err(to_py_err(module, &e, &["jd_utc", "latitude"])?)
}

/// Defines a Python function over a crate function of `f64` inputs. The GIL is released
/// around the call, and the result goes through `$conv` to a Python object.
macro_rules! math {
    ($doc:literal, $name:ident, $path:path, $conv:expr, ($($arg:ident),+)) => {
        #[doc = $doc]
        #[pyfunction(pass_module)]
        #[pyo3(signature = ($($arg),+))]
        fn $name(module: &Bound<'_, PyModule>, $($arg: f64),+) -> PyResult<Py<PyAny>> {
            let py = module.py();
            match py.detach(|| $path($($arg),+)) {
                Ok(v) => ($conv)(v).into_py_any(py),
                Err(e) => Err(to_py_err(module, &e, &[$(stringify!($arg)),+])?),
            }
        }
    };
}

/// The value unchanged (a scalar result).
fn scalar(v: f64) -> f64 {
    v
}

/// The value of an unsigned integer result.
fn scalar_u32(v: u32) -> u32 {
    v
}

/// The fields of a calendar date.
fn calendar(v: ricemath_sky::CalendarDate) -> (i32, u32, f64) {
    (v.year, v.month, v.day)
}

/// The fields of a nutation.
fn nutation_fields(v: ricemath_sky::Nutation) -> (f64, f64) {
    (v.longitude, v.obliquity)
}

/// The fields of an equatorial direction.
fn equatorial(v: ricemath_sky::Equatorial) -> (f64, f64) {
    (v.right_ascension, v.declination)
}

/// The fields of a horizontal direction.
fn horizontal(v: ricemath_sky::Horizontal) -> (f64, f64) {
    (v.azimuth, v.altitude)
}

/// The fields of a Sun position.
fn sun(v: ricemath_sky::SunPosition) -> (f64, f64, f64, f64, f64) {
    (
        v.true_longitude,
        v.apparent_longitude,
        v.distance,
        v.right_ascension,
        v.declination,
    )
}

/// The fields of a Moon position.
fn moon(v: ricemath_sky::MoonPosition) -> (f64, f64, f64, f64, f64, f64, f64) {
    (
        v.longitude,
        v.latitude,
        v.distance,
        v.parallax,
        v.apparent_longitude,
        v.right_ascension,
        v.declination,
    )
}

/// The fields of an observer position.
fn observer(v: ricemath_sky::ObserverPosition) -> (f64, f64) {
    (v.rho_sin, v.rho_cos)
}

/// The fields of a Moon illumination.
fn illumination(v: ricemath_sky::MoonIllumination) -> (f64, f64, f64) {
    (v.elongation, v.phase_angle, v.illuminated_fraction)
}

/// The quarter code (as `rm_sky_moon_quarter`) and the TT Julian day of a quarter.
fn quarter(v: ricemath_sky::MoonQuarter) -> (i32, f64) {
    use ricemath_sky::Quarter;
    let code = match v.quarter {
        Quarter::New => 0,
        Quarter::FirstQuarter => 1,
        Quarter::Full => 2,
        Quarter::LastQuarter => 3,
        _ => -1,
    };
    (code, v.jd_tt)
}

/// The rise, transit and set of a day, each `None` when it does not happen.
fn events(v: ricemath_sky::DayEvents) -> (Option<f64>, Option<f64>, Option<f64>) {
    (v.rise, v.transit, v.set)
}

/// The fields of an ecliptic direction.
fn ecliptic(v: ricemath_sky::frames::Ecliptic) -> (f64, f64) {
    (v.longitude, v.latitude)
}

/// The fields of a galactic direction.
fn galactic(v: ricemath_sky::frames::Galactic) -> (f64, f64) {
    (v.longitude, v.latitude)
}

/// The fields of an hour angle and declination.
fn hour_angle_declination(v: ricemath_sky::frames::HourAngleDeclination) -> (f64, f64) {
    (v.hour_angle, v.declination)
}

/// The umbra and penumbra radii of the Earth shadow.
fn shadow_radii(v: (f64, f64)) -> (f64, f64) {
    v
}

/// The fields of a Moon apsis.
fn moon_apsis(v: ricemath_sky::phases::MoonApsis) -> (bool, f64, f64) {
    (v.perigee, v.jd_tt, v.distance)
}

/// The fields of a Moon node.
fn moon_node(v: ricemath_sky::phases::MoonNode) -> (bool, f64) {
    (v.ascending, v.jd_tt)
}

/// The fields of a lunar eclipse; the kind has the C code.
fn lunar_eclipse(v: ricemath_sky::phases::LunarEclipse) -> (i32, f64, f64, f64, f64) {
    use ricemath_sky::phases::LunarEclipseKind;
    let kind = match v.kind {
        LunarEclipseKind::Penumbral => 0,
        LunarEclipseKind::Partial => 1,
        LunarEclipseKind::Total => 2,
    };
    (
        kind,
        v.jd_tt,
        v.separation,
        v.umbral_magnitude,
        v.penumbral_magnitude,
    )
}

/// The fields of a solar eclipse; the kind has the C code.
fn solar_eclipse(v: ricemath_sky::phases::SolarEclipse) -> (i32, f64, f64) {
    use ricemath_sky::phases::SolarEclipseKind;
    let kind = match v.kind {
        SolarEclipseKind::Partial => 0,
        SolarEclipseKind::Annular => 1,
        SolarEclipseKind::Total => 2,
    };
    (kind, v.jd_tt, v.axis_distance)
}

/// The integer `value` of input `name` as a C integer in `[low, high)`, or the error that the
/// ctypes layer raises for an integer outside the C type range.
fn c_int<T: TryFrom<i64>>(
    module: &Bound<'_, PyModule>,
    inputs: &[&'static str],
    name: &'static str,
    value: i64,
    (low, high): (i64, i64),
) -> PyResult<T> {
    let e = Error::InvalidInput {
        name,
        reason: "integer outside C type range",
    };
    if (low..high).contains(&value)
        && let Ok(v) = T::try_from(value)
    {
        return Ok(v);
    }
    Err(to_py_err(module, &e, inputs)?)
}

/// The range of a C `int32_t`.
const I32_RANGE: (i64, i64) = (-(1 << 31), 1 << 31);
/// The range of a C `uint32_t`.
const U32_RANGE: (i64, i64) = (0, 1 << 32);

// Source module `time`.
math! { "Calendar date of a Julian day: `(year, month, day)`.", calendar_date, ricemath_sky::time::calendar_date, calendar, (jd) }
math! { "Delta T for a decimal year, in seconds.", delta_t, ricemath_sky::time::delta_t, scalar, (year) }
math! { "Julian day TT from Julian day UT1 and delta T (seconds).", tt_from_ut1, ricemath_sky::time::tt_from_ut1, scalar, (jd_ut1, delta_t) }
math! { "Julian day UT1 from Julian day TT and delta T (seconds).", ut1_from_tt, ricemath_sky::time::ut1_from_tt, scalar, (jd_tt, delta_t) }

/// Julian day of a calendar date (day with its fraction).
#[pyfunction(pass_module)]
#[pyo3(signature = (year, month, day))]
fn julian_day(module: &Bound<'_, PyModule>, year: i64, month: i64, day: f64) -> PyResult<f64> {
    let inputs = ["year", "month", "day"];
    let y: i32 = c_int(module, &inputs, "year", year, I32_RANGE)?;
    let m: u32 = c_int(module, &inputs, "month", month, U32_RANGE)?;
    module
        .py()
        .detach(|| ricemath_sky::time::julian_day(y, m, day))
        .or_else(|e| Err(to_py_err(module, &e, &inputs)?))
}

/// The fields of `SunTimes`: nine optional hours, the day length, the kind code, delta T.
type SunTimesFields = (
    Option<f64>,
    Option<f64>,
    Option<f64>,
    Option<f64>,
    Option<f64>,
    Option<f64>,
    Option<f64>,
    Option<f64>,
    Option<f64>,
    f64,
    i32,
    f64,
);

/// Sunrise, noon, sunset, the three twilights and the day length of one clock day.
#[pyfunction(pass_module)]
#[pyo3(signature = (year, month, day, utc_offset_hours, latitude_deg, longitude_deg))]
fn sun_times(
    module: &Bound<'_, PyModule>,
    year: i64,
    month: i64,
    day: i64,
    utc_offset_hours: f64,
    latitude_deg: f64,
    longitude_deg: f64,
) -> PyResult<SunTimesFields> {
    use ricemath_sky::whole_task::DayKind;
    let inputs = [
        "year",
        "month",
        "day",
        "utc_offset_hours",
        "latitude_deg",
        "longitude_deg",
    ];
    let y: i32 = c_int(module, &inputs, "year", year, I32_RANGE)?;
    let m: i32 = c_int(module, &inputs, "month", month, I32_RANGE)?;
    let d: i32 = c_int(module, &inputs, "day", day, I32_RANGE)?;
    let part = |value: i32, name: &'static str| {
        u32::try_from(value).map_err(|_| Error::InvalidInput {
            name,
            reason: "the value is out of range",
        })
    };
    let run = || {
        ricemath_sky::whole_task::sun_times(
            y,
            part(m, "month")?,
            part(d, "day")?,
            utc_offset_hours,
            latitude_deg,
            longitude_deg,
        )
    };
    let v = module
        .py()
        .detach(run)
        .or_else(|e| Err(to_py_err(module, &e, &inputs)?))?;
    let kind = match v.kind {
        DayKind::PolarDay => 1,
        DayKind::PolarNight => 2,
        _ => 0,
    };
    Ok((
        v.sunrise,
        v.noon,
        v.sunset,
        v.civil_dawn,
        v.civil_dusk,
        v.nautical_dawn,
        v.nautical_dusk,
        v.astronomical_dawn,
        v.astronomical_dusk,
        v.day_length,
        kind,
        v.delta_t,
    ))
}

// Functions added for the C library functions that this layer lacked.
math! { "Day of the week of a Julian day, 0 Sunday to 6 Saturday.", day_of_week, ricemath_sky::time::day_of_week, scalar_u32, (jd) }
math! { "Julian day from Unix seconds.", jd_from_unix, ricemath_sky::time::jd_from_unix, scalar, (seconds) }
math! { "Unix seconds from a Julian day.", unix_from_jd, ricemath_sky::time::unix_from_jd, scalar, (jd) }
math! { "Equation of time in radians at a TT Julian day.", equation_of_time, ricemath_sky::sun::equation_of_time, scalar, (jd_tt) }
math! { "Hour angle of the Sun in radians.", sun_hour_angle, ricemath_sky::sun::sun_hour_angle, scalar, (jd_ut1, delta_t, longitude) }
math! { "Azimuth and altitude of the Sun in radians.", sun_horizontal, ricemath_sky::sun::sun_horizontal, horizontal, (jd_ut1, delta_t, latitude, longitude) }
math! { "Parallactic angle in radians.", parallactic_angle, ricemath_sky::frames::parallactic_angle, scalar, (hour_angle, declination, latitude) }
math! { "Equatorial to ecliptic coordinates: `(longitude, latitude)`.", equatorial_to_ecliptic, ricemath_sky::frames::equatorial_to_ecliptic, ecliptic, (right_ascension, declination, obliquity) }
math! { "Horizontal to equatorial coordinates: `(hour_angle, declination)`.", horizontal_to_equatorial, ricemath_sky::frames::horizontal_to_equatorial, hour_angle_declination, (azimuth, altitude, latitude) }
math! { "Precession of equatorial coordinates between two TT Julian days.", precess_equatorial, ricemath_sky::frames::precess_equatorial, equatorial, (right_ascension, declination, jd_tt_from, jd_tt_to) }
math! { "Equatorial to galactic coordinates: `(longitude, latitude)`.", equatorial_to_galactic, ricemath_sky::frames::equatorial_to_galactic, galactic, (right_ascension, declination) }
math! { "Galactic to equatorial coordinates: `(right_ascension, declination)`.", galactic_to_equatorial, ricemath_sky::frames::galactic_to_equatorial, equatorial, (longitude, latitude) }
math! { "Umbra and penumbra radii of the Earth shadow at the Moon, in radians.", lunar_shadow_radii, ricemath_sky::phases::lunar_shadow_radii, shadow_radii, (jd_tt) }
math! { "Next TT Julian day when the Sun has an ecliptic longitude.", next_solar_longitude, ricemath_sky::sun_events::next_solar_longitude, scalar, (jd_tt, longitude) }
math! { "Next Moon apsis: `(perigee, jd_tt, distance)`.", next_moon_apsis, ricemath_sky::phases::next_moon_apsis, moon_apsis, (jd_tt) }
math! { "Next Moon node: `(ascending, jd_tt)`.", next_moon_node, ricemath_sky::phases::next_moon_node, moon_node, (jd_tt) }
math! { "Next lunar eclipse: `(kind, jd_tt, separation, umbral_magnitude, penumbral_magnitude)`.", next_lunar_eclipse, ricemath_sky::phases::next_lunar_eclipse, lunar_eclipse, (jd_tt) }
math! { "Next solar eclipse: `(kind, jd_tt, axis_distance)`.", next_solar_eclipse, ricemath_sky::phases::next_solar_eclipse, solar_eclipse, (jd_tt) }

/// TT Julian day of an equinox (`k` 0 or 2) or a solstice (`k` 1 or 3) of a year.
#[pyfunction(pass_module)]
#[pyo3(signature = (year, k))]
fn equinox_solstice(module: &Bound<'_, PyModule>, year: i64, k: i64) -> PyResult<f64> {
    let inputs = ["year", "k"];
    let y: i32 = c_int(module, &inputs, "year", year, I32_RANGE)?;
    let k: u32 = c_int(module, &inputs, "k", k, U32_RANGE)?;
    module
        .py()
        .detach(|| ricemath_sky::sun_events::equinox_solstice(y, k))
        .or_else(|e| Err(to_py_err(module, &e, &inputs)?))
}

// Source module `frames`.
math! { "Mean obliquity of the ecliptic at a Julian day TT, in radians.", mean_obliquity, ricemath_sky::frames::mean_obliquity, scalar, (jd_tt) }
math! { "Nutation at a Julian day TT: `(longitude, obliquity)` in radians.", nutation, ricemath_sky::frames::nutation, nutation_fields, (jd_tt) }
math! { "Ecliptic to equatorial coordinates: `(right_ascension, declination)`.", ecliptic_to_equatorial, ricemath_sky::frames::ecliptic_to_equatorial, equatorial, (longitude, latitude, obliquity) }
math! { "Equatorial to horizontal coordinates: `(azimuth, altitude)`.", equatorial_to_horizontal, ricemath_sky::frames::equatorial_to_horizontal, horizontal, (hour_angle, declination, latitude) }
math! { "Greenwich mean sidereal time at a Julian day UT1, in radians.", greenwich_mean_sidereal_time, ricemath_sky::frames::greenwich_mean_sidereal_time, scalar, (jd_ut1) }
math! { "Greenwich apparent sidereal time from Julian days UT1 and TT, in radians.", greenwich_apparent_sidereal_time, ricemath_sky::frames::greenwich_apparent_sidereal_time, scalar, (jd_ut1, jd_tt) }
math! { "Angular separation of two equatorial positions, in radians.", angular_separation, ricemath_sky::frames::angular_separation, scalar, (ra1, dec1, ra2, dec2) }

// Source modules `sun`, `moon` and `parallax`.
math! { "Sun position at a TT Julian day; angles in radians, distance in au.", sun_position, ricemath_sky::sun::sun_position, sun, (jd_tt) }
math! { "Moon position at a TT Julian day; angles in radians, distance in km.", moon_position, ricemath_sky::moon::moon_position, moon, (jd_tt) }
math! { "Observer position in equatorial radii: `(rho_sin, rho_cos)`.", geocentric_observer, ricemath_sky::parallax::geocentric_observer, observer, (latitude, height_m) }
math! { "Topocentric coordinates: `(right_ascension, declination)` in radians.", topocentric_equatorial, ricemath_sky::parallax::topocentric_equatorial, equatorial, (right_ascension, declination, distance_km, latitude, height_m, local_sidereal_time) }
math! { "Topocentric Moon equatorial coordinates in radians; UT1 days, delta T seconds, height metres.", moon_topocentric, ricemath_sky::moon::moon_topocentric, equatorial, (jd_ut1, delta_t, latitude, longitude, height_m) }
math! { "Topocentric Moon azimuth and altitude without refraction in radians; UT1 days, delta T seconds, height metres.", moon_horizontal, ricemath_sky::moon::moon_horizontal, horizontal, (jd_ut1, delta_t, latitude, longitude, height_m) }

// Source module `refraction`.
math! { "Refraction in radians from an apparent altitude, pressure (hPa) and temperature (C).", refraction_from_apparent, ricemath_sky::refraction::refraction_from_apparent, scalar, (altitude, pressure_hpa, temperature_c) }
math! { "Refraction in radians from a true altitude, pressure (hPa) and temperature (C).", refraction_from_true, ricemath_sky::refraction::refraction_from_true, scalar, (altitude, pressure_hpa, temperature_c) }

// Source modules `illumination` and `phases`.
math! { "Phase angle in radians from elongation (radians) and distances (km).", phase_angle, ricemath_sky::illumination::phase_angle, scalar, (elongation, sun_distance_km, moon_distance_km) }
math! { "Illuminated fraction from a phase angle in radians.", illuminated_fraction, ricemath_sky::illumination::illuminated_fraction, scalar, (phase_angle) }
math! { "Bright limb position angle from equatorial coordinates, all in radians.", bright_limb_angle, ricemath_sky::illumination::bright_limb_angle, scalar, (sun_right_ascension, sun_declination, moon_right_ascension, moon_declination) }
math! { "Moon illumination: `(elongation, phase_angle, illuminated_fraction)`.", moon_illumination, ricemath_sky::phases::moon_illumination, illumination, (jd_tt) }
math! { "Next principal lunar phase after a TT Julian day: `(quarter, jd_tt)`.", next_moon_quarter, ricemath_sky::phases::next_moon_quarter, quarter, (jd_tt) }

// Source modules `sun_events`, `moon_events` and `riseset`.
math! { "Solar events in UT1 Julian days: `(rise, transit, set)`, each None when absent.", sun_rise_set, ricemath_sky::sun_events::sun_rise_set, events, (jd_ut1_start, delta_t, latitude, longitude) }
math! { "Lunar events in UT1 Julian days: `(rise, transit, set)`, each None when absent.", moon_rise_set, ricemath_sky::moon_events::moon_rise_set, events, (jd_ut1_start, delta_t, latitude, longitude) }

/// Twilight events in UT1 Julian days for the kind 0 (civil), 1 (nautical) or 2 (astronomical).
#[pyfunction(pass_module)]
#[pyo3(signature = (jd_ut1_start, delta_t, latitude, longitude, kind))]
fn twilight(
    module: &Bound<'_, PyModule>,
    jd_ut1_start: f64,
    delta_t: f64,
    latitude: f64,
    longitude: f64,
    kind: i64,
) -> PyResult<Py<PyAny>> {
    use ricemath_sky::Twilight;
    let inputs = ["jd_ut1_start", "delta_t", "latitude", "longitude", "kind"];
    let code: i32 = c_int(module, &inputs, "kind", kind, I32_RANGE)?;
    let search = || {
        let kind = match code {
            0 => Twilight::Civil,
            1 => Twilight::Nautical,
            2 => Twilight::Astronomical,
            _ => {
                return Err(Error::InvalidInput {
                    name: "kind",
                    reason: "the code is not 0, 1 or 2",
                });
            }
        };
        ricemath_sky::sun_events::twilight(jd_ut1_start, delta_t, latitude, longitude, kind)
    };
    match module.py().detach(search) {
        Ok(v) => events(v).into_py_any(module.py()),
        Err(e) => Err(to_py_err(module, &e, &inputs)?),
    }
}

/// The state that `body` returns for `jd_tt`: an object with float attributes
/// `right_ascension`, `declination` and `standard_altitude`.
fn body_state(body: &Bound<'_, PyAny>, jd_tt: f64) -> PyResult<ricemath_sky::BodyState> {
    let state = body.call1((jd_tt,))?;
    let field = |name: &str| -> PyResult<f64> {
        state
            .getattr(name)
            .and_then(|v| v.extract::<f64>())
            .map_err(|_| PyTypeError::new_err("body must return BodyState"))
    };
    Ok(ricemath_sky::BodyState {
        right_ascension: field("right_ascension")?,
        declination: field("declination")?,
        standard_altitude: field("standard_altitude")?,
    })
}

/// Body events in UT1 Julian days for a callable that takes a TT Julian day. The GIL is kept:
/// the search calls `body`. The first exception of `body` is raised, with the library error
/// as its cause.
#[pyfunction(pass_module)]
#[pyo3(signature = (jd_ut1_start, delta_t, latitude, longitude, body))]
fn rise_transit_set(
    module: &Bound<'_, PyModule>,
    jd_ut1_start: f64,
    delta_t: f64,
    latitude: f64,
    longitude: f64,
    body: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let inputs = [
        "jd_ut1_start",
        "delta_t",
        "latitude",
        "longitude",
        "body",
        "ctx",
    ];
    let kept: RefCell<Option<PyErr>> = RefCell::new(None);
    let result = ricemath_sky::riseset::rise_transit_set(
        jd_ut1_start,
        delta_t,
        latitude,
        longitude,
        |jd_tt| {
            body_state(body, jd_tt).map_err(|err| {
                kept.borrow_mut().get_or_insert(err);
                Error::InvalidInput {
                    name: "body",
                    reason: "the body callback returned a nonzero code",
                }
            })
        },
    );
    match result {
        Ok(v) => events(v).into_py_any(module.py()),
        Err(e) => {
            let error = to_py_err(module, &e, &inputs)?;
            match kept.into_inner() {
                Some(first) => {
                    first.set_cause(module.py(), Some(error));
                    Err(first)
                }
                None => Err(error),
            }
        }
    }
}

/// The TT Julian day and the Sun altitude of one contact.
fn contact(c: ricemath_sky::phases::LocalContact) -> (f64, f64) {
    (c.jd_tt, c.sun_altitude)
}

/// The fields of a local solar eclipse, in declaration order; the kind code is the C code.
type LocalEclipseFields = (
    i32,
    (f64, f64),
    f64,
    f64,
    (f64, f64),
    Option<(f64, f64)>,
    Option<(f64, f64)>,
    (f64, f64),
);

/// The fields of the local solar eclipse, `None` when there is none.
fn local_eclipse(v: Option<ricemath_sky::phases::LocalSolarEclipse>) -> Option<LocalEclipseFields> {
    use ricemath_sky::phases::LocalSolarEclipseKind as Kind;
    v.map(|e| {
        let kind = match e.kind {
            Kind::Partial => 0,
            Kind::Annular => 1,
            Kind::Total => 2,
        };
        (
            kind,
            contact(e.maximum),
            e.magnitude,
            e.moon_sun_ratio,
            contact(e.first_contact),
            e.second_contact.map(contact),
            e.third_contact.map(contact),
            contact(e.fourth_contact),
        )
    })
}

math! { "Local solar eclipse near a TT Julian day: the fields of `LocalSolarEclipse`, or None.", local_solar_eclipse, ricemath_sky::phases::local_solar_eclipse, local_eclipse, (jd_tt, delta_t, latitude, longitude, height_m) }
// Source module `planet_events`.

/// The Rust apsis of the C code `apsis` (0 perihelion, 1 aphelion), or the error that the
/// ctypes layer raises for a code outside the C range or not 0 or 1.
fn apsis_of(
    module: &Bound<'_, PyModule>,
    inputs: &[&'static str],
    apsis: i64,
) -> PyResult<ricemath_sky::planet_events::Apsis> {
    use ricemath_sky::planet_events::Apsis;
    let code: i32 = c_int(module, inputs, "apsis", apsis, I32_RANGE)?;
    match code {
        0 => Ok(Apsis::Perihelion),
        1 => Ok(Apsis::Aphelion),
        _ => Err(to_py_err(
            module,
            &Error::InvalidInput {
                name: "apsis",
                reason: "the code is not 0 or 1",
            },
            inputs,
        )?),
    }
}

/// Raises the first kept callback error with the library error as its cause, else the library
/// error.
fn raise_kept(
    module: &Bound<'_, PyModule>,
    kept: RefCell<Option<PyErr>>,
    e: &Error,
    inputs: &[&str],
) -> PyResult<Py<PyAny>> {
    let error = to_py_err(module, e, inputs)?;
    match kept.into_inner() {
        Some(first) => {
            first.set_cause(module.py(), Some(error));
            Err(first)
        }
        None => Err(error),
    }
}

/// The error that the C layer gives for a callback that failed.
const CALLBACK_FAILED: Error = Error::InvalidInput {
    name: "callback",
    reason: "the callback returned a nonzero code",
};

/// The position that `source` returns for `jd_tt`: an object with float attributes
/// `right_ascension`, `declination` and `distance`.
fn sky_position(
    source: &Bound<'_, PyAny>,
    jd_tt: f64,
) -> PyResult<ricemath_sky::planet_events::SkyPosition> {
    let state = source.call1((jd_tt,))?;
    let field = |name: &str| -> PyResult<f64> {
        state
            .getattr(name)
            .and_then(|v| v.extract::<f64>())
            .map_err(|_| PyTypeError::new_err("body must return SkyPosition"))
    };
    Ok(ricemath_sky::planet_events::SkyPosition {
        right_ascension: field("right_ascension")?,
        declination: field("declination")?,
        distance: field("distance")?,
    })
}

/// Next planet perihelion (apsis 0) or aphelion (apsis 1) of a two-body orbit: `(jd_tt, distance)`.
#[pyfunction(pass_module)]
#[pyo3(signature = (jd_tt, apsis, epoch_jd_tt, mean_anomaly, mean_motion, semi_major_axis, eccentricity))]
fn next_apsis_kepler(
    module: &Bound<'_, PyModule>,
    jd_tt: f64,
    apsis: i64,
    epoch_jd_tt: f64,
    mean_anomaly: f64,
    mean_motion: f64,
    semi_major_axis: f64,
    eccentricity: f64,
) -> PyResult<Py<PyAny>> {
    use ricemath_sky::planet_events::{Orbit, next_apsis_kepler};
    let inputs = [
        "jd_tt",
        "apsis",
        "epoch_jd_tt",
        "mean_anomaly",
        "mean_motion",
        "semi_major_axis",
        "eccentricity",
    ];
    let which = apsis_of(module, &inputs, apsis)?;
    let orbit = Orbit {
        epoch_jd_tt,
        mean_anomaly,
        mean_motion,
        semi_major_axis,
        eccentricity,
    };
    match module
        .py()
        .detach(|| next_apsis_kepler(jd_tt, which, &orbit))
    {
        Ok(v) => (v.jd_tt, v.distance).into_py_any(module.py()),
        Err(e) => Err(to_py_err(module, &e, &inputs)?),
    }
}

/// The three label bytes of a boundary row: a text or a bytes object of three ASCII bytes.
fn label_bytes(label: &Bound<'_, PyAny>) -> PyResult<[u8; 3]> {
    let bytes: Vec<u8> = match label.extract::<String>() {
        Ok(text) if text.is_ascii() => text.into_bytes(),
        Ok(_) => return Err(PyValueError::new_err("a boundary label is ASCII")),
        Err(_) => label
            .extract::<Vec<u8>>()
            .map_err(|_| PyTypeError::new_err("a boundary label is str or bytes"))?,
    };
    <[u8; 3]>::try_from(bytes).map_err(|_| PyValueError::new_err("a boundary label is three bytes"))
}

/// One boundary row as given by Python: `(ra_low, ra_high, dec_low, label)`.
type PyRow<'py> = (f64, f64, f64, Bound<'py, PyAny>);

/// Boundary rows of Python as Rust rows.
fn boundary_rows(
    rows: Vec<PyRow<'_>>,
) -> PyResult<Vec<ricemath_sky::constellations::ConstellationBoundary>> {
    rows.into_iter()
        .map(|(ra_low, ra_high, dec_low, label)| {
            Ok(ricemath_sky::constellations::ConstellationBoundary {
                ra_low,
                ra_high,
                dec_low,
                abbreviation: label_bytes(&label)?,
            })
        })
        .collect()
}

/// The label of a match as text, or None.
fn label_text(v: Option<[u8; 3]>) -> Option<String> {
    v.map(|b| b.iter().map(|&c| char::from(c)).collect())
}

/// Constellation of a direction of the equinox of `jd_tt`, from rows in the B1875.0 frame:
/// the three-letter label, or None.
#[pyfunction(pass_module)]
#[pyo3(signature = (right_ascension, declination, jd_tt, boundaries))]
fn constellation_at(
    module: &Bound<'_, PyModule>,
    right_ascension: f64,
    declination: f64,
    jd_tt: f64,
    boundaries: Vec<PyRow<'_>>,
) -> PyResult<Option<String>> {
    let inputs = ["right_ascension", "declination", "jd_tt", "boundaries"];
    let rows = boundary_rows(boundaries)?;
    match ricemath_sky::constellations::constellation_at(right_ascension, declination, jd_tt, &rows)
    {
        Ok(v) => Ok(label_text(v)),
        Err(e) => Err(to_py_err(module, &e, &inputs)?),
    }
}

/// Next planet apsis found by search in a distance callable (TT days to au): `(jd_tt, distance)`.
/// The GIL is kept: the search calls `distance_au`. The first exception of the callable is
/// raised, with the library error as its cause.
#[pyfunction(pass_module)]
#[pyo3(signature = (jd_tt, apsis, step_days, distance_au))]
fn next_apsis_search(
    module: &Bound<'_, PyModule>,
    jd_tt: f64,
    apsis: i64,
    step_days: f64,
    distance_au: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let inputs = ["jd_tt", "apsis", "step_days", "distance", "ctx"];
    let which = apsis_of(module, &inputs, apsis)?;
    let kept: RefCell<Option<PyErr>> = RefCell::new(None);
    let result = ricemath_sky::planet_events::next_apsis_search(jd_tt, which, step_days, |t| {
        distance_au
            .call1((t,))
            .and_then(|v| v.extract::<f64>())
            .map_err(|err| {
                kept.borrow_mut().get_or_insert(err);
                CALLBACK_FAILED
            })
    });
    match result {
        Ok(v) => (v.jd_tt, v.distance).into_py_any(module.py()),
        Err(e) => raise_kept(module, kept, &e, &inputs),
    }
}

/// Geocentric transit across the Sun in a TT window of at most 30 days: `None` when there is
/// none, else `(exterior_ingress, interior, greatest, exterior_egress, min_separation)` with
/// `interior` `None` or `(ingress, egress)`. The GIL is kept; callback errors as for the search.
#[pyfunction(pass_module)]
#[pyo3(signature = (jd_tt_start, jd_tt_end, sun_radius_km, planet_radius_km, sun, planet))]
fn planet_transit_search(
    module: &Bound<'_, PyModule>,
    jd_tt_start: f64,
    jd_tt_end: f64,
    sun_radius_km: f64,
    planet_radius_km: f64,
    sun: &Bound<'_, PyAny>,
    planet: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    use ricemath_sky::planet_events::{TransitQuery, planet_transit_search};
    let inputs = [
        "jd_tt_start",
        "jd_tt_end",
        "sun_radius_km",
        "planet_radius_km",
        "sun",
        "planet",
        "ctx",
    ];
    let kept: RefCell<Option<PyErr>> = RefCell::new(None);
    let query = TransitQuery {
        jd_tt_start,
        jd_tt_end,
        sun_radius_km,
        planet_radius_km,
    };
    let fetch = |source: &Bound<'_, PyAny>, t: f64| {
        sky_position(source, t).map_err(|err| {
            kept.borrow_mut().get_or_insert(err);
            CALLBACK_FAILED
        })
    };
    let result = planet_transit_search(&query, |t| fetch(sun, t), |t| fetch(planet, t));
    match result {
        Ok(None) => Ok(module.py().None()),
        Ok(Some(v)) => (
            v.exterior_ingress,
            v.interior,
            v.greatest,
            v.exterior_egress,
            v.min_separation,
        )
            .into_py_any(module.py()),
        Err(e) => raise_kept(module, kept, &e, &inputs),
    }
}

/// Constellation of a B1875.0 direction, from rows in the B1875.0 frame: the label, or None.
#[pyfunction(pass_module)]
#[pyo3(signature = (right_ascension, declination, boundaries))]
fn constellation_at_b1875(
    module: &Bound<'_, PyModule>,
    right_ascension: f64,
    declination: f64,
    boundaries: Vec<PyRow<'_>>,
) -> PyResult<Option<String>> {
    let inputs = ["right_ascension", "declination", "boundaries"];
    let rows = boundary_rows(boundaries)?;
    match ricemath_sky::constellations::constellation_at_b1875(right_ascension, declination, &rows)
    {
        Ok(v) => Ok(label_text(v)),
        Err(e) => Err(to_py_err(module, &e, &inputs)?),
    }
}

/// Defines a buffer entry point through the shared Python batch adapter.
/// Import at call time so module initialization does not recurse into the loader.
macro_rules! batch {
    ($name:ident, ($($arg:ident),+)) => {
        #[doc = concat!("Write scalar-identical table rows with `", stringify!($name), "`.")]
        #[pyfunction]
        #[pyo3(signature = ($($arg),+, out))]
        fn $name(
            py: Python<'_>,
            $($arg: &Bound<'_, PyAny>,)+
            out: &Bound<'_, PyAny>,
        ) -> PyResult<()> {
            py.import("pyrmathsky._batch")?
                .getattr(stringify!($name))?
                .call1(($($arg,)+ out))?;
            Ok(())
        }
    };
}

batch!(mean_obliquity_batch, (jd_tt));
batch!(greenwich_mean_sidereal_time_batch, (jd_ut1));
batch!(illuminated_fraction_batch, (phase_angle));
batch!(tt_from_ut1_batch, (jd_ut1, delta_t));
batch!(ut1_from_tt_batch, (jd_tt, delta_t));

/// Adds the public functions to `m`, grouped by source module.
fn add_functions(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(mean_obliquity_batch, m)?)?;
    m.add_function(wrap_pyfunction!(greenwich_mean_sidereal_time_batch, m)?)?;
    m.add_function(wrap_pyfunction!(illuminated_fraction_batch, m)?)?;
    m.add_function(wrap_pyfunction!(tt_from_ut1_batch, m)?)?;
    m.add_function(wrap_pyfunction!(ut1_from_tt_batch, m)?)?;
    m.add_function(wrap_pyfunction!(calendar_date, m)?)?;
    m.add_function(wrap_pyfunction!(delta_t, m)?)?;
    m.add_function(wrap_pyfunction!(tt_from_ut1, m)?)?;
    m.add_function(wrap_pyfunction!(ut1_from_tt, m)?)?;
    m.add_function(wrap_pyfunction!(julian_day, m)?)?;
    m.add_function(wrap_pyfunction!(mean_obliquity, m)?)?;
    m.add_function(wrap_pyfunction!(nutation, m)?)?;
    m.add_function(wrap_pyfunction!(ecliptic_to_equatorial, m)?)?;
    m.add_function(wrap_pyfunction!(equatorial_to_horizontal, m)?)?;
    m.add_function(wrap_pyfunction!(greenwich_mean_sidereal_time, m)?)?;
    m.add_function(wrap_pyfunction!(greenwich_apparent_sidereal_time, m)?)?;
    m.add_function(wrap_pyfunction!(angular_separation, m)?)?;
    m.add_function(wrap_pyfunction!(sun_position, m)?)?;
    m.add_function(wrap_pyfunction!(moon_position, m)?)?;
    m.add_function(wrap_pyfunction!(geocentric_observer, m)?)?;
    m.add_function(wrap_pyfunction!(topocentric_equatorial, m)?)?;
    m.add_function(wrap_pyfunction!(moon_topocentric, m)?)?;
    m.add_function(wrap_pyfunction!(moon_horizontal, m)?)?;
    m.add_function(wrap_pyfunction!(refraction_from_apparent, m)?)?;
    m.add_function(wrap_pyfunction!(refraction_from_true, m)?)?;
    m.add_function(wrap_pyfunction!(phase_angle, m)?)?;
    m.add_function(wrap_pyfunction!(illuminated_fraction, m)?)?;
    m.add_function(wrap_pyfunction!(bright_limb_angle, m)?)?;
    m.add_function(wrap_pyfunction!(moon_illumination, m)?)?;
    m.add_function(wrap_pyfunction!(next_moon_quarter, m)?)?;
    m.add_function(wrap_pyfunction!(sun_rise_set, m)?)?;
    m.add_function(wrap_pyfunction!(moon_rise_set, m)?)?;
    m.add_function(wrap_pyfunction!(twilight, m)?)?;
    m.add_function(wrap_pyfunction!(sun_times, m)?)?;
    m.add_function(wrap_pyfunction!(rise_transit_set, m)?)?;
    m.add_function(wrap_pyfunction!(local_solar_eclipse, m)?)?;
    m.add_function(wrap_pyfunction!(next_apsis_kepler, m)?)?;
    m.add_function(wrap_pyfunction!(next_apsis_search, m)?)?;
    m.add_function(wrap_pyfunction!(planet_transit_search, m)?)?;
    m.add_function(wrap_pyfunction!(constellation_at, m)?)?;
    m.add_function(wrap_pyfunction!(constellation_at_b1875, m)?)?;
    m.add_function(wrap_pyfunction!(day_of_week, m)?)?;
    m.add_function(wrap_pyfunction!(jd_from_unix, m)?)?;
    m.add_function(wrap_pyfunction!(unix_from_jd, m)?)?;
    m.add_function(wrap_pyfunction!(equation_of_time, m)?)?;
    m.add_function(wrap_pyfunction!(sun_hour_angle, m)?)?;
    m.add_function(wrap_pyfunction!(sun_horizontal, m)?)?;
    m.add_function(wrap_pyfunction!(parallactic_angle, m)?)?;
    m.add_function(wrap_pyfunction!(equatorial_to_ecliptic, m)?)?;
    m.add_function(wrap_pyfunction!(horizontal_to_equatorial, m)?)?;
    m.add_function(wrap_pyfunction!(precess_equatorial, m)?)?;
    m.add_function(wrap_pyfunction!(equatorial_to_galactic, m)?)?;
    m.add_function(wrap_pyfunction!(galactic_to_equatorial, m)?)?;
    m.add_function(wrap_pyfunction!(lunar_shadow_radii, m)?)?;
    m.add_function(wrap_pyfunction!(next_solar_longitude, m)?)?;
    m.add_function(wrap_pyfunction!(next_moon_apsis, m)?)?;
    m.add_function(wrap_pyfunction!(next_moon_node, m)?)?;
    m.add_function(wrap_pyfunction!(next_lunar_eclipse, m)?)?;
    m.add_function(wrap_pyfunction!(next_solar_eclipse, m)?)?;
    m.add_function(wrap_pyfunction!(equinox_solstice, m)?)?;
    Ok(())
}

/// The module `pyrmathsky._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let sky = make_class(
        py,
        "SkyError",
        &PyTuple::new(py, [py.get_type::<PyException>()])?,
        None,
    )?;
    m.add("SkyError", &sky)?;
    for (name, base, status) in [
        (
            "InvalidInputError",
            py.get_type::<PyValueError>(),
            INVALID_INPUT,
        ),
        ("NoValueError", py.get_type::<PyArithmeticError>(), NO_VALUE),
        (
            "NoConvergenceError",
            py.get_type::<PyArithmeticError>(),
            NO_CONVERGENCE,
        ),
    ] {
        let bases = PyTuple::new(py, [sky.clone(), base.into_any()])?;
        m.add(name, make_class(py, name, &bases, Some(status))?)?;
    }
    m.add_function(wrap_pyfunction!(class_for_status, m)?)?;
    m.add_function(wrap_pyfunction!(raise_rust_error, m)?)?;
    add_functions(m)
}
