//! Stateless C interface to `ricemath-sky`.
//! Outputs are written only after every pointer is checked and the core succeeds.
//! Returned strings are static.
#![cfg_attr(not(feature = "std"), no_std)]

// Host static and dynamic libraries need the runtime's panic handler even when
// the core and boundary helpers are compiled without their `std` feature.
#[cfg(all(not(feature = "std"), not(target_os = "none")))]
extern crate std;

use core::ffi::{CStr, c_char, c_void};

use ricemath_sky::Error;
use ricemath_sky::{CalendarDate, Equatorial, Horizontal, Nutation};

// The core functions return errors and do not panic; a static library is the last Rust
// artifact of a firmware image, so it must hold the handler.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

mod batch;
pub use batch::*;
mod number_forms;
pub use number_forms::RmSkyShadowRadii;
mod number_forms_generated;
use number_forms::{
    number_exact, number_integer, number_out, number_ratio, number_shadow, number_single,
};
pub use number_forms_generated::*;

mod uncertain;
pub use uncertain::*;
mod uncertain_u;
pub use uncertain_u::*;

/// The call succeeded.
pub const RM_SKY_OK: i32 = 0;
/// An input is not valid (`Error::InvalidInput`).
pub const RM_SKY_INVALID_INPUT: i32 = 1;
/// The inputs are valid but there is no value (`Error::NoValue`).
pub const RM_SKY_NO_VALUE: i32 = 2;
/// An iteration did not converge (`Error::NoConvergence`).
pub const RM_SKY_NO_CONVERGENCE: i32 = 3;
/// A pointer argument is null.
pub const RM_SKY_NULL_POINTER: i32 = 4;
/// The core function panicked.
pub const RM_SKY_PANIC: i32 = 5;
/// An error variant that this version does not know.
pub const RM_SKY_UNKNOWN_ERROR: i32 = 6;

/// The expected integer is present.
pub const RM_SKY_DETAIL_EXPECTED: u32 = 1;
/// The found integer is present.
pub const RM_SKY_DETAIL_FOUND: u32 = 2;
/// The index is present.
pub const RM_SKY_DETAIL_INDEX: u32 = 4;
/// The expected floating value is present.
pub const RM_SKY_DETAIL_EXPECTED_VALUE: u32 = 8;
/// The found floating value is present.
pub const RM_SKY_DETAIL_FOUND_VALUE: u32 = 16;

/// Caller-owned details of one call; numeric fields are zero unless their bit is set.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmSkyErrorDetail {
    /// The returned status code.
    pub code: i32,
    /// Bits identifying valid numeric fields; currently always zero.
    pub set: u32,
    /// Expected integer, if present.
    pub expected: u64,
    /// Found integer, if present.
    pub found: u64,
    /// Index, if present.
    pub index: u64,
    /// Expected floating value, if present.
    pub expected_value: f64,
    /// Found floating value, if present.
    pub found_value: f64,
    /// Core input name, UTF-8 with a trailing zero.
    pub field: [c_char; 32],
    /// Reason, UTF-8 with a trailing zero.
    pub reason: [c_char; 128],
}

/// A small error carried until the boundary writes the caller's detail.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}

fn copy_text(dst: &mut [c_char], text: &str) {
    let mut end = text.len().min(dst.len().saturating_sub(1));
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    if let Some(prefix) = text.get(..end) {
        for (d, b) in dst.iter_mut().zip(prefix.bytes()) {
            *d = c_char::from_ne_bytes([b]);
        }
    }
}

impl Fault {
    /// Expands this error into a zero-filled C detail, truncating text at UTF-8 boundaries.
    #[must_use]
    pub fn detail(&self) -> RmSkyErrorDetail {
        let mut d = RmSkyErrorDetail {
            code: self.code,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        };
        copy_text(&mut d.field, self.field);
        copy_text(&mut d.reason, self.reason);
        d
    }
}

/// Maps a core error, keeping its core input name even when absent from `inputs`.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } | Error::NoConvergence { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, inputs),
        field,
        reason,
    }
}

/// Writes the detail once, after the core call and any caught panic.
fn finish(result: Result<(), Fault>, detail: *mut RmSkyErrorDetail) -> i32 {
    let fault = result.err().unwrap_or(Fault {
        code: RM_SKY_OK,
        field: "",
        reason: "",
    });
    if !detail.is_null() {
        // SAFETY: the C boundary requires a separate aligned, writable detail or null.
        unsafe { detail.write(fault.detail()) };
    }
    fault.code
}

/// Equatorial coordinates.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmSkyEquatorial {
    /// Right ascension, radians.
    pub right_ascension: f64,
    /// Declination, radians.
    pub declination: f64,
}

/// Horizontal coordinates.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmSkyHorizontal {
    /// Azimuth, radians.
    pub azimuth: f64,
    /// Altitude, radians.
    pub altitude: f64,
}

/// Nutation in longitude and obliquity.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmSkyNutationValues {
    /// Nutation in longitude, radians.
    pub longitude: f64,
    /// Nutation in obliquity, radians.
    pub obliquity: f64,
}

/// A calendar date.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmSkyCalendarDateValues {
    /// Year, astronomical numbering.
    pub year: i32,
    /// Month, 1 to 12.
    pub month: u32,
    /// Day with fraction, days.
    pub day: f64,
}

macro_rules! from_core {
    ($core:ty, $c:path { $($f:ident),* }) => {
        impl From<$core> for $c {
            fn from(v: $core) -> Self {
                Self { $($f: v.$f),* }
            }
        }
    };
}
from_core! { Equatorial, RmSkyEquatorial { right_ascension, declination } }
from_core! { Horizontal, RmSkyHorizontal { azimuth, altitude } }
from_core! { Nutation, RmSkyNutationValues { longitude, obliquity } }
from_core! { CalendarDate, RmSkyCalendarDateValues { year, month, day } }

/// The code of a failed call: the kind, plus `256 * (k + 1)` when the error names the input
/// at position `k` of `inputs`.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => {
            let extra = inputs
                .iter()
                .position(|n| n == name)
                .and_then(|k| i32::try_from(k).ok())
                .map_or(0, |k| 256 * (k + 1));
            RM_SKY_INVALID_INPUT + extra
        }
        Error::NoValue { .. } => RM_SKY_NO_VALUE,
        Error::NoConvergence { .. } => RM_SKY_NO_CONVERGENCE,
        _ => RM_SKY_UNKNOWN_ERROR,
    }
}

/// Checks `out`, runs `f`, writes the converted value once on success, gives the fault.
///
/// # Safety
/// `out` must be null or aligned and writable for one `C`.
unsafe fn call<R, C: From<R>>(
    out: *mut C,
    inputs: &[&str],
    f: impl FnOnce() -> Result<R, Error>,
) -> Result<(), Fault> {
    if out.is_null() {
        let n = i32::try_from(inputs.len()).unwrap_or(0);
        return Err(Fault {
            code: RM_SKY_NULL_POINTER + 256 * (n + 1),
            field: "out",
            reason: "the pointer is null",
        });
    }
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)) else {
        return Err(Fault {
            code: RM_SKY_PANIC,
            field: "",
            reason: "the library had an internal error",
        });
    };
    #[cfg(not(feature = "std"))]
    let result = f();
    match result {
        Ok(v) => {
            // SAFETY: `out` is not null and the caller promises it is aligned and writable.
            unsafe { out.write(C::from(v)) };
            Ok(())
        }
        Err(e) => Err(fault_of(&e, inputs)),
    }
}

macro_rules! export {
    ($doc:expr, $name:ident, $path:path, $out:ty, $($arg:ident),*) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` must be null or aligned and writable for one value.
        /// `detail` is null, or aligned and valid for a write of one struct, and it does
        /// not overlap another argument. The library does not check overlap.
        /// A thread or task uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: f64),*, out: *mut $out, detail: *mut RmSkyErrorDetail) -> i32 {
            // SAFETY: the contract of `out` is the one in the `# Safety` section.
            let result = unsafe { call(out, &[$(stringify!($arg)),*], || $path($($arg),*)) };
            finish(result, detail)
        }
    };
}

export! { "Calendar date of a Julian day number (day in days).", rm_sky_calendar_date, ricemath_sky::time::calendar_date, RmSkyCalendarDateValues, jd }
export! { "Delta T for a decimal year, in seconds.", rm_sky_delta_t, ricemath_sky::time::delta_t, f64, year }
export! { "Julian day TT from Julian day UT1 and delta T (seconds), in days.", rm_sky_tt_from_ut1, ricemath_sky::time::tt_from_ut1, f64, jd_ut1, delta_t }
export! { "Julian day UT1 from Julian day TT and delta T (seconds), in days.", rm_sky_ut1_from_tt, ricemath_sky::time::ut1_from_tt, f64, jd_tt, delta_t }
export! { "Mean obliquity of the ecliptic at a Julian day TT, in radians.", rm_sky_mean_obliquity, ricemath_sky::frames::mean_obliquity, f64, jd_tt }
export! { "Nutation at a Julian day TT, in radians.", rm_sky_nutation, ricemath_sky::frames::nutation, RmSkyNutationValues, jd_tt }
export! { "Ecliptic to equatorial coordinates, in radians.", rm_sky_ecliptic_to_equatorial, ricemath_sky::frames::ecliptic_to_equatorial, RmSkyEquatorial, longitude, latitude, obliquity }
export! { "Equatorial to horizontal coordinates, in radians.", rm_sky_equatorial_to_horizontal, ricemath_sky::frames::equatorial_to_horizontal, RmSkyHorizontal, hour_angle, declination, latitude }
export! { "Greenwich mean sidereal time at a Julian day UT1, in radians.", rm_sky_greenwich_mean_sidereal_time, ricemath_sky::frames::greenwich_mean_sidereal_time, f64, jd_ut1 }
export! { "Greenwich apparent sidereal time from Julian days UT1 and TT, in radians.", rm_sky_greenwich_apparent_sidereal_time, ricemath_sky::frames::greenwich_apparent_sidereal_time, f64, jd_ut1, jd_tt }
export! { "Angular separation of two equatorial positions, in radians.", rm_sky_angular_separation, ricemath_sky::frames::angular_separation, f64, ra1, dec1, ra2, dec2 }

