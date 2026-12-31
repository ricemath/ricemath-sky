//! Atmospheric refraction, in radians, from the apparent altitude and from the true altitude.
//!
//! Citation: source: none (no external source text was read); locator: missing; read: none.
//!
//! Bennett's cotangent form ([`refraction_from_apparent`]) is the refraction for an altitude
//! that already includes it. Saemundsson's form ([`refraction_from_true`]) is the refraction
//! for an airless altitude. Both are multiplied by the pressure and temperature factor
//! `(P / 1010) * (283 / (273 + T))`, with `P` in hectopascals and `T` in degrees Celsius.
//! Near the zenith the cotangent is slightly negative, and the result is clipped to 0.
//!
//! `true altitude = apparent altitude - refraction_from_apparent`. `apparent altitude = true
//! altitude + refraction_from_true`. At 1010 hPa and 10 C the two forms agree to 0.1 arcminute.

use core::f64::consts::FRAC_PI_2;

use crate::error::{Error, invalid};
use crate::frames::pair1;
use crate::uncertain::{
    Correlation, Input, Measured, Propagated, Uncertain, UncertainError, Warning, WarningKind,
    check_corr, check_std, input, join, near_limit, output, split,
};

/// The lowest accepted altitude: -2 degrees, in radians.
const MIN_ALTITUDE: f64 = -2.0 * (core::f64::consts::PI / 180.0);

/// Checks the shared inputs, in the order of the arguments.
fn check_inputs(altitude: f64, pressure_hpa: f64, temperature_c: f64) -> Result<(), Error> {
    if !(altitude.is_finite() && (MIN_ALTITUDE..=FRAC_PI_2).contains(&altitude)) {
        return Err(invalid(
            "altitude",
            "must be finite and in [-2 degrees, pi/2]",
        ));
    }
    if !(pressure_hpa.is_finite() && pressure_hpa >= 0.0) {
        return Err(invalid("pressure_hpa", "must be finite and at least 0"));
    }
    if !(temperature_c.is_finite() && temperature_c > -273.0) {
        return Err(invalid("temperature_c", "must be finite and above -273"));
    }
    Ok(())
}

/// Clips a refraction in arcminutes at 0, applies the pressure and temperature factor, and
/// converts the result to radians: `max(0, raw) * (P / 1010) * (283 / (273 + T)) / 60` degrees.
fn scaled_radians(raw_arcmin: f64, pressure_hpa: f64, temperature_c: f64) -> f64 {
    let arcmin =
        libm::fmax(raw_arcmin, 0.0) * (pressure_hpa / 1_010.0) * (283.0 / (273.0 + temperature_c))
            / 60.0;
    arcmin.to_radians()
}

/// Gives how much the air lifts a body, from the height that you see. Use it to find the true
/// height.
///
/// The atmospheric refraction in radians for an apparent altitude: Bennett's cotangent form.
///
/// Citation: source: none read (see `spec/refraction.yaml`); locator: missing; read: none.
///
/// With `h` the altitude in degrees and
/// `k = (pressure_hpa / 1010) * (283 / (273 + temperature_c))`:
///
/// ```text
/// R = max(0, 1 / tan(h + 7.31 / (h + 4.4))) * k    arcminutes
/// ```
///
/// The result is `R / 60` degrees, in radians. The altitude is turned into degrees first
/// (`altitude.to_degrees()`). The argument of the tangent is that degree sum, then
/// `to_radians` (not `deg_to_rad`, which removes whole turns).
///
/// `altitude` is radians, finite, and in `[-2 degrees, pi/2]`. `pressure_hpa` is finite and
/// at least 0. `temperature_c` is finite and above -273. The true altitude is the apparent
/// altitude minus this result.
///
/// # Usage
///
/// Use this to subtract refraction from an observed apparent altitude; use
/// [`refraction_from_true`] to add refraction to an airless altitude.
/// `altitude` is finite radians in `[-2 degrees, pi/2]`; `pressure_hpa` is finite
/// hectopascals at least zero; `temperature_c` is finite Celsius above -273.
/// Do not pass degrees or kelvin. Zero pressure gives zero refraction, and
/// negative values of the underlying zenith formula are clipped to zero.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order:
///
/// - `"altitude"`: not finite, or outside `[-2 degrees, pi/2]`
/// - `"pressure_hpa"`: not finite, or below 0
/// - `"temperature_c"`: not finite, or not above -273
///
/// # Examples
///
/// ```
/// use ricemath_sky::refraction_from_apparent;
/// // No air: the refraction is 0.
/// let none = refraction_from_apparent(0.0, 0.0, 10.0).unwrap();
/// assert!(none.abs() <= 1e-17);
/// // At the horizon, 1010 hPa and 10 C, about 34 arcminutes.
/// let horizon = refraction_from_apparent(0.0, 1_010.0, 10.0).unwrap();
/// let arcmin = horizon.to_degrees() * 60.0;
/// assert!(arcmin > 33.0 && arcmin < 36.0);
/// ```
///
/// # See also
///
/// [`refraction_from_true`] starts from an airless altitude;
/// [`crate::equatorial_to_horizontal`] supplies an airless horizontal direction.
///
/// Background: [Atmospheric refraction](https://en.wikipedia.org/wiki/Atmospheric_refraction).
///
/// # References
///
/// Method: `docs/methods/refraction.md#refraction_from_apparent`. Status: gap: the only named source (Bennett 1982) was not read; fitted constants.
///
/// - Bennett, G. G. (1982), The Calculation of Astronomical Refraction in Marine Navigation, Journal of Navigation, 35, 255-259, doi:10.1017/s0373463300022037; not read: no one has read this work yet; locator: missing; read: none.
pub fn refraction_from_apparent(
    altitude: f64,
    pressure_hpa: f64,
    temperature_c: f64,
) -> Result<f64, Error> {
    check_inputs(altitude, pressure_hpa, temperature_c)?;
    let h = altitude.to_degrees();
    // Degree sum first, then `to_radians`: not `deg_to_rad`, which drops whole turns.
    let bend = h + 7.31 / (h + 4.4);
    let raw = 1.0 / libm::tan(bend.to_radians());
    Ok(scaled_radians(raw, pressure_hpa, temperature_c))
}

