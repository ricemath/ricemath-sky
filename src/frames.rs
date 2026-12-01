//! Frames: the obliquity of the ecliptic, the nutation, the change from ecliptic to
//! equatorial and from equatorial to horizontal coordinates, the sidereal time, and the angle
//! between two directions.
//!
//! All angles are in radians. A right ascension or an azimuth is given in `[0, 2 pi)`. The
//! azimuth is measured from the north towards the east. Latitudes, declinations and altitudes
//! are in `[-pi/2, pi/2]`. A latitude is the geodetic latitude, positive to the north; a
//! longitude is positive to the east.
//!
//! Every latitude-type output is computed as `atan2(z, hypot(x, y))` of a unit vector, not as
//! `asin(z)`: near a pole `asin` loses half of the digits (design point C7 of `PLAN.md`).

use core::f64::consts::PI;

use crate::constants::{DAYS_PER_JULIAN_CENTURY, J2000};
use crate::error::{Error, check_finite, check_jd, check_latitude};
use crate::math::{deg_to_rad, wrap_tau};

/// An equatorial direction: right ascension in `[0, 2 pi)` and declination, radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Equatorial {
    /// The right ascension, radians in `[0, 2 pi)`.
    pub right_ascension: f64,
    /// The declination, radians in `[-pi/2, pi/2]`.
    pub declination: f64,
}

/// A horizontal direction: azimuth from the north towards the east in `[0, 2 pi)`, and the
/// altitude above the horizon, radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Horizontal {
    /// The azimuth, radians in `[0, 2 pi)`, from the north towards the east.
    pub azimuth: f64,
    /// The altitude, radians in `[-pi/2, pi/2]`.
    pub altitude: f64,
}

/// The nutation in longitude and in obliquity, radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nutation {
    /// The nutation in longitude (delta psi), radians.
    pub longitude: f64,
    /// The nutation in obliquity (delta epsilon), radians.
    pub obliquity: f64,
}

/// One arcsecond in radians.
const ARCSEC: f64 = PI / 648_000.0;

/// The Julian centuries from J2000.0.
fn centuries(jd: f64) -> f64 {
    (jd - J2000) / DAYS_PER_JULIAN_CENTURY
}

/// The mean obliquity of the ecliptic at a TT Julian day, radians: the IAU 1980 polynomial
/// `84381.448 - 46.8150 T - 0.00059 T^2 + 0.001813 T^3` arcseconds, `T` in Julian centuries of
/// TT from J2000.0.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"jd_tt"`: not finite or more than 365250 days from J2000.0.
///
/// # Example
///
/// ```
/// use ricemath_sky::frames::mean_obliquity;
/// let e = mean_obliquity(2_451_545.0).unwrap();
/// assert!((e - 84_381.448 / 3600.0 * core::f64::consts::PI / 180.0).abs() < 1e-15);
/// ```
pub fn mean_obliquity(jd_tt: f64) -> Result<f64, Error> {
    check_jd("jd_tt", jd_tt)?;
    let t = centuries(jd_tt);
    let arcsec = ((0.001_813 * t - 0.000_59) * t - 46.815_0) * t + 84_381.448;
    Ok(arcsec * ARCSEC)
}

/// The nutation at a TT Julian day, radians: the four-term series (accurate to about 0.5
/// arcsecond in longitude and 0.1 arcsecond in obliquity)
///
/// ```text
/// Omega = 125.04452 - 1934.136261 T + 0.0020708 T^2 + T^3 / 450000   (degrees)
/// L = 280.4665 + 36000.7698 T,  L' = 218.3165 + 481267.8813 T        (degrees)
/// dpsi = -17.20 sin(Omega) - 1.32 sin(2 L) - 0.23 sin(2 L') + 0.21 sin(2 Omega)  (arcsec)
/// deps =   9.20 cos(Omega) + 0.57 cos(2 L) + 0.10 cos(2 L') - 0.09 cos(2 Omega)  (arcsec)
/// ```
///
/// # Errors
///
/// [`Error::InvalidInput`] `"jd_tt"`: not finite or more than 365250 days from J2000.0.
///
/// # Example
///
/// ```
/// use ricemath_sky::frames::nutation;
/// let n = nutation(2_451_545.0).unwrap();
/// assert!(n.longitude.abs() < 20.0 / 206_264.8 && n.obliquity.abs() < 10.0 / 206_264.8);
/// ```
pub fn nutation(jd_tt: f64) -> Result<Nutation, Error> {
    check_jd("jd_tt", jd_tt)?;
    let t = centuries(jd_tt);
    let omega = deg_to_rad(((t / 450_000.0 + 0.002_070_8) * t - 1_934.136_261) * t + 125.044_52);
    let sun = deg_to_rad(36_000.769_8 * t + 280.466_5);
    let moon = deg_to_rad(481_267.881_3 * t + 218.316_5);
    let s = libm::sin;
    let c = libm::cos;
    let dpsi =
        -17.20 * s(omega) - 1.32 * s(2.0 * sun) - 0.23 * s(2.0 * moon) + 0.21 * s(2.0 * omega);
    let deps = 9.20 * c(omega) + 0.57 * c(2.0 * sun) + 0.10 * c(2.0 * moon) - 0.09 * c(2.0 * omega);
    Ok(Nutation {
        longitude: dpsi * ARCSEC,
        obliquity: deps * ARCSEC,
    })
}