/// New Moon quarter code.
pub const RM_SKY_QUARTER_NEW: i32 = 0;
/// First quarter code.
pub const RM_SKY_QUARTER_FIRST_QUARTER: i32 = 1;
/// Full Moon quarter code.
pub const RM_SKY_QUARTER_FULL: i32 = 2;
/// Last quarter code.
pub const RM_SKY_QUARTER_LAST_QUARTER: i32 = 3;
/// Civil twilight code (6 degree depression).
pub const RM_SKY_TWILIGHT_CIVIL: i32 = 0;
/// Nautical twilight code (12 degree depression).
pub const RM_SKY_TWILIGHT_NAUTICAL: i32 = 1;
/// Astronomical twilight code (18 degree depression).
pub const RM_SKY_TWILIGHT_ASTRONOMICAL: i32 = 2;
macro_rules! c_struct {
    ($doc:literal, $name:ident { $($field:ident: $ty:ty => $unit:literal),* }) => {
        #[doc = $doc]
        #[repr(C)]
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct $name { $(#[doc = $unit] pub $field: $ty),* }
    };
}
c_struct! { "Geocentric Sun position at TT.", RmSkySunPositionValues {
    true_longitude: f64 => "True longitude, radians.", apparent_longitude: f64 => "Apparent longitude, radians.",
    distance: f64 => "Distance, astronomical units.", right_ascension: f64 => "Right ascension, radians.", declination: f64 => "Declination, radians."
} }
c_struct! { "Geocentric Moon position at TT.", RmSkyMoonPositionValues {
    longitude: f64 => "Longitude, radians.", latitude: f64 => "Latitude, radians.", distance: f64 => "Distance, kilometres.",
    parallax: f64 => "Horizontal parallax, radians.", apparent_longitude: f64 => "Apparent longitude, radians.",
    right_ascension: f64 => "Right ascension, radians.", declination: f64 => "Declination, radians."
} }
c_struct! { "Observer position on the ellipsoid.", RmSkyObserverPosition {
    rho_sin: f64 => "Distance from equator plane, equatorial radii.", rho_cos: f64 => "Distance from polar axis, equatorial radii."
} }
c_struct! { "Moon illumination geometry.", RmSkyMoonIlluminationValues {
    elongation: f64 => "Elongation, radians.", phase_angle: f64 => "Phase angle, radians.", illuminated_fraction: f64 => "Illuminated fraction, dimensionless."
} }
c_struct! { "Next principal lunar phase.", RmSkyMoonQuarter {
    quarter: i32 => "Dimensionless quarter code, or -1 for an unknown quarter.", jd_tt: f64 => "Time, TT Julian days."
} }
c_struct! { "Apparent body state for the event callback.", RmSkyBodyState {
    right_ascension: f64 => "Right ascension, radians.", declination: f64 => "Declination, radians.", standard_altitude: f64 => "Rise and set altitude, radians."
} }
c_struct! { "Daily events; absent events have flag 0 and value NaN.", RmSkyDayEvents {
    rise: f64 => "Rise time, UT1 Julian days.", transit: f64 => "Upper transit time, UT1 Julian days.", set: f64 => "Set time, UT1 Julian days.",
    has_rise: i32 => "Rise present, dimensionless 0 or 1.", has_transit: i32 => "Transit present, dimensionless 0 or 1.", has_set: i32 => "Set present, dimensionless 0 or 1."
} }
from_core! { ricemath_sky::SunPosition, RmSkySunPositionValues { true_longitude, apparent_longitude, distance, right_ascension, declination } }
from_core! { ricemath_sky::MoonPosition, RmSkyMoonPositionValues { longitude, latitude, distance, parallax, apparent_longitude, right_ascension, declination } }
from_core! { ricemath_sky::ObserverPosition, RmSkyObserverPosition { rho_sin, rho_cos } }
from_core! { ricemath_sky::MoonIllumination, RmSkyMoonIlluminationValues { elongation, phase_angle, illuminated_fraction } }
from_core! { ricemath_sky::BodyState, RmSkyBodyState { right_ascension, declination, standard_altitude } }
from_core! { RmSkyBodyState, ricemath_sky::BodyState { right_ascension, declination, standard_altitude } }
fn quarter_code(quarter: ricemath_sky::Quarter) -> i32 {
    use ricemath_sky::Quarter;
    match quarter {
        Quarter::New => RM_SKY_QUARTER_NEW,
        Quarter::FirstQuarter => RM_SKY_QUARTER_FIRST_QUARTER,
        Quarter::Full => RM_SKY_QUARTER_FULL,
        Quarter::LastQuarter => RM_SKY_QUARTER_LAST_QUARTER,
        _ => -1,
    }
}
impl From<ricemath_sky::MoonQuarter> for RmSkyMoonQuarter {
    fn from(v: ricemath_sky::MoonQuarter) -> Self {
        Self {
            quarter: quarter_code(v.quarter),
            jd_tt: v.jd_tt,
        }
    }
}
impl From<ricemath_sky::DayEvents> for RmSkyDayEvents {
    fn from(v: ricemath_sky::DayEvents) -> Self {
        Self {
            rise: v.rise.unwrap_or(f64::NAN),
            transit: v.transit.unwrap_or(f64::NAN),
            set: v.set.unwrap_or(f64::NAN),
            has_rise: i32::from(v.rise.is_some()),
            has_transit: i32::from(v.transit.is_some()),
            has_set: i32::from(v.set.is_some()),
        }
    }
}
export! { "Sun position at a TT Julian day; angles in radians, distance in au.", rm_sky_sun_position, ricemath_sky::sun::sun_position, RmSkySunPositionValues, jd_tt }
export! { "Moon position at a TT Julian day; angles in radians, distance in km.", rm_sky_moon_position, ricemath_sky::moon::moon_position, RmSkyMoonPositionValues, jd_tt }
export! { "Observer position in equatorial radii; latitude in radians, height in metres.", rm_sky_geocentric_observer, ricemath_sky::parallax::geocentric_observer, RmSkyObserverPosition, latitude, height_m }
export! { "Topocentric coordinates in radians; distance in km and height in metres.", rm_sky_topocentric_equatorial, ricemath_sky::parallax::topocentric_equatorial, RmSkyEquatorial, right_ascension, declination, distance_km, latitude, height_m, local_sidereal_time }
export! { "Refraction in radians from apparent altitude (radians), pressure (hPa), temperature (C).", rm_sky_refraction_from_apparent, ricemath_sky::refraction::refraction_from_apparent, f64, altitude, pressure_hpa, temperature_c }
export! { "Phase angle in radians from elongation (radians) and distances (km).", rm_sky_phase_angle, ricemath_sky::illumination::phase_angle, f64, elongation, sun_distance_km, moon_distance_km }
export! { "Illuminated fraction from a phase angle in radians.", rm_sky_illuminated_fraction, ricemath_sky::illumination::illuminated_fraction, f64, phase_angle }
export! { "Bright limb position angle from equatorial coordinates, all in radians.", rm_sky_bright_limb_angle, ricemath_sky::illumination::bright_limb_angle, f64, sun_right_ascension, sun_declination, moon_right_ascension, moon_declination }
export! { "Moon illumination at a TT Julian day; angles in radians, fraction dimensionless.", rm_sky_moon_illumination, ricemath_sky::phases::moon_illumination, RmSkyMoonIlluminationValues, jd_tt }
export! { "Next principal lunar phase after a TT Julian day.", rm_sky_next_moon_quarter, ricemath_sky::phases::next_moon_quarter, RmSkyMoonQuarter, jd_tt }
export! { "Solar events in UT1 Julian days; delta T in seconds and coordinates in radians.", rm_sky_sun_rise_set, ricemath_sky::sun_events::sun_rise_set, RmSkyDayEvents, jd_ut1_start, delta_t, latitude, longitude }
export! { "Lunar events in UT1 Julian days; delta T in seconds and coordinates in radians.", rm_sky_moon_rise_set, ricemath_sky::moon_events::moon_rise_set, RmSkyDayEvents, jd_ut1_start, delta_t, latitude, longitude }
c_struct! { "An ecliptic direction.", RmSkyEcliptic {
    longitude: f64 => "Ecliptic longitude, radians.", latitude: f64 => "Ecliptic latitude, radians."
} }
c_struct! { "A direction in the local hour-angle frame.", RmSkyHourAngleDeclination {
    hour_angle: f64 => "Local hour angle, radians.", declination: f64 => "Declination, radians."
} }
c_struct! { "A galactic direction.", RmSkyGalactic {
    longitude: f64 => "Galactic longitude, radians.", latitude: f64 => "Galactic latitude, radians."
} }
from_core! { ricemath_sky::frames::Ecliptic, RmSkyEcliptic { longitude, latitude } }
from_core! { ricemath_sky::frames::HourAngleDeclination, RmSkyHourAngleDeclination { hour_angle, declination } }
from_core! { ricemath_sky::frames::Galactic, RmSkyGalactic { longitude, latitude } }
fn twilight_kind(kind: i32) -> Result<ricemath_sky::Twilight, Error> {
    use ricemath_sky::Twilight;
    match kind {
        RM_SKY_TWILIGHT_CIVIL => Ok(Twilight::Civil),
        RM_SKY_TWILIGHT_NAUTICAL => Ok(Twilight::Nautical),
        RM_SKY_TWILIGHT_ASTRONOMICAL => Ok(Twilight::Astronomical),
        _ => Err(Error::InvalidInput {
            name: "kind",
            reason: "the code is not 0, 1 or 2",
        }),
    }
}
/// Twilight events in UT1 Julian days; delta T in seconds, coordinates in radians.
///
/// # Safety
/// `out` is null or aligned and writable for one value. `detail` is null or aligned
/// and writable for one struct, separate from other arguments. Each call in progress
/// uses its own detail struct. Overlap is not checked.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sky_twilight(
    jd_ut1_start: f64,
    delta_t: f64,
    latitude: f64,
    longitude: f64,
    kind: i32,
    out: *mut RmSkyDayEvents,
    detail: *mut RmSkyErrorDetail,
) -> i32 {
    use ricemath_sky::sun_events::twilight;
    let inputs = ["jd_ut1_start", "delta_t", "latitude", "longitude", "kind"];
    let search = || {
        twilight(
            jd_ut1_start,
            delta_t,
            latitude,
            longitude,
            twilight_kind(kind)?,
        )
    };
    // SAFETY: the caller supplies a null or aligned, writable output.
    let result = unsafe { call(out, &inputs, search) };
    finish(result, detail)
}
/// Day kind code: the Sun rises and sets.
pub const RM_SKY_DAY_KIND_NORMAL: i32 = 0;
/// Day kind code: the Sun stays up all day.
pub const RM_SKY_DAY_KIND_POLAR_DAY: i32 = 1;
/// Day kind code: the Sun stays down all day.
pub const RM_SKY_DAY_KIND_POLAR_NIGHT: i32 = 2;
c_struct! { "The sun times of one clock day; absent times have flag 0 and value NaN.", RmSkySunTimesValues {
    sunrise: f64 => "Sunrise, local hours; NaN when absent.", noon: f64 => "Noon, local hours; NaN when absent.", sunset: f64 => "Sunset, local hours; NaN when absent.", civil_dawn: f64 => "Civil dawn, local hours; NaN when absent.", civil_dusk: f64 => "Civil dusk, local hours; NaN when absent.", nautical_dawn: f64 => "Nautical dawn, local hours; NaN when absent.", nautical_dusk: f64 => "Nautical dusk, local hours; NaN when absent.", astronomical_dawn: f64 => "Astronomical dawn, local hours; NaN when absent.", astronomical_dusk: f64 => "Astronomical dusk, local hours; NaN when absent.",
    has_sunrise: i32 => "1 when `sunrise` is present, else 0.", has_noon: i32 => "1 when `noon` is present, else 0.", has_sunset: i32 => "1 when `sunset` is present, else 0.", has_civil_dawn: i32 => "1 when `civil_dawn` is present, else 0.", has_civil_dusk: i32 => "1 when `civil_dusk` is present, else 0.", has_nautical_dawn: i32 => "1 when `nautical_dawn` is present, else 0.", has_nautical_dusk: i32 => "1 when `nautical_dusk` is present, else 0.", has_astronomical_dawn: i32 => "1 when `astronomical_dawn` is present, else 0.", has_astronomical_dusk: i32 => "1 when `astronomical_dusk` is present, else 0.",
    day_length: f64 => "Time with the Sun up, hours.", kind: i32 => "Day kind code.", delta_t: f64 => "Delta T used, seconds."
} }
impl From<ricemath_sky::whole_task::SunTimes> for RmSkySunTimesValues {
    fn from(v: ricemath_sky::whole_task::SunTimes) -> Self {
        use ricemath_sky::whole_task::DayKind;
        let kind = match v.kind {
            DayKind::PolarDay => RM_SKY_DAY_KIND_POLAR_DAY,
            DayKind::PolarNight => RM_SKY_DAY_KIND_POLAR_NIGHT,
            _ => RM_SKY_DAY_KIND_NORMAL,
        };
        Self {
            sunrise: v.sunrise.unwrap_or(f64::NAN),
            noon: v.noon.unwrap_or(f64::NAN),
            sunset: v.sunset.unwrap_or(f64::NAN),
            civil_dawn: v.civil_dawn.unwrap_or(f64::NAN),
            civil_dusk: v.civil_dusk.unwrap_or(f64::NAN),
            nautical_dawn: v.nautical_dawn.unwrap_or(f64::NAN),
            nautical_dusk: v.nautical_dusk.unwrap_or(f64::NAN),
            astronomical_dawn: v.astronomical_dawn.unwrap_or(f64::NAN),
            astronomical_dusk: v.astronomical_dusk.unwrap_or(f64::NAN),
            has_sunrise: i32::from(v.sunrise.is_some()),
            has_noon: i32::from(v.noon.is_some()),
            has_sunset: i32::from(v.sunset.is_some()),
            has_civil_dawn: i32::from(v.civil_dawn.is_some()),
            has_civil_dusk: i32::from(v.civil_dusk.is_some()),
            has_nautical_dawn: i32::from(v.nautical_dawn.is_some()),
            has_nautical_dusk: i32::from(v.nautical_dusk.is_some()),
            has_astronomical_dawn: i32::from(v.astronomical_dawn.is_some()),
            has_astronomical_dusk: i32::from(v.astronomical_dusk.is_some()),
            day_length: v.day_length,
            kind,
            delta_t: v.delta_t,
        }
    }
}
/// All sun times of one clock day; hours are local, angles in degrees, UTC offset in hours.
///
/// # Safety
/// `out` is null or aligned and writable for one value. `detail` is null or aligned
/// and writable for one struct, separate from other arguments. Each call in progress
/// uses its own detail struct. Overlap is not checked.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sky_sun_times(
    year: i32,
    month: i32,
    day: i32,
    utc_offset_hours: f64,
    latitude_deg: f64,
    longitude_deg: f64,
    out: *mut RmSkySunTimesValues,
    detail: *mut RmSkyErrorDetail,
) -> i32 {
    let inputs = [
        "year",
        "month",
        "day",
        "utc_offset_hours",
        "latitude_deg",
        "longitude_deg",
    ];
    let search = || {
        let part = |value: i32, name: &'static str| {
            u32::try_from(value).map_err(|_| Error::InvalidInput {
                name,
                reason: "the value is out of range",
            })
        };
        ricemath_sky::whole_task::sun_times(
            year,
            part(month, "month")?,
            part(day, "day")?,
            utc_offset_hours,
            latitude_deg,
            longitude_deg,
        )
    };
    // SAFETY: the caller supplies a null or aligned, writable output.
    let result = unsafe { call(out, &inputs, search) };
    finish(result, detail)
}
/// Called with a TT Julian day; writes the body state to `out` and returns 0.
/// Any nonzero return stops the search. `ctx` is passed unchanged, including null.
pub type RmSkyBodyFn =
    Option<unsafe extern "C" fn(ctx: *mut c_void, jd_tt: f64, out: *mut RmSkyBodyState) -> i32>;