/// Gives how much the air lifts a body, from the true height. Use it to find the height that you
/// will see.
///
/// The atmospheric refraction in radians for a true (airless) altitude: Saemundsson's
/// cotangent form.
///
/// Citation: source: none read (see `spec/refraction.yaml`); locator: missing; read: none.
///
/// With `h` the altitude in degrees and
/// `k = (pressure_hpa / 1010) * (283 / (273 + temperature_c))`:
///
/// ```text
/// R = max(0, 1.02 / tan(h + 10.3 / (h + 5.11))) * k    arcminutes
/// ```
///
/// The result is `R / 60` degrees, in radians. The altitude is turned into degrees first
/// (`altitude.to_degrees()`). The argument of the tangent is that degree sum, then
/// `to_radians` (not `deg_to_rad`, which removes whole turns).
///
/// `altitude` is radians, finite, and in `[-2 degrees, pi/2]`. `pressure_hpa` is finite and
/// at least 0. `temperature_c` is finite and above -273. The apparent altitude is the true
/// altitude plus this result.
///
/// # Usage
///
/// Use this to add refraction to a computed airless altitude; use
/// [`refraction_from_apparent`] to remove refraction from an observed altitude.
/// `altitude` is finite radians in `[-2 degrees, pi/2]`; `pressure_hpa` is finite
/// hectopascals at least zero; `temperature_c` is finite Celsius above -273.
/// Do not pass degrees or kelvin. Zero pressure gives zero refraction, and
/// negative values of the underlying zenith formula are clipped to zero.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order:
///
/// - `"altitude"`: not finite, or outside `[-2 degrees, pi/2]`
/// - `"pressure_hpa"`: not finite, or below 0
/// - `"temperature_c"`: not finite, or not above -273
///
/// # Examples
///
/// ```
/// use ricemath_sky::refraction_from_true;
/// // No air: the refraction is 0.
/// let none = refraction_from_true(0.0, 0.0, 10.0).unwrap();
/// assert!(none.abs() <= 1e-17);
/// ```
///
/// # See also
///
/// [`refraction_from_apparent`] starts from an observed apparent altitude;
/// [`crate::equatorial_to_horizontal`] supplies the true altitude to correct.
///
/// Background: [Atmospheric refraction](https://en.wikipedia.org/wiki/Atmospheric_refraction).
///
/// # References
///
/// Method: `docs/methods/refraction.md#refraction_from_true`. Status: gap: the only named source (Saemundsson 1986) was not read; fitted constants.
///
/// - Saemundsson, T. (1986), title not given in the spec; not checked; not read: no one has read this work yet; locator: missing; read: none.
pub fn refraction_from_true(
    altitude: f64,
    pressure_hpa: f64,
    temperature_c: f64,
) -> Result<f64, Error> {
    check_inputs(altitude, pressure_hpa, temperature_c)?;
    let h = altitude.to_degrees();
    // Degree sum first, then `to_radians`: not `deg_to_rad`, which drops whole turns.
    let bend = h + 10.3 / (h + 5.11);
    let raw = 1.02 / libm::tan(bend.to_radians());
    Ok(scaled_radians(raw, pressure_hpa, temperature_c))
}

