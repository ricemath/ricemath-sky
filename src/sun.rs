//! The position of the Sun: true and apparent ecliptic longitude, distance, and apparent
//! right ascension and declination.
//!
//! The model is a short series (the equation of the centre through `sin 3M`), about 0.01
//! degree in longitude for the years 1900 to 2100. Angles are radians. A longitude or a
//! right ascension is in `[0, 2 pi)`. The distance is in astronomical units.

use core::f64::consts::PI;

use crate::constants::{DAYS_PER_JULIAN_CENTURY, J2000};
use crate::error::{Error, check_jd};
use crate::frames::{ecliptic_to_equatorial, mean_obliquity};
use crate::math::{deg_to_rad, wrap_tau};

/// The position of the Sun at a TT Julian day (geocentric, equinox of the date).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SunPosition {
    /// The true (geometric) ecliptic longitude, radians in `[0, 2 pi)`.
    pub true_longitude: f64,
    /// The apparent ecliptic longitude (aberration and nutation), radians in `[0, 2 pi)`.
    pub apparent_longitude: f64,
    /// The distance from the Earth, astronomical units.
    pub distance: f64,
    /// The apparent right ascension, radians in `[0, 2 pi)`.
    pub right_ascension: f64,
    /// The apparent declination, radians.
    pub declination: f64,
}

/// The position of the Sun at a TT Julian day `jd_tt` (geocentric, equinox of the date).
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