/// Body events in UT1 Julian days; delta T in seconds, coordinates in radians.
///
/// # Safety
/// `out` is null or aligned and writable for one value. `detail` is null or aligned
/// and writable for one separate struct per call in progress; overlap is not checked.
/// `body`, if present, must accept `ctx` and write only within its provided state.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sky_rise_transit_set(
    jd_ut1_start: f64,
    delta_t: f64,
    latitude: f64,
    longitude: f64,
    body: RmSkyBodyFn,
    ctx: *mut c_void,
    out: *mut RmSkyDayEvents,
    detail: *mut RmSkyErrorDetail,
) -> i32 {
    use ricemath_sky::riseset::rise_transit_set;
    let inputs = [
        "jd_ut1_start",
        "delta_t",
        "latitude",
        "longitude",
        "body",
        "ctx",
    ];
    let search = || {
        let body = body.ok_or(Error::InvalidInput {
            name: "body",
            reason: "the pointer is null",
        })?;
        rise_transit_set(jd_ut1_start, delta_t, latitude, longitude, |jd_tt| {
            let mut state = RmSkyBodyState {
                right_ascension: 0.0,
                declination: 0.0,
                standard_altitude: 0.0,
            };
            // SAFETY: callback accepts ctx by contract and state is aligned and writable.
            let code = unsafe { body(ctx, jd_tt, &raw mut state) };
            if code == 0 {
                Ok(ricemath_sky::BodyState::from(state))
            } else {
                Err(Error::InvalidInput {
                    name: "body",
                    reason: "the body callback returned a nonzero code",
                })
            }
        })
    };
    let result = if !out.is_null() && body.is_none() {
        Err(Fault {
            code: 1284,
            field: "body",
            reason: "the pointer is null",
        })
    } else {
        // SAFETY: the caller supplies a null or aligned, writable output.
        unsafe { call(out, &inputs, search) }
    };
    finish(result, detail)
}
c_struct! { "Sky position state for the planet callbacks.", RmSkySkyPosition {
    right_ascension: f64 => "Right ascension, radians.", declination: f64 => "Declination, radians.", distance: f64 => "Distance, astronomical units."
} }
c_struct! { "Planet apsis event.", RmSkyApsisEvent {
    jd_tt: f64 => "Time, TT Julian days.", distance: f64 => "Distance from the Sun, astronomical units."
} }
c_struct! { "One constellation boundary row, B1875.0 frame, radians; the label is three ASCII bytes.", RmSkyConstellationBoundary {
    ra_low: f64 => "Least right ascension (included), radians.", ra_high: f64 => "Greatest right ascension (excluded), radians.",
    dec_low: f64 => "Least declination (included), radians.", abbreviation: [u8; 3] => "Label of the constellation, three bytes."
} }
c_struct! { "Constellation lookup result; without a match the flag is 0 and the label is zero.", RmSkyConstellation {
    has_match: i32 => "A row matched, dimensionless 0 or 1.", abbreviation: [u8; 3] => "Label of the matching row, three bytes."
} }
impl From<Option<[u8; 3]>> for RmSkyConstellation {
    fn from(v: Option<[u8; 3]>) -> Self {
        Self {
            has_match: i32::from(v.is_some()),
            abbreviation: v.unwrap_or([0; 3]),
        }
    }
}
const ROW_CHUNK: usize = 64;
/// Reads the rows of the caller as a slice.
///
/// # Safety
/// `rows` is null or valid for reading `count` rows for the whole call.
unsafe fn rows_slice<'a>(
    rows: *const RmSkyConstellationBoundary,
    count: usize,
) -> Result<&'a [RmSkyConstellationBoundary], Error> {
    if count == 0 {
        Ok(&[])
    } else if rows.is_null() {
        Err(Error::InvalidInput {
            name: "boundaries",
            reason: "the pointer is null",
        })
    } else {
        // SAFETY: the caller promises `count` readable rows at this non-null pointer.
        Ok(unsafe { core::slice::from_raw_parts(rows, count) })
    }
}
/// Runs `lookup` on the rows in fixed chunks, with no allocation. Pass 0 checks every row and the
/// order across chunk ends (row 0 of the buffer stands for the end of the chunk before); pass 1
/// finds the first match. The result is the one of the whole slice.
fn lookup_rows(
    src: &[RmSkyConstellationBoundary],
    lookup: impl Fn(
        &[ricemath_sky::constellations::ConstellationBoundary],
    ) -> Result<Option<[u8; 3]>, Error>,
) -> Result<Option<[u8; 3]>, Error> {
    use ricemath_sky::constellations::ConstellationBoundary as Row;
    let blank = Row {
        ra_low: 0.0,
        ra_high: core::f64::consts::TAU,
        dec_low: core::f64::consts::FRAC_PI_2,
        abbreviation: [0; 3],
    };
    let mut buffer = [blank; ROW_CHUNK + 1];
    for pass in 0..2 {
        let mut previous = blank.dec_low;
        for chunk in src.chunks(ROW_CHUNK) {
            if let Some(lead) = buffer.first_mut() {
                lead.dec_low = previous;
            }
            for (dst, r) in buffer.iter_mut().skip(1).zip(chunk) {
                *dst = Row {
                    ra_low: r.ra_low,
                    ra_high: r.ra_high,
                    dec_low: r.dec_low,
                    abbreviation: r.abbreviation,
                };
            }
            if pass == 0 {
                lookup(buffer.get(..=chunk.len()).unwrap_or(&[]))?;
            } else if let Some(hit) = lookup(buffer.get(1..=chunk.len()).unwrap_or(&[]))? {
                return Ok(Some(hit));
            }
            previous = chunk.last().map_or(previous, |r| r.dec_low);
        }
    }
    lookup(&[])
}

/// Constellation of a direction of the equinox of `jd_tt`, from caller rows in the B1875.0 frame.
/// Angles in radians, `jd_tt` TT Julian days.
///
/// # Safety
/// `boundaries` is null (with `count` 0) or valid for reading `count` rows. `out` is null or
/// aligned and writable. `detail` is null or a separate writable struct.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sky_constellation_at(
    right_ascension: f64,
    declination: f64,
    jd_tt: f64,
    boundaries: *const RmSkyConstellationBoundary,
    count: usize,
    out: *mut RmSkyConstellation,
    detail: *mut RmSkyErrorDetail,
) -> i32 {
    let inputs = [
        "right_ascension",
        "declination",
        "jd_tt",
        "boundaries",
        "count",
    ];
    // SAFETY: the caller supplies a null or aligned, writable output and readable rows.
    let src = unsafe { rows_slice(boundaries, count) };
    // SAFETY: the caller supplies a null or aligned, writable output.
    let result = unsafe {
        call(out, &inputs, || {
            lookup_rows(src?, |rows| {
                ricemath_sky::constellations::constellation_at(
                    right_ascension,
                    declination,
                    jd_tt,
                    rows,
                )
            })
        })
    };
    finish(result, detail)
}

