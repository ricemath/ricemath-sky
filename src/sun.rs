//! The position of the Sun: true and apparent ecliptic longitude, distance, and apparent
//! right ascension and declination.
//!
//! Citation: source: none (no external source text was read); locator: missing; read: none.
//!
//! The model is a short series (the equation of the centre through `sin 3M`), about 0.01
//! degree in longitude for the years 1900 to 2100. Angles are radians. A longitude or a
//! right ascension is in `[0, 2 pi)`. The distance is in astronomical units.

use core::f64::consts::{PI, TAU};

use crate::constants::{DAYS_PER_JULIAN_CENTURY, J2000};
use crate::error::{Error, check_delta_t, check_finite, check_jd, check_latitude};
use crate::frames::{
    Horizontal, ecliptic_to_equatorial, equatorial_to_horizontal, greenwich_apparent_sidereal_time,
    mean_obliquity, nutation,
};
use crate::math::{deg_to_rad, wrap_tau};
use crate::time::tt_from_ut1;

/// The position of the Sun at a TT Julian day (geocentric, equinox of the date).
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SunPosition {
    /// The true (geometric) ecliptic longitude, radians in `[0, 2 pi)`.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub true_longitude: f64,
    /// The apparent ecliptic longitude (aberration and nutation), radians in `[0, 2 pi)`.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub apparent_longitude: f64,
    /// The distance from the Earth, astronomical units.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub distance: f64,
    /// The apparent right ascension, radians in `[0, 2 pi)`.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub right_ascension: f64,
    /// The apparent declination, radians.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub declination: f64,
}

/// Gives where the Sun is on the sky at a TT time, with its distance in astronomical units. Use
/// it for sunrise, shadows and solar panels.
///
/// The position of the Sun at a TT Julian day `jd_tt` (geocentric, equinox of the date).
///
/// Citation: source: none read (see `spec/sun.yaml`); locator: missing; read: none.
///
/// With `T = (jd_tt - 2451545) / 36525` and the series in degrees:
///
/// ```text
/// L0 = 280.46646 + 36000.76983 T + 0.0003032 T^2
/// M  = 357.52911 + 35999.05029 T - 0.0001537 T^2
/// e  = 0.016708634 - 0.000042037 T - 0.0000001267 T^2
/// C  = (1.914602 - 0.004817 T - 0.000014 T^2) sin M
///    + (0.019993 - 0.000101 T) sin 2M + 0.000289 sin 3M
/// true longitude = fmod(L0, 360) + C
/// distance = 1.000001018 (1 - e^2) / (1 + e cos v),  v = M + C
/// Omega = 125.04 - 1934.136 T
/// apparent longitude = true longitude - 0.00569 - 0.00478 sin Omega
/// obliquity = mean obliquity + 0.00256 degree * cos Omega
/// ```
///
/// Each sine or cosine argument is reduced by whole turns before the conversion to radians.
/// `sin M`, `sin 2M` and `sin 3M` use that reduced `M`. The true anomaly in radians is the
/// reduced `M` plus `C` in radians. Both longitudes are reduced to `[0, 2 pi)`. The right
/// ascension and the declination are the equatorial coordinates of the apparent longitude
/// at latitude 0 and that obliquity.
///
/// # Usage
///
/// Use for the Sun's geocentric coordinates and distance at one instant;
/// use [`crate::sun_rise_set`] for daily horizon events.
/// `jd_tt` must be a finite TT Julian day within 365250 days of J2000.0.
/// Convert UT1 with [`crate::tt_from_ut1`] before calling; do not pass a calendar year.
/// Returned angles are radians and distance is in astronomical units, not kilometres.
/// This short series has about 0.01 degree longitude accuracy for 1900 to 2100.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"jd_tt"`: not finite, or more than 365250 days from J2000.0.
///
/// # Examples
///
/// ```
/// use ricemath_sky::sun_position;
/// let sun = sun_position(2_451_545.0).unwrap();
/// assert!((0.983..=1.017).contains(&sun.distance));
/// ```
///
/// # See also
///
/// [`crate::moon_position`] gives the lunar position; [`crate::sun_rise_set`] gives
/// daily solar events; [`crate::tt_from_ut1`] converts the input time scale.
///
/// Background: [Position of the Sun](https://en.wikipedia.org/wiki/Position_of_the_Sun).
pub fn sun_position(jd_tt: f64) -> Result<SunPosition, Error> {
    check_jd("jd_tt", jd_tt)?;
    let t = (jd_tt - J2000) / DAYS_PER_JULIAN_CENTURY;
    let l0 = 280.466_46 + 36_000.769_83 * t + 0.000_303_2 * t * t;
    let m = 357.529_11 + 35_999.050_29 * t - 0.000_153_7 * t * t;
    let e = 0.016_708_634 - 0.000_042_037 * t - 0.000_000_126_7 * t * t;
    let m_rad = deg_to_rad(m);
    let s1 = libm::sin(m_rad);
    let s2 = libm::sin(2.0 * m_rad);
    let s3 = libm::sin(3.0 * m_rad);
    let c = (1.914_602 - 0.004_817 * t - 0.000_014 * t * t) * s1
        + ((0.019_993 - 0.000_101 * t) * s2 + 0.000_289 * s3);
    let true_deg = libm::fmod(l0, 360.0) + c;
    let anomaly = m_rad + c * (PI / 180.0);
    let distance = 1.000_001_018 * (1.0 - e * e) / (1.0 + e * libm::cos(anomaly));
    let omega = deg_to_rad(125.04 - 1_934.136 * t);
    let apparent_deg = true_deg - 0.005_69 - 0.004_78 * libm::sin(omega);
    let true_longitude = wrap_tau(deg_to_rad(true_deg));
    let apparent_longitude = wrap_tau(deg_to_rad(apparent_deg));
    let obliquity = mean_obliquity(jd_tt)? + deg_to_rad(0.002_56 * libm::cos(omega));
    let equatorial = ecliptic_to_equatorial(apparent_longitude, 0.0, obliquity)?;
    Ok(SunPosition {
        true_longitude,
        apparent_longitude,
        distance,
        right_ascension: equatorial.right_ascension,
        declination: equatorial.declination,
    })
}