/// The equatorial direction of an ecliptic direction (longitude, latitude) for an obliquity,
/// radians:
///
/// ```text
/// x = cos(b) cos(l),  y = cos(b) sin(l) cos(e) - sin(b) sin(e),  z = sin(b) cos(e) + cos(b) sin(e) sin(l)
/// right ascension = atan2(y, x) in [0, 2 pi),  declination = atan2(z, hypot(x, y))
/// ```
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `"longitude"` not finite; `"latitude"` not finite
/// or `|latitude| > pi/2`; `"obliquity"` not finite or `|obliquity| > pi/2`.
///
/// # Example
///
/// ```
/// use ricemath_sky::frames::ecliptic_to_equatorial;
/// let q = ecliptic_to_equatorial(0.0, 0.0, 0.409).unwrap();
/// assert_eq!((q.right_ascension, q.declination), (0.0, 0.0));
/// ```
pub fn ecliptic_to_equatorial(
    longitude: f64,
    latitude: f64,
    obliquity: f64,
) -> Result<Equatorial, Error> {
    check_finite("longitude", longitude)?;
    check_latitude("latitude", latitude)?;
    check_latitude("obliquity", obliquity)?;
    let (sl, cl) = (libm::sin(longitude), libm::cos(longitude));
    let (sb, cb) = (libm::sin(latitude), libm::cos(latitude));
    let (se, ce) = (libm::sin(obliquity), libm::cos(obliquity));
    let x = cb * cl;
    let y = cb * sl * ce - sb * se;
    let z = sb * ce + cb * se * sl;
    Ok(Equatorial {
        right_ascension: wrap_tau(libm::atan2(y, x)),
        declination: libm::atan2(z, libm::hypot(x, y)),
    })
}

/// The horizontal direction of an equatorial direction, from the local hour angle `H`
/// (positive to the west), the declination `d` and the observer's latitude `p`, radians:
///
/// ```text
/// x = sin(d) cos(p) - cos(d) sin(p) cos(H),  y = -cos(d) sin(H),  z = sin(p) sin(d) + cos(p) cos(d) cos(H)
/// azimuth = atan2(y, x) in [0, 2 pi) (from the north towards the east),  altitude = atan2(z, hypot(x, y))
/// ```
///
/// At the zenith the azimuth has no meaning; the function gives `atan2` of the rounded parts.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `"hour_angle"` not finite; `"declination"` and
/// `"latitude"` not finite or above `pi/2` in magnitude.
///
/// # Example
///
/// ```
/// use ricemath_sky::frames::equatorial_to_horizontal;
/// // A star on the celestial equator at the meridian, seen from the equator: the zenith.
/// let h = equatorial_to_horizontal(0.0, 0.0, 0.0).unwrap();
/// assert_eq!(h.altitude, core::f64::consts::FRAC_PI_2);
/// ```
pub fn equatorial_to_horizontal(
    hour_angle: f64,
    declination: f64,
    latitude: f64,
) -> Result<Horizontal, Error> {
    check_finite("hour_angle", hour_angle)?;
    check_latitude("declination", declination)?;
    check_latitude("latitude", latitude)?;
    let (sh, ch) = (libm::sin(hour_angle), libm::cos(hour_angle));
    let (sd, cd) = (libm::sin(declination), libm::cos(declination));
    let (sp, cp) = (libm::sin(latitude), libm::cos(latitude));
    let x = sd * cp - cd * sp * ch;
    let y = -cd * sh;
    let z = sp * sd + cp * cd * ch;
    Ok(Horizontal {
        azimuth: wrap_tau(libm::atan2(y, x)),
        altitude: libm::atan2(z, libm::hypot(x, y)),
    })
}