/// Constellation of a B1875.0 direction, from caller rows. Angles in radians.
///
/// # Safety
/// As for `rm_sky_constellation_at`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sky_constellation_at_b1875(
    right_ascension: f64,
    declination: f64,
    boundaries: *const RmSkyConstellationBoundary,
    count: usize,
    out: *mut RmSkyConstellation,
    detail: *mut RmSkyErrorDetail,
) -> i32 {
    let inputs = ["right_ascension", "declination", "boundaries", "count"];
    // SAFETY: the caller supplies a null or aligned, writable output and readable rows.
    let src = unsafe { rows_slice(boundaries, count) };
    // SAFETY: the caller supplies a null or aligned, writable output.
    let result = unsafe {
        call(out, &inputs, || {
            lookup_rows(src?, |rows| {
                ricemath_sky::constellations::constellation_at_b1875(
                    right_ascension,
                    declination,
                    rows,
                )
            })
        })
    };
    finish(result, detail)
}
c_struct! { "Planetary transit; absent parts have flag 0 and value NaN.", RmSkyTransit {
    has_transit: i32 => "Transit present, dimensionless 0 or 1.", has_interior: i32 => "Interior contacts present, dimensionless 0 or 1.",
    exterior_ingress: f64 => "First contact, TT Julian days.", interior_ingress: f64 => "Second contact, TT Julian days.",
    greatest: f64 => "Greatest transit, TT Julian days.", interior_egress: f64 => "Third contact, TT Julian days.",
    exterior_egress: f64 => "Fourth contact, TT Julian days.", min_separation: f64 => "Least separation of the centres, radians."
} }
impl From<Option<ricemath_sky::planet_events::Transit>> for RmSkyTransit {
    fn from(v: Option<ricemath_sky::planet_events::Transit>) -> Self {
        let nan = f64::NAN;
        match v {
            None => Self {
                has_transit: 0,
                has_interior: 0,
                exterior_ingress: nan,
                interior_ingress: nan,
                greatest: nan,
                interior_egress: nan,
                exterior_egress: nan,
                min_separation: nan,
            },
            Some(t) => {
                let (a, b) = t.interior.unwrap_or((nan, nan));
                Self {
                    has_transit: 1,
                    has_interior: i32::from(t.interior.is_some()),
                    exterior_ingress: t.exterior_ingress,
                    interior_ingress: a,
                    greatest: t.greatest,
                    interior_egress: b,
                    exterior_egress: t.exterior_egress,
                    min_separation: t.min_separation,
                }
            }
        }
    }
}
c_struct! { "Local solar eclipse; absent parts have flag 0 and value NaN (kind 0).", RmSkyLocalEclipse {
    has_eclipse: i32 => "Eclipse seen, dimensionless 0 or 1.", has_second_contact: i32 => "Second contact present, 0 or 1.",
    has_third_contact: i32 => "Third contact present, 0 or 1.", kind: i32 => "Kind: 0 partial, 1 annular, 2 total.",
    maximum_jd_tt: f64 => "Maximum, TT Julian days.", maximum_sun_altitude: f64 => "Sun altitude at maximum, radians.",
    magnitude: f64 => "Fraction of the Sun diameter covered.", moon_sun_ratio: f64 => "Moon diameter over Sun diameter.",
    first_contact_jd_tt: f64 => "First contact, TT Julian days.", first_contact_sun_altitude: f64 => "Sun altitude, radians.",
    second_contact_jd_tt: f64 => "Second contact, TT Julian days.", second_contact_sun_altitude: f64 => "Sun altitude, radians.",
    third_contact_jd_tt: f64 => "Third contact, TT Julian days.", third_contact_sun_altitude: f64 => "Sun altitude, radians.",
    fourth_contact_jd_tt: f64 => "Fourth contact, TT Julian days.", fourth_contact_sun_altitude: f64 => "Sun altitude, radians."
} }
impl From<Option<ricemath_sky::phases::LocalSolarEclipse>> for RmSkyLocalEclipse {
    fn from(v: Option<ricemath_sky::phases::LocalSolarEclipse>) -> Self {
        use ricemath_sky::phases::{LocalContact, LocalSolarEclipseKind};
        let nan = f64::NAN;
        let absent = LocalContact {
            jd_tt: nan,
            sun_altitude: nan,
        };
        let Some(e) = v else {
            return Self {
                has_eclipse: 0,
                has_second_contact: 0,
                has_third_contact: 0,
                kind: 0,
                maximum_jd_tt: nan,
                maximum_sun_altitude: nan,
                magnitude: nan,
                moon_sun_ratio: nan,
                first_contact_jd_tt: nan,
                first_contact_sun_altitude: nan,
                second_contact_jd_tt: nan,
                second_contact_sun_altitude: nan,
                third_contact_jd_tt: nan,
                third_contact_sun_altitude: nan,
                fourth_contact_jd_tt: nan,
                fourth_contact_sun_altitude: nan,
            };
        };
        let second = e.second_contact.unwrap_or(absent);
        let third = e.third_contact.unwrap_or(absent);
        Self {
            has_eclipse: 1,
            has_second_contact: i32::from(e.second_contact.is_some()),
            has_third_contact: i32::from(e.third_contact.is_some()),
            kind: match e.kind {
                LocalSolarEclipseKind::Partial => 0,
                LocalSolarEclipseKind::Annular => 1,
                LocalSolarEclipseKind::Total => 2,
            },
            maximum_jd_tt: e.maximum.jd_tt,
            maximum_sun_altitude: e.maximum.sun_altitude,
            magnitude: e.magnitude,
            moon_sun_ratio: e.moon_sun_ratio,
            first_contact_jd_tt: e.first_contact.jd_tt,
            first_contact_sun_altitude: e.first_contact.sun_altitude,
            second_contact_jd_tt: second.jd_tt,
            second_contact_sun_altitude: second.sun_altitude,
            third_contact_jd_tt: third.jd_tt,
            third_contact_sun_altitude: third.sun_altitude,
            fourth_contact_jd_tt: e.fourth_contact.jd_tt,
            fourth_contact_sun_altitude: e.fourth_contact.sun_altitude,
        }
    }
}
export! { "Local solar eclipse near a TT Julian day; delta T seconds, angles radians, height metres.", rm_sky_local_solar_eclipse, ricemath_sky::phases::local_solar_eclipse, RmSkyLocalEclipse, jd_tt, delta_t, latitude, longitude, height_m }
impl From<ricemath_sky::planet_events::ApsisEvent> for RmSkyApsisEvent {
    fn from(v: ricemath_sky::planet_events::ApsisEvent) -> Self {
        Self {
            jd_tt: v.jd_tt,
            distance: v.distance,
        }
    }
}
/// Callback giving the sky position of a body at a TT Julian day; returns 0 on success.
pub type RmSkyPositionFn =
    Option<unsafe extern "C" fn(ctx: *mut c_void, jd_tt: f64, out: *mut RmSkySkyPosition) -> i32>;
/// Callback giving a distance in au at a TT Julian day; returns 0 on success.
pub type RmSkyDistanceFn =
    Option<unsafe extern "C" fn(ctx: *mut c_void, jd_tt: f64, out: *mut f64) -> i32>;

fn apsis_of(code: i32) -> Result<ricemath_sky::planet_events::Apsis, Error> {
    use ricemath_sky::planet_events::Apsis;
    match code {
        0 => Ok(Apsis::Perihelion),
        1 => Ok(Apsis::Aphelion),
        _ => Err(Error::InvalidInput {
            name: "apsis",
            reason: "the code is not 0 or 1",
        }),
    }
}
const CALLBACK_FAILED: Error = Error::InvalidInput {
    name: "callback",
    reason: "the callback returned a nonzero code",
};

/// Next planet perihelion (apsis 0) or aphelion (apsis 1) from a two-body orbit.
/// Angles in radians, mean motion in radians per day, distances in au, times TT Julian days.
///
/// # Safety
/// `out` is null or aligned and writable for one value. `detail` is null or a separate
/// writable struct for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sky_next_apsis_kepler(
    jd_tt: f64,
    apsis: i32,
    epoch_jd_tt: f64,
    mean_anomaly: f64,
    mean_motion: f64,
    semi_major_axis: f64,
    eccentricity: f64,
    out: *mut RmSkyApsisEvent,
    detail: *mut RmSkyErrorDetail,
) -> i32 {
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
    // SAFETY: the caller supplies a null or aligned, writable output.
    let result = unsafe {
        call(out, &inputs, || {
            let orbit = Orbit {
                epoch_jd_tt,
                mean_anomaly,
                mean_motion,
                semi_major_axis,
                eccentricity,
            };
            next_apsis_kepler(jd_tt, apsis_of(apsis)?, &orbit)
        })
    };
    finish(result, detail)
}

/// Next planet apsis from a distance callback, found by search with a step in days.
///
/// # Safety
/// `out` is null or aligned and writable. `detail` is null or a separate writable struct.
/// `distance`, if present, must accept `ctx` and write only the one `double` given.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sky_next_apsis_search(
    jd_tt: f64,
    apsis: i32,
    step_days: f64,
    distance: RmSkyDistanceFn,
    ctx: *mut c_void,
    out: *mut RmSkyApsisEvent,
    detail: *mut RmSkyErrorDetail,
) -> i32 {
    use ricemath_sky::planet_events::next_apsis_search;
    let inputs = ["jd_tt", "apsis", "step_days", "distance", "ctx"];
    let search = || {
        let distance = distance.ok_or(Error::InvalidInput {
            name: "distance",
            reason: "the pointer is null",
        })?;
        next_apsis_search(jd_tt, apsis_of(apsis)?, step_days, |t| {
            let mut v = 0.0_f64;
            // SAFETY: callback accepts ctx by contract and v is aligned and writable.
            let code = unsafe { distance(ctx, t, &raw mut v) };
            if code == 0 {
                Ok(v)
            } else {
                Err(CALLBACK_FAILED)
            }
        })
    };
    let result = if !out.is_null() && distance.is_none() {
        Err(Fault {
            code: 1284,
            field: "distance",
            reason: "the pointer is null",
        })
    } else {
        // SAFETY: the caller supplies a null or aligned, writable output.
        unsafe { call(out, &inputs, search) }
    };
    finish(result, detail)
}

/// Planetary transit across the Sun, geocentric, inside a TT window of at most 30 days.
/// A missing transit is a success with `has_transit` 0. Radii in km.
///
/// # Safety
/// `out` is null or aligned and writable. `detail` is null or a separate writable struct.
/// `sun` and `planet`, if present, must accept `ctx` and write only the state given.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sky_planet_transit_search(
    jd_tt_start: f64,
    jd_tt_end: f64,
    sun_radius_km: f64,
    planet_radius_km: f64,
    sun: RmSkyPositionFn,
    planet: RmSkyPositionFn,
    ctx: *mut c_void,
    out: *mut RmSkyTransit,
    detail: *mut RmSkyErrorDetail,
) -> i32 {
    use ricemath_sky::planet_events::{SkyPosition, TransitQuery, planet_transit_search};
    let inputs = [
        "jd_tt_start",
        "jd_tt_end",
        "sun_radius_km",
        "planet_radius_km",
        "sun",
        "planet",
        "ctx",
    ];
    let search = || {
        let (Some(sun), Some(planet)) = (sun, planet) else {
            return Err(Error::InvalidInput {
                name: if sun.is_none() { "sun" } else { "planet" },
                reason: "the pointer is null",
            });
        };
        let query = TransitQuery {
            jd_tt_start,
            jd_tt_end,
            sun_radius_km,
            planet_radius_km,
        };
        let fetch = |f: unsafe extern "C" fn(*mut c_void, f64, *mut RmSkySkyPosition) -> i32,
                     t: f64| {
            let mut p = RmSkySkyPosition {
                right_ascension: 0.0,
                declination: 0.0,
                distance: 0.0,
            };
            // SAFETY: callback accepts ctx by contract and p is aligned and writable.
            let code = unsafe { f(ctx, t, &raw mut p) };
            if code == 0 {
                Ok(SkyPosition {
                    right_ascension: p.right_ascension,
                    declination: p.declination,
                    distance: p.distance,
                })
            } else {
                Err(CALLBACK_FAILED)
            }
        };
        planet_transit_search(&query, |t| fetch(sun, t), |t| fetch(planet, t))
    };
    let result = if !out.is_null() && (sun.is_none() || planet.is_none()) {
        Err(Fault {
            code: 1284,
            field: if sun.is_none() { "sun" } else { "planet" },
            reason: "the pointer is null",
        })
    } else {
        // SAFETY: the caller supplies a null or aligned, writable output.
        unsafe { call(out, &inputs, search) }
    };
    finish(result, detail)
}
/// Julian day number of a calendar date (day with fraction, in days).
///
/// # Safety
/// `out` must be null or aligned and writable for one value.
/// `detail` is null, or aligned and valid for a write of one struct, and it does
/// not overlap another argument. The library does not check overlap.
/// A thread or task uses its own struct for each call in progress.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sky_julian_day(
    year: i32,
    month: u32,
    day: f64,
    out: *mut f64,
    detail: *mut RmSkyErrorDetail,
) -> i32 {
    // SAFETY: the contract of `out` is the one in the `# Safety` section.
    let result = unsafe {
        call(out, &["year", "month", "day"], || {
            ricemath_sky::time::julian_day(year, month, day)
        })
    };
    finish(result, detail)
}

/// Ordinal day of a Gregorian date, 1 through 366.
///
/// # Safety
/// `out` is null or aligned and writable. `detail` is null or a separate writable struct.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sky_day_of_year(
    year: i32,
    month: u32,
    day: u32,
    out: *mut u32,
    detail: *mut RmSkyErrorDetail,
) -> i32 {
    // SAFETY: the caller supplies a null or aligned, writable output.
    let result = unsafe {
        call(out, &["year", "month", "day"], || {
            ricemath_sky::time::day_of_year(year, month, day)
        })
    };
    finish(result, detail)
}

