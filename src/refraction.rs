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