// ---------------------------------------------------------------------------------------------
// Numbers with an uncertainty: the `_u` and `_propagate` forms. The derivatives are written out
// from the formula. The one seam is the clamp `max(raw, 0)` where the raw refraction crosses 0
// (altitude near the zenith). The value is continuous there (0 on both sides, step 0), so it is
// a CORNER: within 2 standard deviations of `raw` the full gradient of the side that is not
// clamped is used and the result has the near_limit warning. The standard deviation is the
// larger one, plus the step 0.
// ---------------------------------------------------------------------------------------------

const REFRACTION_IN: [Input; 3] = [
    input!("altitude", MIN_ALTITUDE, FRAC_PI_2),
    input!("pressure_hpa", 0.0, f64::INFINITY),
    input!("temperature_c", -273.0, f64::INFINITY),
];

/// `a / tan(bend)` with `bend = h + c1 / (h + c2)` degrees: the plain call, as a run with gradient.
fn run_refraction(
    m: &[Measured<f64>; 3],
    corr: Option<&Correlation<3>>,
    strict: bool,
    plain: impl FnOnce(f64, f64, f64) -> Result<f64, Error>,
    (a, c1, c2): (f64, f64, f64),
) -> Result<Propagated<f64, 3>, UncertainError> {
    let (x, u) = split(m);
    check_std(&u, &REFRACTION_IN)?;
    if let Some(c) = corr {
        check_corr(c)?;
    }
    let value = plain(x[0], x[1], x[2])?;
    let h = x[0].to_degrees();
    let bend = (h + c1 / (h + c2)).to_radians();
    let raw = a / libm::tan(bend);
    let sin_b = libm::sin(bend);
    let draw = -a / (sin_b * sin_b) * (1.0 - c1 / ((h + c2) * (h + c2)));
    let k = (core::f64::consts::PI / 180.0) / 60.0;
    let (p, t) = (x[1] / 1_010.0, 283.0 / (273.0 + x[2]));
    let sigma_raw = libm::fabs(draw) * u[0];
    let corner = u[0] > 0.0 && libm::fabs(raw) <= 2.0 * sigma_raw;
    let mut w = near_limit(&x, &u, &REFRACTION_IN);
    let grad = if raw > 0.0 || corner {
        if corner && w.is_none() {
            w = Some(Warning {
                kind: WarningKind::NearLimit,
                input: "altitude",
            });
        }
        [
            k * p * t * draw,
            k * raw * t / 1_010.0,
            -k * raw * p * t / (273.0 + x[2]),
        ]
    } else {
        [0.0; 3]
    };
    output(value, grad, &u, corr, &REFRACTION_IN, w, strict).map_err(UncertainError::Unavailable)
}

fn run_from_apparent(
    m: &[Measured<f64>; 3],
    corr: Option<&Correlation<3>>,
    strict: bool,
) -> Result<Propagated<f64, 3>, UncertainError> {
    run_refraction(m, corr, strict, refraction_from_apparent, (1.0, 7.31, 4.4))
}
pair1!(
    "refraction",
    "refraction_from_apparent",
    refraction_from_apparent_u,
    refraction_from_apparent_propagate,
    run_from_apparent,
    REFRACTION_IN,
    3,
    altitude = "0.5",
    pressure_hpa = "1010.0",
    temperature_c = "10.0"
);

fn run_from_true(
    m: &[Measured<f64>; 3],
    corr: Option<&Correlation<3>>,
    strict: bool,
) -> Result<Propagated<f64, 3>, UncertainError> {
    run_refraction(m, corr, strict, refraction_from_true, (1.02, 10.3, 5.11))
}
pair1!(
    "refraction",
    "refraction_from_true",
    refraction_from_true_u,
    refraction_from_true_propagate,
    run_from_true,
    REFRACTION_IN,
    3,
    altitude = "0.5",
    pressure_hpa = "1010.0",
    temperature_c = "10.0"
);

#[rustfmt::skip]
#[path = "generated/refraction.rs"]
mod forms;
pub use forms::*;