/// Gregorian Easter month and day for years 1583 through 9999.
///
/// # Safety
/// Outputs are null or aligned and writable, and do not overlap each other or `detail`.
/// `detail` is null or a separate writable struct for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sky_gregorian_easter(
    year: i32,
    month: *mut u32,
    day: *mut u32,
    detail: *mut RmSkyErrorDetail,
) -> i32 {
    let missing = if month.is_null() {
        Some((516, "month"))
    } else if day.is_null() {
        Some((772, "day"))
    } else {
        None
    };
    let result = if let Some((code, field)) = missing {
        Err(Fault {
            code,
            field,
            reason: "the pointer is null",
        })
    } else {
        let compute = || {
            let (m, d) = ricemath_sky::time::gregorian_easter(year)?;
            // SAFETY: day is separate, aligned, writable and has been checked for null.
            unsafe { day.write(d) };
            Ok(m)
        };
        // SAFETY: month is aligned and writable by contract and has been checked for null.
        unsafe { call(month, &["year"], compute) }
    };
    finish(result, detail)
}

export! { "Weekday of a Julian day, Sunday = 0 through Saturday = 6.", rm_sky_day_of_week, ricemath_sky::time::day_of_week, u32, jd }
export! { "Julian day from Unix seconds, excluding leap seconds.", rm_sky_jd_from_unix, ricemath_sky::time::jd_from_unix, f64, seconds }
export! { "Topocentric Moon equatorial coordinates, radians; UT1 days, delta T seconds, height metres.", rm_sky_moon_topocentric, ricemath_sky::moon::moon_topocentric, RmSkyEquatorial, jd_ut1, delta_t, latitude, longitude, height_m }
export! { "Equation of time at a TT Julian day, radians (apparent minus mean solar time).", rm_sky_equation_of_time, ricemath_sky::sun::equation_of_time, f64, jd_tt }
export! { "Sun hour angle westward in [0, 2 pi), radians; UT1 days, delta T seconds, east longitude radians.", rm_sky_sun_hour_angle, ricemath_sky::sun::sun_hour_angle, f64, jd_ut1, delta_t, longitude }

c_struct! { "Next lunar apsis.", RmSkyMoonApsis {
    perigee: i32 => "Perigee flag, 0 or 1.", jd_tt: f64 => "Time, TT Julian days.", distance: f64 => "Distance, kilometres."
} }
c_struct! { "Next lunar node.", RmSkyMoonNode {
    ascending: i32 => "Ascending flag, 0 or 1.", jd_tt: f64 => "Time, TT Julian days."
} }
c_struct! { "Greatest lunar eclipse.", RmSkyLunarEclipse {
    kind: i32 => "Kind: 0 penumbral, 1 partial, 2 total.", jd_tt: f64 => "Time, TT Julian days.",
    separation: f64 => "Separation, radians.", umbral_magnitude: f64 => "Umbral magnitude, lunar diameters.", penumbral_magnitude: f64 => "Penumbral magnitude, lunar diameters."
} }
c_struct! { "Greatest solar eclipse.", RmSkySolarEclipse {
    kind: i32 => "Kind: 0 partial, 1 annular, 2 total.", jd_tt: f64 => "Time, TT Julian days.", axis_distance: f64 => "Axis distance, Earth equatorial radii."
} }
impl From<ricemath_sky::phases::MoonApsis> for RmSkyMoonApsis {
    fn from(v: ricemath_sky::phases::MoonApsis) -> Self {
        Self {
            perigee: i32::from(v.perigee),
            jd_tt: v.jd_tt,
            distance: v.distance,
        }
    }
}
impl From<ricemath_sky::phases::MoonNode> for RmSkyMoonNode {
    fn from(v: ricemath_sky::phases::MoonNode) -> Self {
        Self {
            ascending: i32::from(v.ascending),
            jd_tt: v.jd_tt,
        }
    }
}
impl From<ricemath_sky::phases::LunarEclipse> for RmSkyLunarEclipse {
    fn from(v: ricemath_sky::phases::LunarEclipse) -> Self {
        use ricemath_sky::phases::LunarEclipseKind;
        let kind = match v.kind {
            LunarEclipseKind::Penumbral => 0,
            LunarEclipseKind::Partial => 1,
            LunarEclipseKind::Total => 2,
        };
        Self {
            kind,
            jd_tt: v.jd_tt,
            separation: v.separation,
            umbral_magnitude: v.umbral_magnitude,
            penumbral_magnitude: v.penumbral_magnitude,
        }
    }
}
impl From<ricemath_sky::phases::SolarEclipse> for RmSkySolarEclipse {
    fn from(v: ricemath_sky::phases::SolarEclipse) -> Self {
        use ricemath_sky::phases::SolarEclipseKind;
        let kind = match v.kind {
            SolarEclipseKind::Partial => 0,
            SolarEclipseKind::Annular => 1,
            SolarEclipseKind::Total => 2,
        };
        Self {
            kind,
            jd_tt: v.jd_tt,
            axis_distance: v.axis_distance,
        }
    }
}
export! { "Sun azimuth and altitude without refraction, radians; UT1 days and delta T seconds.", rm_sky_sun_horizontal, ricemath_sky::sun::sun_horizontal, RmSkyHorizontal, jd_ut1, delta_t, latitude, longitude }
export! { "Next lunar apsis after a TT Julian day.", rm_sky_next_moon_apsis, ricemath_sky::phases::next_moon_apsis, RmSkyMoonApsis, jd_tt }
export! { "Next lunar node after a TT Julian day.", rm_sky_next_moon_node, ricemath_sky::phases::next_moon_node, RmSkyMoonNode, jd_tt }
export! { "Next lunar eclipse after a TT Julian day.", rm_sky_next_lunar_eclipse, ricemath_sky::phases::next_lunar_eclipse, RmSkyLunarEclipse, jd_tt }
export! { "Next solar eclipse after a TT Julian day.", rm_sky_next_solar_eclipse, ricemath_sky::phases::next_solar_eclipse, RmSkySolarEclipse, jd_tt }
export! { "Next apparent solar longitude crossing, TT days; longitude in radians.", rm_sky_next_solar_longitude, ricemath_sky::sun_events::next_solar_longitude, f64, jd_tt, longitude }

/// Equinox or solstice in TT days; k is 0 March, 1 June, 2 September, 3 December.
///
/// # Safety
/// `out` is null or aligned and writable. `detail` is null or a separate writable struct.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sky_equinox_solstice(
    year: i32,
    k: u32,
    out: *mut f64,
    detail: *mut RmSkyErrorDetail,
) -> i32 {
    // SAFETY: the caller supplies a null or aligned, writable output.
    let result = unsafe {
        call(out, &["year", "k"], || {
            ricemath_sky::sun_events::equinox_solstice(year, k)
        })
    };
    finish(result, detail)
}

/// Angular umbral and penumbral shadow radii at the Moon, radians; input TT days.
///
/// # Safety
/// Outputs are null or aligned and writable, separate from each other and `detail`.
/// `detail` is null or a separate writable struct for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sky_lunar_shadow_radii(
    jd_tt: f64,
    umbra: *mut f64,
    penumbra: *mut f64,
    detail: *mut RmSkyErrorDetail,
) -> i32 {
    let missing = if umbra.is_null() {
        Some((516, "umbra"))
    } else if penumbra.is_null() {
        Some((772, "penumbra"))
    } else {
        None
    };
    let result = if let Some((code, field)) = missing {
        Err(Fault {
            code,
            field,
            reason: "the pointer is null",
        })
    } else {
        let compute = || {
            let (u, p) = ricemath_sky::phases::lunar_shadow_radii(jd_tt)?;
            // SAFETY: penumbra is separate, aligned, writable and checked for null.
            unsafe { penumbra.write(p) };
            Ok(u)
        };
        // SAFETY: umbra is aligned and writable by contract and checked for null.
        unsafe { call(umbra, &["jd_tt"], compute) }
    };
    finish(result, detail)
}

/// The error kind of a code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sky_error_kind(code: i32) -> i32 {
    code & 255
}

/// The static name of the error kind of a code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sky_error_kind_name(code: i32) -> *const c_char {
    let s: &'static CStr = match code & 255 {
        RM_SKY_OK => c"ok",
        RM_SKY_INVALID_INPUT => c"invalid_input",
        RM_SKY_NO_VALUE => c"no_value",
        RM_SKY_NO_CONVERGENCE => c"no_convergence",
        RM_SKY_NULL_POINTER => c"null_pointer",
        RM_SKY_PANIC => c"panic",
        RM_SKY_UNKNOWN_ERROR => c"unknown_error",
        RM_SKY_BAD_CORRELATION => c"bad_correlation",
        RM_SKY_UNAVAILABLE => c"unavailable",
        _ => c"unknown",
    };
    s.as_ptr()
}

const VERSION_LEN: usize = ricemath_sky::VERSION.len() + 1;
static VERSION_BYTES: [u8; VERSION_LEN] = {
    let mut a = [0u8; VERSION_LEN];
    let mut src = ricemath_sky::VERSION.as_bytes();
    let mut dst: &mut [u8] = &mut a;
    while let ([s, src_rest @ ..], Some((d, dst_rest))) = (src, dst.split_first_mut()) {
        *d = *s;
        src = src_rest;
        dst = dst_rest;
    }
    a
};

/// The static version text of the library, with a 0 byte at the end.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sky_version() -> *const c_char {
    VERSION_BYTES.as_ptr().cast()
}

export! { "Parallactic angle in radians.", rm_sky_parallactic_angle, ricemath_sky::frames::parallactic_angle, f64, hour_angle, declination, latitude }

/// Lunar eclipse kind: penumbral only.
pub const RM_SKY_LUNAR_ECLIPSE_PENUMBRAL: i32 = 0;
/// Lunar eclipse kind: partial.
pub const RM_SKY_LUNAR_ECLIPSE_PARTIAL: i32 = 1;
/// Lunar eclipse kind: total.
pub const RM_SKY_LUNAR_ECLIPSE_TOTAL: i32 = 2;
/// Solar eclipse kind: partial.
pub const RM_SKY_SOLAR_ECLIPSE_PARTIAL: i32 = 0;
/// Solar eclipse kind: annular.
pub const RM_SKY_SOLAR_ECLIPSE_ANNULAR: i32 = 1;
/// Solar eclipse kind: total.
pub const RM_SKY_SOLAR_ECLIPSE_TOTAL: i32 = 2;
export! { "Unix seconds from a Julian day.", rm_sky_unix_from_jd, ricemath_sky::time::unix_from_jd, f64, jd }
export! { "Topocentric Moon azimuth and altitude without refraction, radians; UT1 days, delta T seconds, height metres.", rm_sky_moon_horizontal, ricemath_sky::moon::moon_horizontal, RmSkyHorizontal, jd_ut1, delta_t, latitude, longitude, height_m }
export! { "Refraction in radians from true altitude (radians), pressure (hPa), temperature (C).", rm_sky_refraction_from_true, ricemath_sky::refraction::refraction_from_true, f64, altitude, pressure_hpa, temperature_c }