/// The Greenwich mean sidereal time at a UT1 Julian day, radians in `[0, 2 pi)`: the IAU
/// 1982 rule
///
/// ```text
/// theta = 280.46061837 + 360.98564736629 d + 0.000387933 T^2 - T^3 / 38710000   (degrees)
/// ```
///
/// with `d = jd_ut1 - 2451545` and `T = d / 36525`. Method: `360 d` is split into
/// `360 floor(d)` (a whole number of turns, dropped) and `360 (d - floor(d))`, so the sum
/// stays below about `3.6e5` degrees at the ends of the range.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"jd_ut1"`: not finite or more than 365250 days from J2000.0.
///
/// # Example
///
/// ```
/// use ricemath_sky::frames::greenwich_mean_sidereal_time;
/// let g = greenwich_mean_sidereal_time(2_451_545.0).unwrap();
/// assert!((g - 280.460_618_37_f64.to_radians()).abs() < 1e-14);
/// ```
pub fn greenwich_mean_sidereal_time(jd_ut1: f64) -> Result<f64, Error> {
    check_jd("jd_ut1", jd_ut1)?;
    let d = jd_ut1 - J2000;
    let t = d / DAYS_PER_JULIAN_CENTURY;
    let fraction = d - libm::floor(d);
    let theta = (280.460_618_37 + 360.0 * fraction)
        + 0.985_647_366_29 * d
        + t * t * (0.000_387_933 - t / 38_710_000.0);
    Ok(wrap_tau(deg_to_rad(theta)))
}

/// The Greenwich apparent sidereal time, radians in `[0, 2 pi)`: the mean sidereal time of
/// `jd_ut1` plus the equation of the equinoxes `dpsi cos(eps0 + deps)` of [`nutation`] and
/// [`mean_obliquity`] at `jd_tt`.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `"jd_ut1"`, then `"jd_tt"`: not finite or more than
/// 365250 days from J2000.0.
///
/// # Example
///
/// ```
/// use ricemath_sky::frames::{greenwich_apparent_sidereal_time, greenwich_mean_sidereal_time};
/// let a = greenwich_apparent_sidereal_time(2_460_000.5, 2_460_000.5008).unwrap();
/// let m = greenwich_mean_sidereal_time(2_460_000.5).unwrap();
/// assert!((a - m).abs() < 1.2 / 206_264.8 * 15.0);
/// ```
pub fn greenwich_apparent_sidereal_time(jd_ut1: f64, jd_tt: f64) -> Result<f64, Error> {
    let mean = greenwich_mean_sidereal_time(jd_ut1)?;
    let n = nutation(jd_tt)?;
    let eps = mean_obliquity(jd_tt)? + n.obliquity;
    Ok(wrap_tau(mean + n.longitude * libm::cos(eps)))
}

/// The angle between two directions given by their longitudes (right ascensions) and
/// latitudes (declinations), radians in `[0, pi]`: the `atan2` form
///
/// ```text
/// atan2(hypot(cos(d2) sin(a2 - a1), cos(d1) sin(d2) - sin(d1) cos(d2) cos(a2 - a1)),
///       sin(d1) sin(d2) + cos(d1) cos(d2) cos(a2 - a1))
/// ```
///
/// It keeps its accuracy for small angles and for angles near `pi` (an `acos` form does not).
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `"ra1"`, `"dec1"`, `"ra2"`, `"dec2"`; a right
/// ascension must be finite, a declination finite and at most `pi/2` in magnitude.
///
/// # Example
///
/// ```
/// use ricemath_sky::frames::angular_separation;
/// let s = angular_separation(0.0, 0.0, 1e-10, 0.0).unwrap();
/// assert!((s - 1e-10).abs() < 1e-25);
/// ```
pub fn angular_separation(ra1: f64, dec1: f64, ra2: f64, dec2: f64) -> Result<f64, Error> {
    check_finite("ra1", ra1)?;
    check_latitude("dec1", dec1)?;
    check_finite("ra2", ra2)?;
    check_latitude("dec2", dec2)?;
    let da = ra2 - ra1;
    let (s1, c1) = (libm::sin(dec1), libm::cos(dec1));
    let (s2, c2) = (libm::sin(dec2), libm::cos(dec2));
    let (sa, ca) = (libm::sin(da), libm::cos(da));
    let num = libm::hypot(c2 * sa, c1 * s2 - s1 * c2 * ca);
    Ok(libm::atan2(num, s1 * s2 + c1 * c2 * ca))
}