/// The equation of time, apparent minus mean solar time, radians in `(-pi, pi]`.
/// Uses `L0 - 0.0057183 degrees - alpha + delta_psi cos(epsilon)` with the
/// mean longitude polynomial of [`sun_position`] and true frame obliquity.
/// # Usage
/// Convert radians to minutes of time by multiplying by `720 / pi`.
/// # Errors
/// [`Error::InvalidInput`] for non-finite `jd_tt` or outside 365250 days of J2000.0.
/// # Examples
/// ```
/// let e = ricemath_sky::sun::equation_of_time(2_451_545.0).unwrap();
/// assert!(e.abs() < 0.0745);
/// ```
/// # See also
/// [`sun_hour_angle`] gives local apparent solar time.
///
/// Citation: source: none read (see `spec/sun_local.yaml`); locator: missing; read: none.
pub fn equation_of_time(jd_tt: f64) -> Result<f64, Error> {
    let sun = sun_position(jd_tt)?;
    let t = (jd_tt - J2000) / DAYS_PER_JULIAN_CENTURY;
    let l0 = deg_to_rad(280.466_46 + 36_000.769_83 * t + 0.000_303_2 * t * t);
    let n = nutation(jd_tt)?;
    let eps = mean_obliquity(jd_tt)? + n.obliquity;
    let e =
        wrap_tau(l0 - deg_to_rad(0.005_718_3) - sun.right_ascension + n.longitude * libm::cos(eps));
    Ok(if e > PI { e - TAU } else { e })
}

/// The Sun's local apparent hour angle, westward in `[0, 2 pi)` radians.
/// # Usage
/// Supply UT1, `delta_t = TT - UT1` in seconds, and east-positive longitude
/// in radians. Zero is upper transit; this is geocentric, without refraction.
/// # Errors
/// [`Error::InvalidInput`], in argument order: `jd_ut1` outside the model range,
/// `delta_t` non-finite or above 1e6 seconds in magnitude, `longitude` non-finite.
/// A converted TT outside the model range reports `jd_tt`.
/// # Examples
/// ```
/// let h = ricemath_sky::sun::sun_hour_angle(2_451_545.0, 64.0, 0.0).unwrap();
/// assert!((0.0..core::f64::consts::TAU).contains(&h));
/// ```
/// # See also
/// [`sun_horizontal`] rotates into the observer's horizon frame.
///
/// Citation: source: none read (see `spec/sun_local.yaml`); locator: missing; read: none.
pub fn sun_hour_angle(jd_ut1: f64, delta_t: f64, longitude: f64) -> Result<f64, Error> {
    check_jd("jd_ut1", jd_ut1)?;
    check_delta_t("delta_t", delta_t)?;
    check_finite("longitude", longitude)?;
    let tt = tt_from_ut1(jd_ut1, delta_t)?;
    let sun = sun_position(tt)?;
    Ok(wrap_tau(
        greenwich_apparent_sidereal_time(jd_ut1, tt)? + wrap_tau(longitude) - sun.right_ascension,
    ))
}

/// The Sun's geocentric azimuth (north through east) and altitude, radians.
/// # Usage
/// Supply UT1, `TT - UT1` in seconds, north-positive latitude and east-positive
/// longitude in radians. No parallax or atmospheric refraction is applied.
/// # Errors
/// [`Error::InvalidInput`], in argument order: invalid model `jd_ut1`, invalid
/// `delta_t` (non-finite or magnitude above 1e6 seconds), `latitude` non-finite or
/// outside `[-pi/2, pi/2]`, `longitude` non-finite; then converted TT (`jd_tt`).
/// # Examples
/// ```
/// let q = ricemath_sky::sun::sun_horizontal(2_451_545.0, 64.0, 0.5, 0.0).unwrap();
/// assert!(q.altitude.abs() <= core::f64::consts::FRAC_PI_2);
/// ```
/// # See also
/// [`sun_hour_angle`] supplies the local hour angle.
///
/// Citation: source: none read (see `spec/sun_local.yaml`); locator: missing; read: none.
pub fn sun_horizontal(
    jd_ut1: f64,
    delta_t: f64,
    latitude: f64,
    longitude: f64,
) -> Result<Horizontal, Error> {
    check_jd("jd_ut1", jd_ut1)?;
    check_delta_t("delta_t", delta_t)?;
    check_latitude("latitude", latitude)?;
    check_finite("longitude", longitude)?;
    let ha = sun_hour_angle(jd_ut1, delta_t, longitude)?;
    let sun = sun_position(tt_from_ut1(jd_ut1, delta_t)?)?;
    equatorial_to_horizontal(ha, sun.declination, latitude)
}