export! { "Equatorial to ecliptic coordinates, in radians.", rm_sky_equatorial_to_ecliptic, ricemath_sky::frames::equatorial_to_ecliptic, RmSkyEcliptic, right_ascension, declination, obliquity }
export! { "Horizontal to hour angle and declination, in radians.", rm_sky_horizontal_to_equatorial, ricemath_sky::frames::horizontal_to_equatorial, RmSkyHourAngleDeclination, azimuth, altitude, latitude }
export! { "Equatorial coordinates precessed between two TT Julian days, in radians.", rm_sky_precess_equatorial, ricemath_sky::frames::precess_equatorial, RmSkyEquatorial, right_ascension, declination, jd_tt_from, jd_tt_to }
export! { "Equatorial to galactic coordinates, in radians.", rm_sky_equatorial_to_galactic, ricemath_sky::frames::equatorial_to_galactic, RmSkyGalactic, right_ascension, declination }
export! { "Galactic to equatorial coordinates, in radians.", rm_sky_galactic_to_equatorial, ricemath_sky::frames::galactic_to_equatorial, RmSkyEquatorial, longitude, latitude }
#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};
    use ricemath_sky::{frames, time};

    const MARK: f64 = 123.456;
    const JD0: f64 = 2_451_545.0;
    const JD1: f64 = 2_460_000.5;

    /// Calls an export with a pointer to a local initialised to `$init`; gives (code, value).
    macro_rules! go {
        ($init:expr, $f:ident($($a:expr),*)) => {{
            let mut o = $init;
            let p = &raw mut o;
            // SAFETY: `p` points to a live, aligned local.
            let c = unsafe { $f($($a,)* p, core::ptr::null_mut()) };
            (c, o)
        }};
    }

    macro_rules! null {
        ($f:ident($($a:expr),*)) => {{
            // SAFETY: a null `out` is allowed and checked by the function.
            unsafe { $f($($a,)* core::ptr::null_mut(), core::ptr::null_mut()) }
        }};
    }

    macro_rules! zero {
        ($t:ident $($f:ident)*) => { $t { $($f: Default::default()),* } };
    }
    fn same(got: (i32, f64), want: f64) {
        assert_eq!((got.0, got.1.to_bits()), (0, want.to_bits()));
    }

    macro_rules! chk {
        ($f:ident($($a:expr),*) => $core:path) => {
            same(go!(MARK, $f($($a),*)), $core($($a),*).unwrap())
        };
    }

    // Given valid/invalid inputs, when exported, then bits, details and pointers agree.
    macro_rules! new_case {
        ($test:ident, $f:ident, $core:path, ($($a:expr),*), ($($bad:expr),*),
         $marker:expr, $convert:expr, $bits:expr, $code:expr, $field:literal, $null:expr) => {
            #[test]
            fn $test() {
                let mut out = $marker;
                let mut detail = dirty_detail();
                // SAFETY: output and detail are separate writable locals.
                assert_eq!(unsafe { $f($($a,)* &raw mut out, &raw mut detail) }, 0);
                let expected = ($convert)($core($($a),*).unwrap());
                assert_eq!(($bits)(out), ($bits)(expected));
                detail_eq(detail, 0, "", "");
                out = $marker;
                // SAFETY: output and detail are separate writable locals.
                let code = unsafe { $f($($bad,)* &raw mut out, &raw mut detail) };
                assert_eq!(code, $code);
                assert_eq!(($bits)(out), ($bits)($marker));
                assert_eq!(detail.code, code);
                text_eq(&detail.field, $field);
                // SAFETY: null output is accepted and checked before invalid inputs.
                let code = unsafe { $f($($bad,)* core::ptr::null_mut(), &raw mut detail) };
                assert_eq!(code, $null);
                detail_eq(detail, $null, "out", "the pointer is null");
            }
        };
    }
    new_case!(
        sun_horizontal_boundary,
        rm_sky_sun_horizontal,
        ricemath_sky::sun::sun_horizontal,
        (JD0, 64.0, 0.5, 0.0),
        (JD0, 64.0, f64::NAN, 0.0),
        RmSkyHorizontal {
            azimuth: MARK,
            altitude: MARK
        },
        RmSkyHorizontal::from,
        |v: RmSkyHorizontal| (v.azimuth.to_bits(), v.altitude.to_bits()),
        769,
        "latitude",
        1284
    );
    macro_rules! phase_case {
        ($test:ident, $c:ident, $core:ident, $ty:ident, $($field:ident),+) => {
            new_case!($test, $c, ricemath_sky::phases::$core, (JD0), (f64::NAN),
                $ty { $($field: MARK),+, ..$ty::from(ricemath_sky::phases::$core(JD0).unwrap()) },
                $ty::from, |v: $ty| (v, $(v.$field.to_bits()),+), 257, "jd_tt", 516);
        };
    }
    phase_case!(
        next_moon_apsis_boundary,
        rm_sky_next_moon_apsis,
        next_moon_apsis,
        RmSkyMoonApsis,
        jd_tt,
        distance
    );
    phase_case!(
        next_moon_node_boundary,
        rm_sky_next_moon_node,
        next_moon_node,
        RmSkyMoonNode,
        jd_tt
    );
    phase_case!(
        next_lunar_eclipse_boundary,
        rm_sky_next_lunar_eclipse,
        next_lunar_eclipse,
        RmSkyLunarEclipse,
        jd_tt,
        separation,
        umbral_magnitude,
        penumbral_magnitude
    );
    phase_case!(
        next_solar_eclipse_boundary,
        rm_sky_next_solar_eclipse,
        next_solar_eclipse,
        RmSkySolarEclipse,
        jd_tt,
        axis_distance
    );
    new_case!(
        next_solar_longitude_boundary,
        rm_sky_next_solar_longitude,
        ricemath_sky::sun_events::next_solar_longitude,
        (JD0, 0.0),
        (JD0, f64::NAN),
        MARK,
        core::convert::identity,
        f64::to_bits,
        513,
        "longitude",
        772
    );
    new_case!(
        equinox_solstice_boundary,
        rm_sky_equinox_solstice,
        ricemath_sky::sun_events::equinox_solstice,
        (2000, 0),
        (2000, 4),
        MARK,
        core::convert::identity,
        f64::to_bits,
        513,
        "k",
        772
    );
    #[test]
    fn shadow_radii_boundary() {
        let (mut umbra, mut penumbra) = (MARK, MARK);
        let mut detail = dirty_detail();
        let invoke = |jd, u, p, d| {
            // SAFETY: tests pass null or separate aligned writable locals.
            unsafe { rm_sky_lunar_shadow_radii(jd, u, p, d) }
        };
        assert_eq!(
            invoke(JD0, &raw mut umbra, &raw mut penumbra, &raw mut detail),
            0
        );
        let expected = ricemath_sky::phases::lunar_shadow_radii(JD0).unwrap();
        let bits = |u: f64, p: f64| (u.to_bits(), p.to_bits());
        assert_eq!(bits(umbra, penumbra), bits(expected.0, expected.1));
        detail_eq(detail, 0, "", "");
        (umbra, penumbra) = (MARK, MARK);
        let bad = invoke(f64::NAN, &raw mut umbra, &raw mut penumbra, &raw mut detail);
        assert_eq!(bad, 257);
        assert_eq!(bits(umbra, penumbra), bits(MARK, MARK));
        assert_eq!(detail.code, 257);
        text_eq(&detail.field, "jd_tt");
        for (u, p, code, field) in [
            (core::ptr::null_mut(), &raw mut penumbra, 516, "umbra"),
            (&raw mut umbra, core::ptr::null_mut(), 772, "penumbra"),
            (core::ptr::null_mut(), core::ptr::null_mut(), 516, "umbra"),
        ] {
            assert_eq!(invoke(f64::NAN, u, p, &raw mut detail), code);
            detail_eq(detail, code, field, "the pointer is null");
            assert_eq!(bits(umbra, penumbra), bits(MARK, MARK));
        }
    }
    new_case!(
        weekday_boundary,
        rm_sky_day_of_week,
        time::day_of_week,
        (2_440_587.5),
        (f64::NAN),
        123_u32,
        core::convert::identity,
        core::convert::identity::<u32>,
        257,
        "jd",
        516
    );
    new_case!(
        ordinal_boundary,
        rm_sky_day_of_year,
        time::day_of_year,
        (2000, 12, 31),
        (2000, 13, 31),
        123_u32,
        core::convert::identity,
        core::convert::identity::<u32>,
        513,
        "month",
        1028
    );
    new_case!(
        unix_to_jd_boundary,
        rm_sky_jd_from_unix,
        time::jd_from_unix,
        (0.0),
        (f64::INFINITY),
        MARK,
        core::convert::identity,
        f64::to_bits,
        257,
        "seconds",
        516
    );
    new_case!(
        jd_to_unix_boundary,
        rm_sky_unix_from_jd,
        time::unix_from_jd,
        (2_440_587.5),
        (f64::NAN),
        MARK,
        core::convert::identity,
        f64::to_bits,
        257,
        "jd",
        516
    );
    new_case!(
        equation_boundary,
        rm_sky_equation_of_time,
        ricemath_sky::sun::equation_of_time,
        (JD0),
        (f64::NAN),
        MARK,
        core::convert::identity,
        f64::to_bits,
        257,
        "jd_tt",
        516
    );
    new_case!(
        hour_angle_boundary,
        rm_sky_sun_hour_angle,
        ricemath_sky::sun::sun_hour_angle,
        (JD0, 64.0, 0.0),
        (JD0, 64.0, f64::NAN),
        MARK,
        core::convert::identity,
        f64::to_bits,
        769,
        "longitude",
        1028
    );
    new_case!(
        moon_topocentric_boundary,
        rm_sky_moon_topocentric,
        ricemath_sky::moon::moon_topocentric,
        (JD0, 64.0, 0.5, 0.0, 0.0),
        (JD0, 64.0, 0.5, 0.0, f64::NAN),
        RmSkyEquatorial {
            right_ascension: MARK,
            declination: MARK
        },
        RmSkyEquatorial::from,
        |v: RmSkyEquatorial| (v.right_ascension.to_bits(), v.declination.to_bits()),
        1281,
        "height_m",
        1540
    );
    new_case!(
        moon_horizontal_boundary,
        rm_sky_moon_horizontal,
        ricemath_sky::moon::moon_horizontal,
        (JD0, 64.0, 0.5, 0.0, 0.0),
        (JD0, 64.0, 0.5, f64::NAN, 0.0),
        RmSkyHorizontal {
            azimuth: MARK,
            altitude: MARK
        },
        RmSkyHorizontal::from,
        |v: RmSkyHorizontal| (v.azimuth.to_bits(), v.altitude.to_bits()),
        1025,
        "longitude",
        1540
    );

    #[test]
    fn easter_boundary() {
        let (mut month, mut day) = (123, 456);
        let mut detail = dirty_detail();
        // SAFETY: all pointers refer to separate writable locals.
        let code =
            unsafe { rm_sky_gregorian_easter(2024, &raw mut month, &raw mut day, &raw mut detail) };
        assert_eq!(code, 0);
        assert_eq!((month, day), time::gregorian_easter(2024).unwrap());
        detail_eq(detail, 0, "", "");
        // SAFETY: all pointers refer to separate writable locals.
        let code =
            unsafe { rm_sky_gregorian_easter(1582, &raw mut month, &raw mut day, &raw mut detail) };
        assert_eq!(code, 257);
        assert_eq!((month, day), (3, 31));
        detail_eq(detail, 257, "year", "must be in 1583 ..= 9999");
        for (m, d, code, field) in [
            (core::ptr::null_mut(), &raw mut day, 516, "month"),
            (&raw mut month, core::ptr::null_mut(), 772, "day"),
            (core::ptr::null_mut(), core::ptr::null_mut(), 516, "month"),
        ] {
            // SAFETY: pointers are null or refer to separate writable locals.
            let got = unsafe { rm_sky_gregorian_easter(1582, m, d, &raw mut detail) };
            assert_eq!(got, code);
            detail_eq(detail, code, field, "the pointer is null");
            assert_eq!((month, day), (3, 31));
        }
    }

    #[test]
    fn scalar_exports_match_core() {
        for jd in [JD0, JD1] {
            chk! { rm_sky_mean_obliquity(jd) => frames::mean_obliquity }
            chk! { rm_sky_greenwich_mean_sidereal_time(jd) => frames::greenwich_mean_sidereal_time }
        }
        for y in [1990.0, 2024.5] {
            chk! { rm_sky_delta_t(y) => time::delta_t }
        }
        chk! { rm_sky_tt_from_ut1(JD0, 63.8) => time::tt_from_ut1 }
        chk! { rm_sky_ut1_from_tt(JD0, 63.8) => time::ut1_from_tt }
        chk! { rm_sky_greenwich_apparent_sidereal_time(JD1, 2_460_000.500_8) => frames::greenwich_apparent_sidereal_time }
        chk! { rm_sky_angular_separation(0.1, 0.2, 2.0, -0.5) => frames::angular_separation }
        chk! { rm_sky_julian_day(2000, 1, 1.5) => time::julian_day }
        chk! { rm_sky_julian_day(1858, 11, 17.0) => time::julian_day }
    }

    macro_rules! chs {
        ($f:ident($($a:expr),*) => $core:path, $t:ident { $($fl:ident),* }) => {{
            let (c, g) = go!(zero! { $t $($fl)* }, $f($($a),*));
            let w = $core($($a),*).unwrap();
            assert_eq!(c, 0);            $(assert_eq!(g.$fl.to_bits(), w.$fl.to_bits());)*
        }};
    }

    #[test]
    fn struct_exports_match_core() {
        for jd in [JD0, JD1] {
            let (c, g) = go!(
                zero! { RmSkyCalendarDateValues year month day },
                rm_sky_calendar_date(jd)
            );
            let w = time::calendar_date(jd).unwrap();
            assert!(
                c == 0
                    && g.year == w.year
                    && g.month == w.month
                    && g.day.to_bits() == w.day.to_bits()
            );
            chs! { rm_sky_nutation(jd) => frames::nutation, RmSkyNutationValues { longitude, obliquity } }
        }
        chs! { rm_sky_ecliptic_to_equatorial(1.0, 0.1, 0.409) => frames::ecliptic_to_equatorial, RmSkyEquatorial { right_ascension, declination } }
        chs! { rm_sky_equatorial_to_horizontal(0.5, 0.2, 0.9) => frames::equatorial_to_horizontal, RmSkyHorizontal { azimuth, altitude } }
    }

    #[test]
    fn error_codes_and_marker() {
        let r = [
            go!(MARK, rm_sky_julian_day(2000, 13, 1.0)),
            go!(MARK, rm_sky_mean_obliquity(f64::NAN)),
            go!(MARK, rm_sky_angular_separation(0.0, 2.0, 0.0, 0.0)),
        ];
        for ((c, v), want) in r.into_iter().zip([513, 257, 513]) {
            assert_eq!((c, v.to_bits()), (want, MARK.to_bits()));
        }
    }

    #[test]
    fn null_out() {
        assert_eq!(null!(rm_sky_mean_obliquity(0.0)), 516);
        assert_eq!(null!(rm_sky_julian_day(2000, 1, 1.0)), 1028);
        assert_eq!(null!(rm_sky_angular_separation(0.0, 0.0, 0.0, 0.0)), 1284);
    }

    #[test]
    fn error_code_cases() {
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &["x"]), 2);
        let e = Error::InvalidInput {
            name: "q",
            reason: "r",
        };
        assert_eq!(error_code(&e, &["x"]), 1);
    }

    fn name_of(code: i32) -> &'static str {
        // SAFETY: the pointer is a static, 0-terminated C string.
        let s = unsafe { CStr::from_ptr(rm_sky_error_kind_name(code)) };
        s.to_str().unwrap()
    }

    #[test]
    fn kinds_names_version() {
        assert_eq!(rm_sky_error_kind(513), 1);
        let names = ["ok", "invalid_input", "no_value", "no_convergence"];
        let more = ["null_pointer", "panic", "unknown_error"];
        let optional = ["bad_correlation", "unavailable"];
        for (code, n) in (0..).zip(names.into_iter().chain(more).chain(optional)) {
            assert_eq!(name_of(code), n);
        }
        assert_eq!([name_of(99), name_of(9)], ["unknown"; 2]);
        // SAFETY: the pointer is a static, 0-terminated C string.
        let v = unsafe { CStr::from_ptr(rm_sky_version()) };
        assert_eq!(v.to_str().unwrap(), ricemath_sky::VERSION);
    }

    #[test]
    fn layouts() {
        let sizes = [
            size_of::<RmSkyEquatorial>(),
            size_of::<RmSkyHorizontal>(),
            size_of::<RmSkyNutationValues>(),
            size_of::<RmSkyCalendarDateValues>(),
        ];
        assert_eq!(sizes, [16; 4]);
        let at = [
            offset_of!(RmSkyEquatorial, declination),
            offset_of!(RmSkyHorizontal, altitude),
            offset_of!(RmSkyNutationValues, obliquity),
            offset_of!(RmSkyCalendarDateValues, day),
        ];
        assert_eq!(at, [8; 4]);
        assert_eq!(offset_of!(RmSkyCalendarDateValues, month), 4);
    }

    fn dirty_detail() -> RmSkyErrorDetail {
        RmSkyErrorDetail {
            code: -1,
            set: u32::MAX,
            expected: 1,
            found: 2,
            index: 3,
            expected_value: 4.0,
            found_value: 5.0,
            field: [1; 32],
            reason: [1; 128],
        }
    }

    fn text_eq(bytes: &[c_char], want: &str) {
        let end = bytes.iter().position(|b| *b == 0).unwrap();
        let mut text = [0; 128];
        for (dst, src) in text.iter_mut().zip(bytes) {
            let [byte] = src.to_ne_bytes();
            *dst = byte;
        }
        assert_eq!(
            core::str::from_utf8(text.get(..end).unwrap()).unwrap(),
            want
        );
        assert!(bytes.iter().skip(end).all(|b| *b == 0));
    }

    fn detail_eq(d: RmSkyErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!(d.code, code);
        assert_eq!((d.set, d.expected, d.found, d.index), (0, 0, 0, 0));
        assert_eq!(
            (d.expected_value.to_bits(), d.found_value.to_bits()),
            (0, 0)
        );
        text_eq(&d.field, field);
        text_eq(&d.reason, reason);
    }

    #[test]
    fn detail_layout() {
        assert_eq!(size_of::<RmSkyErrorDetail>(), 208);
        assert_eq!(
            [
                offset_of!(RmSkyErrorDetail, code),
                offset_of!(RmSkyErrorDetail, set),
                offset_of!(RmSkyErrorDetail, expected),
                offset_of!(RmSkyErrorDetail, found),
                offset_of!(RmSkyErrorDetail, index),
                offset_of!(RmSkyErrorDetail, expected_value),
                offset_of!(RmSkyErrorDetail, found_value),
                offset_of!(RmSkyErrorDetail, field),
                offset_of!(RmSkyErrorDetail, reason),
            ],
            [0, 4, 8, 16, 24, 32, 40, 48, 80]
        );
        assert_eq!(
            [
                RM_SKY_DETAIL_EXPECTED,
                RM_SKY_DETAIL_FOUND,
                RM_SKY_DETAIL_INDEX,
                RM_SKY_DETAIL_EXPECTED_VALUE,
                RM_SKY_DETAIL_FOUND_VALUE
            ],
            [1, 2, 4, 8, 16]
        );
    }

    macro_rules! failed_detail {
        ($f:ident($($a:expr),*), $code:expr, $field:expr, $reason:expr) => {{
            let mut out = MARK;
            let mut d = dirty_detail();
            // SAFETY: the output and detail are separate aligned, writable locals.
            let code = unsafe { $f($($a,)* &raw mut out, &raw mut d) };
            assert_eq!((code, out.to_bits()), ($code, MARK.to_bits()));
            detail_eq(d, $code, $field, $reason);
            assert_eq!(go!(MARK, $f($($a),*)), ($code, MARK));
        }};
    }

    #[test]
    fn failed_calls_fill_details_and_preserve_output() {
        failed_detail!(
            rm_sky_julian_day(2000, 13, 1.0),
            513,
            "month",
            "must be in 1 ..= 12"
        );
        failed_detail!(
            rm_sky_mean_obliquity(f64::NAN),
            257,
            "jd_tt",
            "must be finite and within 365250 days of J2000.0"
        );
        failed_detail!(
            rm_sky_angular_separation(0.0, 2.0, 0.0, 0.0),
            513,
            "dec1",
            "must be finite and in [-pi/2, pi/2]"
        );
        let mut d = dirty_detail();
        // SAFETY: null output is permitted; detail is aligned and writable.
        let code = unsafe { rm_sky_mean_obliquity(f64::NAN, core::ptr::null_mut(), &raw mut d) };
        assert_eq!(code, 516);
        detail_eq(d, 516, "out", "the pointer is null");
        assert_eq!(null!(rm_sky_mean_obliquity(f64::NAN)), 516);
        let mut out = MARK;
        // SAFETY: output and detail are separate aligned, writable locals.
        let code = unsafe { rm_sky_mean_obliquity(JD0, &raw mut out, &raw mut d) };
        assert_eq!(code, 0);
        detail_eq(d, 0, "", "");
    }

    #[test]
    fn faults_preserve_core_names_and_reasons() {
        let e = Error::InvalidInput {
            name: "month",
            reason: "must be in 1 ..= 12",
        };
        detail_eq(
            fault_of(&e, &["year", "month", "day"]).detail(),
            513,
            "month",
            "must be in 1 ..= 12",
        );
        detail_eq(
            fault_of(&e, &["x"]).detail(),
            1,
            "month",
            "must be in 1 ..= 12",
        );
        let reason = "the body state must be finite and the declination at most pi/2 in magnitude";
        detail_eq(
            fault_of(&Error::NoValue { reason }, &[]).detail(),
            2,
            "",
            reason,
        );
        let reason = "no lunar quarter bracketed in ten days";
        detail_eq(
            fault_of(&Error::NoConvergence { reason }, &[]).detail(),
            3,
            "",
            reason,
        );
    }

    #[test]
    fn copy_text_handles_empty_and_short_utf8_buffers() {
        // Given zero-filled buffers ending inside a four-byte character, when
        // copied, then only a complete character fits and the final nul remains.
        let mut empty = [];
        copy_text(&mut empty, "🌑x");
        assert_eq!(empty, []);
        for capacity in 1..=5 {
            let mut storage = [0; 5];
            let (buffer, _) = storage.split_at_mut(capacity);
            copy_text(buffer, "🌑x");
            let expected = if capacity == 5 {
                [0xf0, 0x9f, 0x8c, 0x91, 0]
            } else {
                [0; 5]
            };
            assert_eq!(storage.map(|value| value.to_ne_bytes()[0]), expected);
        }
    }

    #[test]
    fn detail_text_truncates_at_utf8_boundaries() {
        let thirty = "123456789012345678901234567890";
        let thirty_one = "1234567890123456789012345678901";
        for (text, want) in [
            (thirty_one, thirty_one),
            ("12345678901234567890123456789012", thirty_one),
            ("1234567890123456789012345678901234567890", thirty_one),
            ("123456789012345678901234567890é", thirty),
        ] {
            let d = Fault {
                code: 1,
                field: text,
                reason: text,
            }
            .detail();
            text_eq(&d.field, want);
            text_eq(&d.reason, text);
        }
        let prefix = concat!(
            "123456789012345678901234567890123456789012345678901234567890123",
            "123456789012345678901234567890123456789012345678901234567890123"
        );
        let mut buffer = [0; 128];
        copy_text(
            &mut buffer,
            concat!(
                "123456789012345678901234567890123456789012345678901234567890123",
                "123456789012345678901234567890123456789012345678901234567890123é"
            ),
        );
        text_eq(&buffer, prefix);
    }

    #[cfg(feature = "std")]
    #[test]
    fn panic_fills_detail_after_unwind() {
        let mut out = MARK;
        let mut d = dirty_detail();
        // SAFETY: output is an aligned, writable local.
        let result = unsafe { call::<f64, f64>(&raw mut out, &[], || panic!("test panic")) };
        assert_eq!(finish(result, &raw mut d), 5);
        detail_eq(d, 5, "", "the library had an internal error");
        assert_eq!(out.to_bits(), MARK.to_bits());
    }

    #[cfg(feature = "std")]
    #[test]
    fn concurrent_calls_use_their_own_details() {
        std::thread::scope(|scope| {
            scope.spawn(|| {
                failed_detail!(
                    rm_sky_julian_day(2000, 13, 1.0),
                    513,
                    "month",
                    "must be in 1 ..= 12"
                );
            });
            scope.spawn(|| {
                failed_detail!(
                    rm_sky_mean_obliquity(f64::NAN),
                    257,
                    "jd_tt",
                    "must be finite and within 365250 days of J2000.0"
                );
            });
            scope.spawn(|| {
                failed_detail!(
                    rm_sky_angular_separation(0.0, 2.0, 0.0, 0.0),
                    513,
                    "dec1",
                    "must be finite and in [-pi/2, pi/2]"
                );
            });
            scope.spawn(|| {
                failed_detail!(
                    rm_sky_delta_t(f64::NAN),
                    257,
                    "year",
                    "must be finite and in [-9999, 9999]"
                );
            });
        });
    }
    #[test]
    fn position_and_phase_exports_match_core() {
        use ricemath_sky::{moon, phases, sun};
        for jd in [JD0, JD1] {
            chs! { rm_sky_sun_position(jd) => sun::sun_position, RmSkySunPositionValues { true_longitude, apparent_longitude, distance, right_ascension, declination } }
            chs! { rm_sky_moon_position(jd) => moon::moon_position, RmSkyMoonPositionValues { longitude, latitude, distance, parallax, apparent_longitude, right_ascension, declination } }
            chs! { rm_sky_moon_illumination(jd) => phases::moon_illumination, RmSkyMoonIlluminationValues { elongation, phase_angle, illuminated_fraction } }
        }
    }
    #[test]
    fn quarter_export_matches_core() {
        for jd in [JD0, JD1] {
            let (code, got) =
                go! { zero! { RmSkyMoonQuarter quarter jd_tt }, rm_sky_next_moon_quarter(jd) };
            let want = ricemath_sky::next_moon_quarter(jd).unwrap();
            let quarter = match want.quarter {
                ricemath_sky::Quarter::New => 0,
                ricemath_sky::Quarter::FirstQuarter => 1,
                ricemath_sky::Quarter::Full => 2,
                ricemath_sky::Quarter::LastQuarter => 3,
                _ => -1,
            };
            assert_eq!(
                (code, got.quarter, got.jd_tt.to_bits()),
                (0, quarter, want.jd_tt.to_bits())
            );
        }
    }
    #[test]
    fn geometry_exports_match_core() {
        use ricemath_sky::{illumination, parallax, refraction};
        chs! { rm_sky_geocentric_observer(0.9, 100.0) => parallax::geocentric_observer, RmSkyObserverPosition { rho_sin, rho_cos } }
        chs! { rm_sky_topocentric_equatorial(1.0, 0.2, 384_400.0, 0.9, 100.0, 2.0) => parallax::topocentric_equatorial, RmSkyEquatorial { right_ascension, declination } }
        chk! { rm_sky_refraction_from_apparent(0.1, 1010.0, 10.0) => refraction::refraction_from_apparent }
        chk! { rm_sky_refraction_from_true(0.1, 1010.0, 10.0) => refraction::refraction_from_true }
        chk! { rm_sky_phase_angle(1.5, 1.496e8, 384_400.0) => illumination::phase_angle }
        chk! { rm_sky_illuminated_fraction(1.0) => illumination::illuminated_fraction }
        chk! { rm_sky_bright_limb_angle(1.0, 0.2, 2.0, -0.1) => illumination::bright_limb_angle }
    }
    fn event_marker() -> RmSkyDayEvents {
        RmSkyDayEvents {
            rise: MARK,
            transit: MARK,
            set: MARK,
            has_rise: -1,
            has_transit: -1,
            has_set: -1,
        }
    }
    fn events_eq(got: (i32, RmSkyDayEvents), want: ricemath_sky::DayEvents) {
        assert_eq!(got.0, 0);
        for (value, has, expected) in [
            (got.1.rise, got.1.has_rise, want.rise),
            (got.1.transit, got.1.has_transit, want.transit),
            (got.1.set, got.1.has_set, want.set),
        ] {
            assert_eq!(has, i32::from(expected.is_some()));
            if let Some(expected) = expected {
                assert_eq!(value.to_bits(), expected.to_bits());
            } else {
                assert!(value.is_nan());
            }
        }
    }
    macro_rules! event_same {
        ($f:ident($($a:expr),*) => $want:expr) => {
            events_eq(go!(event_marker(), $f($($a),*)), $want.unwrap());
        };
    }
    #[test]
    fn event_exports_match_core() {
        for (jd, dt, lat) in [(JD1, 69.0, 0.8985), (2_451_544.5, 63.8, 1.36)] {
            let want = ricemath_sky::sun_rise_set(jd, dt, lat, 0.0).unwrap();
            if lat > 1.0 {
                assert!(want.rise.is_none() && want.set.is_none());
            }
            events_eq(
                go!(event_marker(), rm_sky_sun_rise_set(jd, dt, lat, 0.0)),
                want,
            );
        }
        event_same! { rm_sky_moon_rise_set(JD1, 69.0, 0.8985, 0.0) => ricemath_sky::moon_rise_set(JD1, 69.0, 0.8985, 0.0) }
        for (code, kind) in [
            (0, ricemath_sky::Twilight::Civil),
            (1, ricemath_sky::Twilight::Nautical),
            (2, ricemath_sky::Twilight::Astronomical),
        ] {
            event_same! { rm_sky_twilight(JD1, 69.0, 0.8985, 0.0, code) => ricemath_sky::twilight(JD1, 69.0, 0.8985, 0.0, kind) }
        }
    }
    unsafe extern "C" fn fixed_body(ctx: *mut c_void, jd_tt: f64, out: *mut RmSkyBodyState) -> i32 {
        assert!(jd_tt >= JD1 + 69.0 / 86400.0);
        // SAFETY: the test supplies a context pointing to an initialized body state.
        let state = unsafe { ctx.cast::<RmSkyBodyState>().read() };
        // SAFETY: the wrapper supplies an aligned, writable local state.
        unsafe { out.write(state) };
        0
    }
    unsafe extern "C" fn failing_body(
        ctx: *mut c_void,
        _jd_tt: f64,
        _out: *mut RmSkyBodyState,
    ) -> i32 {
        assert!(ctx.is_null());
        7
    }
    #[test]
    fn callback_events_match_core() {
        let mut state = RmSkyBodyState {
            right_ascension: 0.0,
            declination: 1.4,
            standard_altitude: 0.0,
        };
        let ctx = (&raw mut state).cast();
        let want = ricemath_sky::rise_transit_set(JD1, 69.0, 1.0, 0.0, |_| {
            Ok(ricemath_sky::BodyState {
                right_ascension: 0.0,
                declination: 1.4,
                standard_altitude: 0.0,
            })
        })
        .unwrap();
        assert!(want.rise.is_none() && want.set.is_none() && want.transit.is_some());
        events_eq(
            go!(
                event_marker(),
                rm_sky_rise_transit_set(JD1, 69.0, 1.0, 0.0, Some(fixed_body), ctx)
            ),
            want,
        );
    }
    macro_rules! event_failure {
        ($f:ident($($a:expr),*), $code:expr, $field:expr, $reason:expr) => {{
            let mut out = event_marker();
            let mut d = dirty_detail();
            // SAFETY: output and detail are separate aligned, writable locals.
            let code = unsafe { $f($($a,)* &raw mut out, &raw mut d) };
            assert_eq!((code, out), ($code, event_marker()));
            detail_eq(d, $code, $field, $reason);
            assert_eq!(go!(event_marker(), $f($($a),*)), ($code, event_marker()));
        }};
    }
    macro_rules! codes {
        ($($code:expr => $value:expr),*) => { $(assert_eq!($code, $value);)* };
    }
    #[test]
    fn event_errors_and_details() {
        for kind in [3, -1] {
            event_failure! { rm_sky_twilight(JD1, 69.0, 0.8985, 0.0, kind), 1281, "kind", "the code is not 0, 1 or 2" }
        }
        event_failure! { rm_sky_sun_rise_set(JD1, 69.0, 2.0, 0.0), 769, "latitude", "must be finite and in [-pi/2, pi/2]" }
        event_failure! { rm_sky_rise_transit_set(JD1, 69.0, 1.0, 0.0, Some(failing_body), core::ptr::null_mut()), 1281, "body", "the body callback returned a nonzero code" }
        event_failure! { rm_sky_rise_transit_set(JD1, 69.0, 1.0, 0.0, None, core::ptr::null_mut()), 1284, "body", "the pointer is null" }
        let mut d = dirty_detail();
        let ctx = core::ptr::null_mut();
        let out = core::ptr::null_mut();
        // SAFETY: null output is permitted; detail is aligned and writable.
        let code =
            unsafe { rm_sky_rise_transit_set(JD1, 69.0, 1.0, 0.0, None, ctx, out, &raw mut d) };
        assert_eq!(code, 1796);
        detail_eq(d, 1796, "out", "the pointer is null");
        codes! { null!(rm_sky_rise_transit_set(JD1, 69.0, 1.0, 0.0, None, core::ptr::null_mut())) => 1796,
        null!(rm_sky_twilight(JD1, 69.0, 1.0, 0.0, 3)) => 1540,
        null!(rm_sky_sun_position(JD0)) => 516,
        null!(rm_sky_geocentric_observer(0.9, 100.0)) => 772,
        null!(rm_sky_phase_angle(1.5, 1.496e8, 384_400.0)) => 1028,
        null!(rm_sky_sun_rise_set(JD1, 69.0, 0.8985, 0.0)) => 1284,
        null!(rm_sky_topocentric_equatorial(1.0, 0.2, 384_400.0, 0.9, 100.0, 2.0)) => 1796 }
    }
    #[test]
    fn position_event_layouts() {
        codes! { size_of::<RmSkySunPositionValues>() => 40, size_of::<RmSkyMoonPositionValues>() => 56,
        size_of::<RmSkyObserverPosition>() => 16, size_of::<RmSkyMoonIlluminationValues>() => 24,
        size_of::<RmSkyMoonQuarter>() => 16, size_of::<RmSkyBodyState>() => 24, size_of::<RmSkyDayEvents>() => 40,
        offset_of!(RmSkyMoonQuarter, jd_tt) => 8, offset_of!(RmSkyDayEvents, rise) => 0,
        offset_of!(RmSkyDayEvents, transit) => 8, offset_of!(RmSkyDayEvents, set) => 16,
        offset_of!(RmSkyDayEvents, has_rise) => 24, offset_of!(RmSkyDayEvents, has_transit) => 28, offset_of!(RmSkyDayEvents, has_set) => 32 }
    }
    #[test]
    fn quarter_and_twilight_codes() {
        codes! { RM_SKY_QUARTER_NEW => 0, RM_SKY_QUARTER_FIRST_QUARTER => 1, RM_SKY_QUARTER_FULL => 2, RM_SKY_QUARTER_LAST_QUARTER => 3 }
        codes! { RM_SKY_TWILIGHT_CIVIL => 0, RM_SKY_TWILIGHT_NAUTICAL => 1, RM_SKY_TWILIGHT_ASTRONOMICAL => 2 }
    }
}
