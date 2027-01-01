//! Frames: the obliquity of the ecliptic, the nutation, the change from ecliptic to
//! equatorial and from equatorial to horizontal coordinates, the sidereal time, and the angle
//! between two directions.
//!
//! Citation: source: none (no external source text was read); locator: missing; read: none.
//!
//! All angles are in radians. A right ascension or an azimuth is given in `[0, 2 pi)`. The
//! azimuth is measured from the north towards the east. Latitudes, declinations and altitudes
//! are in `[-pi/2, pi/2]`. A latitude is the geodetic latitude, positive to the north; a
//! longitude is positive to the east.
//!
//! Every latitude-type output is computed as `atan2(z, hypot(x, y))` of a unit vector, not as
//! `asin(z)`: near a pole `asin` loses half of the digits (design point C7 of `PLAN.md`).

use core::f64::consts::PI;

use crate::constants::{DAYS_PER_JULIAN_CENTURY, J2000, JD_SPAN};
use crate::error::{Error, check_finite, check_jd, check_latitude, invalid};
use crate::math::{deg_to_rad, wrap_tau};
use crate::uncertain::{
    Correlation, Dual, Field, Input, Measured, Propagated, PropagatedField, Uncertain,
    UncertainError, field, input, join, run1, run2,
};

/// An equatorial direction: right ascension in `[0, 2 pi)` and declination, radians.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Equatorial {
    /// The right ascension, radians in `[0, 2 pi)`.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub right_ascension: f64,
    /// The declination, radians in `[-pi/2, pi/2]`.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub declination: f64,
}

/// A horizontal direction: azimuth from the north towards the east in `[0, 2 pi)`, and the
/// altitude above the horizon, radians.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Horizontal {
    /// The azimuth, radians in `[0, 2 pi)`, from the north towards the east.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub azimuth: f64,
    /// The altitude, radians in `[-pi/2, pi/2]`.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub altitude: f64,
}

/// An ecliptic direction: longitude in [0, 2 pi) and latitude, radians.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ecliptic {
    /// The ecliptic longitude, radians in [0, 2 pi).
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub longitude: f64,
    /// The ecliptic latitude, radians in [-pi/2, pi/2].
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub latitude: f64,
}

/// An equatorial direction in the local hour-angle frame, radians.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HourAngleDeclination {
    /// The local hour angle, positive westward, radians.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub hour_angle: f64,
    /// The declination, radians in [-pi/2, pi/2].
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub declination: f64,
}

/// The nutation in longitude and in obliquity, radians.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nutation {
    /// The nutation in longitude (delta psi), radians.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub longitude: f64,
    /// The nutation in obliquity (delta epsilon), radians.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub obliquity: f64,
}

/// One arcsecond in radians.
const ARCSEC: f64 = PI / 648_000.0;

/// The Julian centuries from J2000.0.
fn centuries(jd: f64) -> f64 {
    (jd - J2000) / DAYS_PER_JULIAN_CENTURY
}

/// Gives the tilt of the Earth's axis against the ecliptic at a TT time, in radians (about
/// 0.409). Use it to change between ecliptic and equatorial coordinates.
///
/// The mean obliquity of the ecliptic at a TT Julian day, radians: the IAU 1980 polynomial
/// `84381.448 - 46.8150 T - 0.00059 T^2 + 0.001813 T^3` arcseconds, `T` in Julian centuries of
/// TT from J2000.0.
///
/// Citation: source: none read (see `spec/frames.yaml`); locator: missing; read: none.
///
/// # Usage
///
/// Use this for the mean tilt of the ecliptic; add the obliquity component of
/// [`nutation`] when an apparent equatorial direction is needed.
/// `jd_tt` is a finite TT Julian day within 365250 days of J2000.0.
/// The result is radians. Do not supply UT1 or a date rounded through `f32`;
/// keep Julian days in `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"jd_tt"`: not finite or more than 365250 days from J2000.0.
///
/// # Examples
///
/// ```
/// use ricemath_sky::mean_obliquity;
/// let e = mean_obliquity(2_451_545.0).unwrap();
/// assert!((e - 84_381.448 / 3600.0 * core::f64::consts::PI / 180.0).abs() < 1e-15);
/// ```
///
/// # See also
///
/// [`nutation`] supplies the periodic corrections; [`ecliptic_to_equatorial`]
/// uses the obliquity to rotate a direction.
///
/// Background: [Axial tilt](https://en.wikipedia.org/wiki/Axial_tilt).
///
/// # References
///
/// Method: `docs/methods/frames.md#mean_obliquity`. Status: gap: the only named source (Lieske et al. 1977) was not read; fitted coefficients.
///
/// - Lieske, J. H. et al. (1977), title not given in the spec; not checked (IAU 1976 precession and IAU 1980 obliquity); not read: no one has read this work yet; locator: missing; read: none.
pub fn mean_obliquity(jd_tt: f64) -> Result<f64, Error> {
    check_jd("jd_tt", jd_tt)?;
    let t = centuries(jd_tt);
    let arcsec = ((0.001_813 * t - 0.000_59) * t - 46.815_0) * t + 84_381.448;
    Ok(arcsec * ARCSEC)
}

/// Gives the small wobble of the Earth's axis at a TT time, as a shift in longitude and in
/// obliquity. Use it when you need apparent positions.
///
/// The nutation at a TT Julian day, radians: the four-term series (accurate to about 0.5
/// arcsecond in longitude and 0.1 arcsecond in obliquity)
///
/// Citation: source: none read (see `spec/frames.yaml`); locator: missing; read: none.
///
/// ```text
/// Omega = 125.04452 - 1934.136261 T + 0.0020708 T^2 + T^3 / 450000   (degrees)
/// L = 280.4665 + 36000.7698 T,  L' = 218.3165 + 481267.8813 T        (degrees)
/// dpsi = -17.20 sin(Omega) - 1.32 sin(2 L) - 0.23 sin(2 L') + 0.21 sin(2 Omega)  (arcsec)
/// deps =   9.20 cos(Omega) + 0.57 cos(2 L) + 0.10 cos(2 L') - 0.09 cos(2 Omega)  (arcsec)
/// ```
///
/// # Usage
///
/// Use this for the periodic longitude and obliquity corrections; use
/// [`mean_obliquity`] for the mean tilt alone.
/// `jd_tt` is a finite TT Julian day within 365250 days of J2000.0.
/// Both corrections are radians, not arcseconds. Keep Julian days in `f64`;
/// rounding them through `f32` loses time resolution.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"jd_tt"`: not finite or more than 365250 days from J2000.0.
///
/// # Examples
///
/// ```
/// use ricemath_sky::nutation;
/// let n = nutation(2_451_545.0).unwrap();
/// assert!(n.longitude.abs() < 20.0 / 206_264.8 && n.obliquity.abs() < 10.0 / 206_264.8);
/// ```
///
/// # See also
///
/// [`mean_obliquity`] gives the mean tilt;
/// [`greenwich_apparent_sidereal_time`] includes the equation of the equinoxes.
///
/// Background: [Nutation](https://en.wikipedia.org/wiki/Astronomical_nutation).
///
/// # References
///
/// Method: `docs/methods/frames.md#nutation`. Status: gap: the only named source (Meeus) was not read; fitted coefficients.
///
/// - Meeus, J. (edition not given in the spec), Astronomical Algorithms; not read: no one has read this work yet; locator: missing; read: none.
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

/// Changes a direction from ecliptic coordinates to right ascension and declination. Use it when
/// a position comes as a longitude along the Sun's path.
///
/// The equatorial direction of an ecliptic direction (longitude, latitude) for an obliquity,
/// radians:
///
/// Citation: source: none read (see `spec/frames.yaml`); locator: missing; read: none.
///
/// ```text
/// x = cos(b) cos(l),  y = cos(b) sin(l) cos(e) - sin(b) sin(e),  z = sin(b) cos(e) + cos(b) sin(e) sin(l)
/// right ascension = atan2(y, x) in [0, 2 pi),  declination = atan2(z, hypot(x, y))
/// ```
///
/// # Usage
///
/// Use this to rotate an ecliptic direction into right ascension and declination;
/// use [`equatorial_to_horizontal`] for the subsequent observer-based rotation.
/// All inputs are radians: `longitude` must be finite; `latitude` and `obliquity`
/// must be finite and in `[-pi/2, pi/2]`.
/// Do not pass degrees or confuse ecliptic latitude with declination.
/// Choose mean or nutation-corrected obliquity to match the input direction.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `"longitude"` not finite; `"latitude"` not finite
/// or `|latitude| > pi/2`; `"obliquity"` not finite or `|obliquity| > pi/2`.
///
/// # Examples
///
/// ```
/// use ricemath_sky::ecliptic_to_equatorial;
/// let q = ecliptic_to_equatorial(0.0, 0.0, 0.409).unwrap();
/// assert_eq!((q.right_ascension, q.declination), (0.0, 0.0));
/// ```
///
/// # See also
///
/// [`mean_obliquity`] supplies the mean tilt; [`nutation`] supplies its correction;
/// [`equatorial_to_horizontal`] converts equatorial directions to the local sky.
///
/// Background: [Ecliptic coordinate system](https://en.wikipedia.org/wiki/Ecliptic_coordinate_system).
///
/// # References
///
/// Method: `docs/methods/frames.md#ecliptic_to_equatorial`. Status: complete.
///
/// - This repository (derived).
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

/// Convert right ascension and declination to ecliptic longitude and latitude by inverse
/// rotation of the equatorial unit vector about the x axis by negative obliquity.
///
/// Citation: source: none read (see `spec/frame_inverses.yaml`); locator: missing; read: none.
///
/// All angles are radians. Right ascension must be finite. Declination and obliquity must be
/// finite and in [-pi/2, pi/2].
///
/// # Usage
///
/// Use the same mean or apparent obliquity convention as the paired ecliptic rotation.
///
/// # Errors
///
/// [`Error::InvalidInput`], in argument order: `right_ascension` not finite; `declination` or
/// `obliquity` not finite or outside [-pi/2, pi/2].
///
/// # Examples
///
/// ```
/// use ricemath_sky::frames::equatorial_to_ecliptic;
/// let e = equatorial_to_ecliptic(0.0, 0.0, 0.409).unwrap();
/// assert_eq!(e.longitude, 0.0);
/// assert!(e.latitude.abs() < 1e-15);
/// ```
///
/// # See also
///
/// [`ecliptic_to_equatorial`] applies the forward rotation.
///
/// # References
///
/// Method: `docs/methods/frames.md#equatorial_to_ecliptic`. Status: complete.
///
/// - This repository (derived).
pub fn equatorial_to_ecliptic(
    right_ascension: f64,
    declination: f64,
    obliquity: f64,
) -> Result<Ecliptic, Error> {
    check_finite("right_ascension", right_ascension)?;
    check_latitude("declination", declination)?;
    check_latitude("obliquity", obliquity)?;
    let (sa, ca) = (libm::sin(right_ascension), libm::cos(right_ascension));
    let (sd, cd) = (libm::sin(declination), libm::cos(declination));
    let (se, ce) = (libm::sin(obliquity), libm::cos(obliquity));
    let x = cd * ca;
    let y = cd * sa * ce + sd * se;
    let z = sd * ce - cd * sa * se;
    Ok(Ecliptic {
        longitude: wrap_tau(libm::atan2(y, x)),
        latitude: libm::atan2(z, libm::hypot(x, y)),
    })
}

/// Gives the azimuth and the altitude of a body for your latitude. Use it to point a telescope or
/// to see if a body is above the horizon.
///
/// The horizontal direction of an equatorial direction, from the local hour angle `H`
/// (positive to the west), the declination `d` and the observer's latitude `p`, radians:
///
/// Citation: source: none read (see `spec/frames.yaml`); locator: missing; read: none.
///
/// ```text
/// x = sin(d) cos(p) - cos(d) sin(p) cos(H),  y = -cos(d) sin(H),  z = sin(p) sin(d) + cos(p) cos(d) cos(H)
/// azimuth = atan2(y, x) in [0, 2 pi) (from the north towards the east),  altitude = atan2(z, hypot(x, y))
/// ```
///
/// At the zenith the azimuth has no meaning; the function gives `atan2` of the rounded parts.
///
/// # Usage
///
/// Use this for azimuth and altitude from an equatorial direction; use
/// [`crate::topocentric_equatorial`] first when observer parallax matters.
/// All inputs are radians: `hour_angle` must be finite and is positive westward;
/// `declination` and geodetic `latitude` must be finite and in `[-pi/2, pi/2]`.
/// Hour angle is local sidereal time minus right ascension, not right ascension
/// itself. Azimuth is measured north through east and is undefined at the zenith.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `"hour_angle"` not finite; `"declination"` and
/// `"latitude"` not finite or above `pi/2` in magnitude.
///
/// # Examples
///
/// ```
/// use ricemath_sky::equatorial_to_horizontal;
/// // A star on the celestial equator at the meridian, seen from the equator: the zenith.
/// let h = equatorial_to_horizontal(0.0, 0.0, 0.0).unwrap();
/// assert_eq!(h.altitude, core::f64::consts::FRAC_PI_2);
/// ```
///
/// # See also
///
/// [`greenwich_apparent_sidereal_time`] helps form the local hour angle;
/// [`crate::topocentric_equatorial`] applies parallax before the horizontal rotation.
///
/// Background: [Horizontal coordinate system](https://en.wikipedia.org/wiki/Horizontal_coordinate_system).
///
/// # References
///
/// Method: `docs/methods/frames.md#equatorial_to_horizontal`. Status: complete.
///
/// - This repository (derived).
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

/// Convert azimuth and altitude to local hour angle and declination by inverse rotation of the
/// local unit vector. Azimuth is measured north through east; hour angle is positive westward.
///
/// Citation: source: none read (see `spec/frame_inverses.yaml`); locator: missing; read: none.
///
/// All angles are radians. Azimuth must be finite. Altitude and latitude must be finite and in
/// [-pi/2, pi/2].
///
/// # Usage
///
/// Use azimuth from the north-through-east convention of
/// [`equatorial_to_horizontal`].
///
/// # Errors
///
/// [`Error::InvalidInput`], in argument order: `azimuth` not finite; `altitude` or `latitude` not
/// finite or outside [-pi/2, pi/2].
///
/// # Examples
///
/// ```
/// use ricemath_sky::frames::horizontal_to_equatorial;
/// let q = horizontal_to_equatorial(0.0, core::f64::consts::FRAC_PI_2, 0.4).unwrap();
/// assert!(q.hour_angle.abs() < 1e-15);
/// assert!((q.declination - 0.4).abs() < 1e-15);
/// ```
///
/// # See also
///
/// [`equatorial_to_horizontal`] applies the forward local rotation.
///
/// # References
///
/// Method: `docs/methods/frames.md#horizontal_to_equatorial`. Status: complete.
///
/// - This repository (derived).
pub fn horizontal_to_equatorial(
    azimuth: f64,
    altitude: f64,
    latitude: f64,
) -> Result<HourAngleDeclination, Error> {
    check_finite("azimuth", azimuth)?;
    check_latitude("altitude", altitude)?;
    check_latitude("latitude", latitude)?;
    let (sa, ca) = (libm::sin(azimuth), libm::cos(azimuth));
    let (sh, sp_alt) = (libm::sin(altitude), libm::cos(altitude));
    let (sp, cp) = (libm::sin(latitude), libm::cos(latitude));
    let x = sp_alt * ca;
    let y = sp_alt * sa;
    let sd = cp * x + sp * sh;
    let ch_dec = -sp * x + cp * sh;
    Ok(HourAngleDeclination {
        hour_angle: wrap_tau(libm::atan2(-y, ch_dec)),
        declination: libm::atan2(sd, libm::hypot(y, ch_dec)),
    })
}

/// The parallactic angle, radians, from hour angle, declination and geodetic latitude.
///
/// Citation: source: none read (see `spec/frame_inverses.yaml`); locator: missing; read: none.
///
/// Uses atan2(sin H cos phi, sin phi cos delta - cos phi sin delta cos H), which remains defined
/// at the pole without a tangent.
///
/// # Usage
///
/// Use local hour angle, positive westward, and geodetic latitude.
///
/// # Errors
///
/// [`Error::InvalidInput`], in argument order: `hour_angle` not finite; `declination` or
/// `latitude` not finite or outside [-pi/2, pi/2].
///
/// # Examples
///
/// ```
/// use ricemath_sky::frames::parallactic_angle;
/// assert_eq!(parallactic_angle(0.0, 0.2, 0.8).unwrap(), 0.0);
/// ```
///
/// # See also
///
/// [`equatorial_to_horizontal`] converts the same direction to local coordinates.
///
/// # References
///
/// Method: `docs/methods/frames.md#parallactic_angle`. Status: gap: the only named source (Meeus) was not read; no derivation yet.
///
/// - Meeus, J. (edition not given in the spec), Astronomical Algorithms; not read: no one has read this work yet; locator: missing; read: none.
pub fn parallactic_angle(hour_angle: f64, declination: f64, latitude: f64) -> Result<f64, Error> {
    check_finite("hour_angle", hour_angle)?;
    check_latitude("declination", declination)?;
    check_latitude("latitude", latitude)?;
    let (sh, ch) = (libm::sin(hour_angle), libm::cos(hour_angle));
    let (sd, cd) = (libm::sin(declination), libm::cos(declination));
    let (sp, cp) = (libm::sin(latitude), libm::cos(latitude));
    Ok(libm::atan2(sh * cp, sp * cd - cp * sd * ch))
}

/// Gives the mean star time at Greenwich as an angle. Use it to find the hour angle of a body.
///
/// The Greenwich mean sidereal time at a UT1 Julian day, radians in `[0, 2 pi)`: the IAU
/// 1982 rule
///
/// Citation: source: none read (see `spec/frames.yaml`); locator: missing; read: none.
///
/// ```text
/// theta = 280.46061837 + 360.98564736629 d + 0.000387933 T^2 - T^3 / 38710000   (degrees)
/// ```
///
/// with `d = jd_ut1 - 2451545` and `T = d / 36525`. Method: `360 d` is split into
/// `360 floor(d)` (a whole number of turns, dropped) and `360 (d - floor(d))`, so the sum
/// stays below about `3.6e5` degrees at the ends of the range.
///
/// # Usage
///
/// Use this for Earth's rotation relative to the mean equinox; use
/// [`greenwich_apparent_sidereal_time`] with apparent equatorial coordinates.
/// `jd_ut1` is a finite UT1 Julian day within 365250 days of J2000.0.
/// The result is radians in `[0, 2 pi)`, not hours; add east-positive observer
/// longitude for local sidereal time. Do not substitute TT for UT1.
/// Keep Julian days in `f64` rather than rounding them through `f32`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"jd_ut1"`: not finite or more than 365250 days from J2000.0.
///
/// # Examples
///
/// ```
/// use ricemath_sky::greenwich_mean_sidereal_time;
/// let g = greenwich_mean_sidereal_time(2_451_545.0).unwrap();
/// assert!((g - 280.460_618_37_f64.to_radians()).abs() < 1e-14);
/// ```
///
/// # See also
///
/// [`greenwich_apparent_sidereal_time`] adds the equation of the equinoxes;
/// [`equatorial_to_horizontal`] uses the resulting local hour angle.
///
/// Background: [Sidereal time](https://en.wikipedia.org/wiki/Sidereal_time).
///
/// # References
///
/// Method: `docs/methods/frames.md#greenwich_mean_sidereal_time`. Status: gap: the only named source (Aoki et al. 1982) was not read; fitted coefficients.
///
/// - Aoki, S. et al. (1982), title not given in the spec; not checked (IAU 1982 sidereal time); not read: no one has read this work yet; locator: missing; read: none.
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

/// Gives the star time at Greenwich with the wobble of the axis included. Use it with apparent
/// positions.
///
/// The Greenwich apparent sidereal time, radians in `[0, 2 pi)`: the mean sidereal time of
/// `jd_ut1` plus the equation of the equinoxes `dpsi cos(eps0 + deps)` of [`nutation`] and
/// [`mean_obliquity`] at `jd_tt`.
///
/// Citation: source: none read (see `spec/frames.yaml`); locator: missing; read: none.
///
/// # Usage
///
/// Use this with apparent right ascensions; use
/// [`greenwich_mean_sidereal_time`] for the mean equinox.
/// `jd_ut1` and `jd_tt` are finite Julian days in their named scales, each within
/// 365250 days of J2000.0. They must describe the same instant.
/// The result is radians in `[0, 2 pi)`; add east-positive longitude for local
/// sidereal time. Do not interchange TT and UT1 or round Julian days through `f32`.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `"jd_ut1"`, then `"jd_tt"`: not finite or more than
/// 365250 days from J2000.0.
///
/// # Examples
///
/// ```
/// use ricemath_sky::{greenwich_apparent_sidereal_time, greenwich_mean_sidereal_time};
/// let a = greenwich_apparent_sidereal_time(2_460_000.5, 2_460_000.5008).unwrap();
/// let m = greenwich_mean_sidereal_time(2_460_000.5).unwrap();
/// assert!((a - m).abs() < 1.2 / 206_264.8 * 15.0);
/// ```
///
/// # See also
///
/// [`greenwich_mean_sidereal_time`] omits nutation;
/// [`crate::tt_from_ut1`] converts UT1 to TT with a supplied delta T;
/// [`equatorial_to_horizontal`] uses the local hour angle.
///
/// Background: [Sidereal time](https://en.wikipedia.org/wiki/Sidereal_time).
///
/// # References
///
/// Method: `docs/methods/frames.md#greenwich_apparent_sidereal_time`. Status: gap: the only named source (Meeus) was not read.
///
/// - Meeus, J. (edition not given in the spec), Astronomical Algorithms; not read: no one has read this work yet; locator: missing; read: none.
pub fn greenwich_apparent_sidereal_time(jd_ut1: f64, jd_tt: f64) -> Result<f64, Error> {
    let mean = greenwich_mean_sidereal_time(jd_ut1)?;
    let n = nutation(jd_tt)?;
    let eps = mean_obliquity(jd_tt)? + n.obliquity;
    Ok(wrap_tau(mean + n.longitude * libm::cos(eps)))
}

/// Gives the angle between two directions on the sky. Use it to ask if two bodies are close.
///
/// The angle between two directions given by their longitudes (right ascensions) and
/// latitudes (declinations), radians in `[0, pi]`: the `atan2` form
///
/// Citation: source: none read (see `spec/frames.yaml`); locator: missing; read: none.
///
/// ```text
/// atan2(hypot(cos(d2) sin(a2 - a1), cos(d1) sin(d2) - sin(d1) cos(d2) cos(a2 - a1)),
///       sin(d1) sin(d2) + cos(d1) cos(d2) cos(a2 - a1))
/// ```
///
/// It keeps its accuracy for small angles and for angles near `pi` (an `acos` form does not).
///
/// # Usage
///
/// Use this for the unsigned angle between two directions in the same frame;
/// use [`crate::phase_angle`] for the angle at the Moon rather than at Earth.
/// All inputs are radians: `ra1` and `ra2` must be finite; `dec1` and `dec2`
/// must be finite and in `[-pi/2, pi/2]`. Ecliptic coordinates also work if both
/// pairs use that frame. Do not mix frames or degrees and radians.
/// The stable form handles nearly coincident and nearly opposite directions.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `"ra1"`, `"dec1"`, `"ra2"`, `"dec2"`; a right
/// ascension must be finite, a declination finite and at most `pi/2` in magnitude.
///
/// # Examples
///
/// ```
/// use ricemath_sky::angular_separation;
/// let s = angular_separation(0.0, 0.0, 1e-10, 0.0).unwrap();
/// assert!((s - 1e-10).abs() < 1e-25);
/// ```
///
/// # See also
///
/// [`ecliptic_to_equatorial`] puts an ecliptic direction in an equatorial frame;
/// [`crate::phase_angle`] converts lunar elongation and distances to phase angle.
///
/// Background: [Angular distance](https://en.wikipedia.org/wiki/Angular_distance).
///
/// # References
///
/// Method: `docs/methods/frames.md#angular_separation`. Status: complete.
///
/// - This repository (derived).
pub fn angular_separation(ra1: f64, dec1: f64, ra2: f64, dec2: f64) -> Result<f64, Error> {
    check_finite("ra1", ra1)?;
    check_latitude("dec1", dec1)?;
    check_finite("ra2", ra2)?;
    check_latitude("dec2", dec2)?;
    let da = ra2 - ra1;
    if !da.is_finite() {
        return Err(invalid(
            "ra2",
            "the difference of the right ascensions is too large",
        ));
    }
    let (s1, c1) = (libm::sin(dec1), libm::cos(dec1));
    let (s2, c2) = (libm::sin(dec2), libm::cos(dec2));
    let (sa, ca) = (libm::sin(da), libm::cos(da));
    let num = libm::hypot(c2 * sa, c1 * s2 - s1 * c2 * ca);
    Ok(libm::atan2(num, s1 * s2 + c1 * c2 * ca))
}

/// A galactic direction: longitude in `[0, 2 pi)` and latitude, radians (IAU 1958 system).
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Galactic {
    /// The galactic longitude, radians in `[0, 2 pi)`.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub longitude: f64,
    /// The galactic latitude, radians in `[-pi/2, pi/2]`.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub latitude: f64,
}

/// The right ascension of the north galactic pole at J2000.0, degrees.
const GALACTIC_POLE_RA_DEG: f64 = 192.859_48;
/// The declination of the north galactic pole at J2000.0, degrees.
const GALACTIC_POLE_DEC_DEG: f64 = 27.128_25;
/// The galactic longitude of the north celestial pole, degrees.
const GALACTIC_NCP_LONGITUDE_DEG: f64 = 122.931_92;

/// The equatorial direction at the epoch `jd_tt_to` of the direction `(right_ascension,
/// declination)` at the epoch `jd_tt_from`, radians: the IAU 1976 precession. With `T` the
/// Julian centuries of TT from J2000.0 to the start epoch and `t` the centuries from the start
/// to the end epoch, the angles in arcseconds are
///
/// Citation: source: none read (see `spec/precession.yaml`); locator: missing; read: none.
///
/// ```text
/// zeta  = (2306.2181 + 1.39656 T - 0.000139 T^2) t + (0.30188 - 0.000344 T) t^2 + 0.017998 t^3
/// z     = (2306.2181 + 1.39656 T - 0.000139 T^2) t + (1.09468 + 0.000066 T) t^2 + 0.018203 t^3
/// theta = (2004.3109 - 0.85330 T - 0.000217 T^2) t - (0.42665 + 0.000217 T) t^2 - 0.041833 t^3
/// ```
///
/// and the unit vector is rotated by `R3(-z) R2(theta) R3(-zeta)`. The declination is
/// `atan2(z, hypot(x, y))`.
///
/// # Usage
///
/// Supply equatorial angles in radians and both epochs as TT Julian days to move a
/// direction between mean equatorial frames. Both epochs must lie within the model range.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `"right_ascension"` not finite; `"declination"` not
/// finite or `|declination| > pi/2`; `"jd_tt_from"`, then `"jd_tt_to"`: not finite or more than
/// 365250 days from J2000.0.
///
/// # Examples
///
/// ```
/// use ricemath_sky::frames::precess_equatorial;
/// let q = precess_equatorial(1.0, 0.5, 2_451_545.0, 2_451_545.0).unwrap();
/// assert_eq!((q.right_ascension, q.declination), (1.0, 0.5));
/// ```
///
/// # See also
///
/// [`equatorial_to_galactic`] converts a J2000.0 equatorial direction to galactic coordinates.
///
/// # References
///
/// Method: `docs/methods/frames.md#precess_equatorial`. Status: gap: the only named source (Lieske et al. 1977) was not read; fitted coefficients.
///
/// - Lieske, J. H. et al. (1977), title not given in the spec; not checked (IAU 1976 precession and IAU 1980 obliquity); not read: no one has read this work yet; locator: missing; read: none.
pub fn precess_equatorial(
    right_ascension: f64,
    declination: f64,
    jd_tt_from: f64,
    jd_tt_to: f64,
) -> Result<Equatorial, Error> {
    check_finite("right_ascension", right_ascension)?;
    check_latitude("declination", declination)?;
    check_jd("jd_tt_from", jd_tt_from)?;
    check_jd("jd_tt_to", jd_tt_to)?;
    let t0 = centuries(jd_tt_from);
    let t = centuries(jd_tt_to) - t0;
    let base = (-0.000_139 * t0 + 1.396_56) * t0 + 2_306.218_1;
    let zeta = (((0.017_998 * t + (0.301_88 - 0.000_344 * t0)) * t) + base) * t * ARCSEC;
    let z = (((0.018_203 * t + (1.094_68 + 0.000_066 * t0)) * t) + base) * t * ARCSEC;
    let theta_base = (-0.000_217 * t0 - 0.853_30) * t0 + 2_004.310_9;
    let theta = (((-0.041_833 * t - (0.426_65 + 0.000_217 * t0)) * t) + theta_base) * t * ARCSEC;
    let (sd, cd) = (libm::sin(declination), libm::cos(declination));
    let a = right_ascension + zeta;
    let (x1, y1, z1) = (cd * libm::cos(a), cd * libm::sin(a), sd);
    let (st, ct) = (libm::sin(theta), libm::cos(theta));
    let (x2, z2) = (ct * x1 - st * z1, st * x1 + ct * z1);
    let (sz, cz) = (libm::sin(z), libm::cos(z));
    let x3 = cz * x2 - sz * y1;
    let y3 = sz * x2 + cz * y1;
    Ok(Equatorial {
        right_ascension: wrap_tau(libm::atan2(y3, x3)),
        declination: libm::atan2(z2, libm::hypot(x3, y3)),
    })
}

/// The galactic direction of a J2000.0 equatorial direction, radians. The north galactic pole
/// is at right ascension 192.85948 degrees, declination 27.12825 degrees, and the north
/// celestial pole is at galactic longitude 122.93192 degrees (IAU 1958 system). With `ap`, `dp`
/// the pole and `d_a = a - ap`:
///
/// Citation: source: none read (see `spec/precession.yaml`); locator: missing; read: none.
///
/// ```text
/// sin(b) = sin(d) sin(dp) + cos(d) cos(dp) cos(d_a)
/// l = 122.93192 deg - atan2(cos(d) sin(d_a), sin(d) cos(dp) - cos(d) sin(dp) cos(d_a))
/// ```
///
/// computed on unit vectors, with `b = atan2(z, hypot(x, y))`.
///
/// # Usage
///
/// Supply J2000.0 right ascension and declination in radians. Use [`precess_equatorial`]
/// first when the input direction is expressed at a different epoch.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `"right_ascension"` not finite; `"declination"` not
/// finite or `|declination| > pi/2`.
///
/// # Examples
///
/// ```
/// use ricemath_sky::frames::equatorial_to_galactic;
/// let g = equatorial_to_galactic(192.859_48_f64.to_radians(), 27.128_25_f64.to_radians()).unwrap();
/// assert!((g.latitude - core::f64::consts::FRAC_PI_2).abs() < 1e-14);
/// ```
///
/// # See also
///
/// [`galactic_to_equatorial`] performs the inverse conversion.
///
/// # References
///
/// Method: `docs/methods/frames.md#equatorial_to_galactic`. Status: gap: the only named source (IAU 1958 constants) was not read.
///
/// - International Astronomical Union (1958), IAU 1958 galactic coordinate system (pole and node constants); not read: no one has read this work yet; locator: missing; read: none.
pub fn equatorial_to_galactic(right_ascension: f64, declination: f64) -> Result<Galactic, Error> {
    check_finite("right_ascension", right_ascension)?;
    check_latitude("declination", declination)?;
    let ap = deg_to_rad(GALACTIC_POLE_RA_DEG);
    let dp = deg_to_rad(GALACTIC_POLE_DEC_DEG);
    let (sd, cd) = (libm::sin(declination), libm::cos(declination));
    let da = right_ascension - ap;
    let (x1, y1, z1) = (cd * libm::cos(da), cd * libm::sin(da), sd);
    let (sp, cp) = (libm::sin(dp), libm::cos(dp));
    let x2 = x1 * sp - z1 * cp;
    let z2 = x1 * cp + z1 * sp;
    Ok(Galactic {
        longitude: wrap_tau(deg_to_rad(GALACTIC_NCP_LONGITUDE_DEG) - libm::atan2(y1, -x2)),
        latitude: libm::atan2(z2, libm::hypot(x2, y1)),
    })
}

/// The J2000.0 equatorial direction of a galactic direction, radians: the inverse of
/// [`equatorial_to_galactic`].
///
/// Citation: source: none read (see `spec/precession.yaml`); locator: missing; read: none.
///
/// # Usage
///
/// Supply galactic longitude and latitude in radians to obtain J2000.0 equatorial
/// coordinates. Use [`precess_equatorial`] to move the result to another epoch.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `"longitude"` not finite; `"latitude"` not finite or
/// `|latitude| > pi/2`.
///
/// # Examples
///
/// ```
/// use ricemath_sky::frames::galactic_to_equatorial;
/// let q = galactic_to_equatorial(0.0, core::f64::consts::FRAC_PI_2).unwrap();
/// assert!((q.declination - 27.128_25_f64.to_radians()).abs() < 1e-14);
/// ```
///
/// # See also
///
/// [`equatorial_to_galactic`] performs the inverse conversion.
///
/// # References
///
/// Method: `docs/methods/frames.md#galactic_to_equatorial`. Status: gap: the only named source (IAU 1958 constants) was not read.
///
/// - International Astronomical Union (1958), IAU 1958 galactic coordinate system (pole and node constants); not read: no one has read this work yet; locator: missing; read: none.
pub fn galactic_to_equatorial(longitude: f64, latitude: f64) -> Result<Equatorial, Error> {
    check_finite("longitude", longitude)?;
    check_latitude("latitude", latitude)?;
    let ap = deg_to_rad(GALACTIC_POLE_RA_DEG);
    let dp = deg_to_rad(GALACTIC_POLE_DEC_DEG);
    let phi = deg_to_rad(GALACTIC_NCP_LONGITUDE_DEG) - longitude;
    let (sb, cb) = (libm::sin(latitude), libm::cos(latitude));
    let (x2, y2, z2) = (-cb * libm::cos(phi), cb * libm::sin(phi), sb);
    let (sp, cp) = (libm::sin(dp), libm::cos(dp));
    let x1 = x2 * sp + z2 * cp;
    let z1 = z2 * sp - x2 * cp;
    let (sa, ca) = (libm::sin(ap), libm::cos(ap));
    let x = x1 * ca - y2 * sa;
    let y = x1 * sa + y2 * ca;
    Ok(Equatorial {
        right_ascension: wrap_tau(libm::atan2(y, x)),
        declination: libm::atan2(z1, libm::hypot(x, y)),
    })
}

// ---------------------------------------------------------------------------------------------
// Numbers with an uncertainty: the `_u` and `_propagate` forms of the functions above.
// The value is the plain result (same bits). The gradient comes from exact forward-mode
// derivatives of the same formulas. The wrap to [0, 2 pi) and the removal of whole turns do not
// change a derivative. No formula of this module has a seam: every piece is smooth, and a jump
// of a wrapped angle is a whole turn.
// ---------------------------------------------------------------------------------------------

/// The result of [`nutation_u`].
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NutationU {
    /// Nutation in longitude, radians.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub longitude: Field<f64>,
    /// Nutation in obliquity, radians.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub obliquity: Field<f64>,
}

/// The result of [`ecliptic_to_equatorial_u`], [`horizontal_to_equatorial_u`] (as hour angle),
/// [`precess_equatorial_u`] and [`galactic_to_equatorial_u`].
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EquatorialU {
    /// Right ascension, radians in `[0, 2 pi)`.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub right_ascension: Field<f64>,
    /// Declination, radians.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub declination: Field<f64>,
}

/// The result of [`equatorial_to_ecliptic_u`].
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EclipticU {
    /// Ecliptic longitude, radians in `[0, 2 pi)`.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub longitude: Field<f64>,
    /// Ecliptic latitude, radians.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub latitude: Field<f64>,
}

/// The result of [`equatorial_to_horizontal_u`].
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HorizontalU {
    /// Azimuth, radians in `[0, 2 pi)`.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub azimuth: Field<f64>,
    /// Altitude, radians.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub altitude: Field<f64>,
}

/// The result of [`horizontal_to_equatorial_u`].
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HourAngleDeclinationU {
    /// Hour angle, radians in `[0, 2 pi)`.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub hour_angle: Field<f64>,
    /// Declination, radians.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub declination: Field<f64>,
}

/// The result of [`equatorial_to_galactic_u`].
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GalacticU {
    /// Galactic longitude, radians in `[0, 2 pi)`.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub longitude: Field<f64>,
    /// Galactic latitude, radians.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub latitude: Field<f64>,
}

const ANY: (f64, f64) = (f64::NEG_INFINITY, f64::INFINITY);
const LAT_LO: f64 = -core::f64::consts::FRAC_PI_2;
const LAT_HI: f64 = core::f64::consts::FRAC_PI_2;
const JD_LO: f64 = J2000 - JD_SPAN;
const JD_HI: f64 = J2000 + JD_SPAN;

fn jd_centuries<const N: usize>(jd: Dual<N>) -> Dual<N> {
    (jd + -J2000) / DAYS_PER_JULIAN_CENTURY
}

pub(crate) fn mean_obliquity_d<const N: usize>(jd: Dual<N>) -> Dual<N> {
    let t = jd_centuries(jd);
    ((((t * 0.001_813 + -0.000_59) * t) + -46.815_0) * t + 84_381.448) * ARCSEC
}

pub(crate) fn nutation_d<const N: usize>(jd: Dual<N>) -> (Dual<N>, Dual<N>) {
    let t = jd_centuries(jd);
    let omega =
        ((((t / 450_000.0 + 0.002_070_8) * t) + -1_934.136_261) * t + 125.044_52).deg_to_rad();
    let sun = (t * 36_000.769_8 + 280.466_5).deg_to_rad();
    let moon = (t * 481_267.881_3 + 218.316_5).deg_to_rad();
    let dpsi = omega.sin() * -17.20
        + (sun * 2.0).sin() * -1.32
        + (moon * 2.0).sin() * -0.23
        + (omega * 2.0).sin() * 0.21;
    let deps = omega.cos() * 9.20
        + (sun * 2.0).cos() * 0.57
        + (moon * 2.0).cos() * 0.10
        + (omega * 2.0).cos() * -0.09;
    (dpsi * ARCSEC, deps * ARCSEC)
}

/// Right ascension and declination with derivatives, from longitude, latitude and obliquity.
pub(crate) fn ecl_eq_d<const N: usize>(l: Dual<N>, b: Dual<N>, e: Dual<N>) -> [Dual<N>; 2] {
    let (sl, cl, sb, cb, se, ce) = (l.sin(), l.cos(), b.sin(), b.cos(), e.sin(), e.cos());
    let x = cb * cl;
    let y = cb * sl * ce - sb * se;
    let z = sb * ce + cb * se * sl;
    [y.atan2(x), z.atan2(x.hypot(y))]
}

/// Azimuth and altitude with derivatives, from hour angle, declination and latitude.
pub(crate) fn eq_hor_d<const N: usize>(h: Dual<N>, d: Dual<N>, p: Dual<N>) -> [Dual<N>; 2] {
    let (sh, ch, sd, cd, sp, cp) = (h.sin(), h.cos(), d.sin(), d.cos(), p.sin(), p.cos());
    let x = sd * cp - cd * sp * ch;
    let y = -(cd * sh);
    let z = sp * sd + cp * cd * ch;
    [y.atan2(x), z.atan2(x.hypot(y))]
}

pub(crate) fn gmst_d<const N: usize>(jd: Dual<N>) -> Dual<N> {
    let d = jd + -J2000;
    let t = d / DAYS_PER_JULIAN_CENTURY;
    let fraction = d + -libm::floor(d.v);
    let theta = (fraction * 360.0 + 280.460_618_37)
        + d * 0.985_647_366_29
        + t * t * ((t / 38_710_000.0) * -1.0 + 0.000_387_933);
    theta.deg_to_rad()
}

/// Defines the `_u` and `_propagate` forms of a function with one output.
macro_rules! pair1 {
    ($module:literal, $plain:literal, $u:ident, $p:ident, $run:ident, $inputs:ident, $n:literal,
     $($a:ident = $ex:literal),+) => {
        #[doc = concat!("Uncertain form of [`", $plain, "`]: one [`Measured`] for each input, in\n",
            "the same order. The value has the bits of the plain result.\n\n")]
        #[doc = concat!("\n", "# Usage\n\nGive an exact input as `Measured::exact`.\n\n", "# Errors\n\nThe error of the plain call, or the only output is unavailable.\n\n", "# Examples\n\n```\nuse ricemath_sky::uncertain::Measured;\n", "let m = |v| Measured::new(v, 1e-6).unwrap();\n", "let r = ricemath_sky::", $module, "::", stringify!($u), "(", $("m(", $ex, "), ",)+ ");\n", "assert!(r.unwrap().std_dev >= 0.0);\n```\n\n# See also\n\n[`", $plain, "`]")]
        ///
        /// Citation: source: none (no external source text was read); locator: missing; read: none.
        pub fn $u($($a: Measured<f64>),+) -> Result<Uncertain<f64>, UncertainError> {
            $run(&[$($a),+], None, false).map(|p| p.output)
        }

        #[doc = concat!("The `_propagate` form of [`", $plain, "`]: arrays of values and standard\n",
            "deviations, an optional correlation matrix, and the full gradient.\n\n")]
        #[doc = concat!("\n", "# Usage\n\nPass the values, the standard deviations and, if inputs are linked, a matrix.\n\n", "# Examples\n\n```\nlet r = ricemath_sky::", $module, "::", stringify!($p), "([", $($ex, ", ",)+ "], [1e-6; ", $n, "], None);\nlet _ = r;\n```\n\n", "# Errors\n\nThe error of the plain call, a bad standard deviation or correlation\n", "matrix, or the output is unavailable.")]
        ///
        /// Citation: source: none (no external source text was read); locator: missing; read: none.
        pub fn $p(
            x: [f64; $n],
            u: [f64; $n],
            corr: Option<&Correlation<$n>>,
        ) -> Result<Propagated<f64, $n>, UncertainError> {
            let m = join(&x, &u, &$inputs)?;
            $run(&m, corr, true)
        }
    };
}

/// Defines the `_u` and `_propagate` forms of a function with two outputs.
macro_rules! pair2 {
    ($module:literal, $plain:literal, $u:ident, $p:ident, $run:ident, $inputs:ident, $n:literal,
     $ty:ident { $f0:ident, $f1:ident }, $($a:ident = $ex:literal),+) => {
        #[doc = concat!("Uncertain form of [`", $plain, "`]: one [`Measured`] for each input, in\n",
            "the same order. Each output is available or has a reason. The values have the\n",
            "bits of the plain result.\n\n")]
        #[doc = concat!("\n", "# Usage\n\nGive an exact input as `Measured::exact`.\n\n", "# Errors\n\nThe error of the plain call.\n\n", "# Examples\n\n```\nuse ricemath_sky::uncertain::Measured;\n", "let m = |v| Measured::new(v, 1e-6).unwrap();\n", "let r = ricemath_sky::", $module, "::", stringify!($u), "(", $("m(", $ex, "), ",)+ ");\n", "assert!(r.is_ok());\n```\n\n# See also\n\n[`", $plain, "`]")]
        ///
        /// Citation: source: none (no external source text was read); locator: missing; read: none.
        pub fn $u($($a: Measured<f64>),+) -> Result<$ty, UncertainError> {
            let [a, b] = $run(&[$($a),+], None, false)?;
            Ok($ty { $f0: field(a), $f1: field(b) })
        }

        #[doc = concat!("The `_propagate` form of [`", $plain, "`]: arrays of values and standard\n",
            "deviations, an optional correlation matrix, and the full gradient of each output.\n\n")]
        #[doc = concat!("\n", "# Usage\n\nPass the values, the standard deviations and, if inputs are linked, a matrix.\n\n", "# Examples\n\n```\nlet r = ricemath_sky::", $module, "::", stringify!($p), "([", $($ex, ", ",)+ "], [1e-6; ", $n, "], None);\nlet _ = r;\n```\n\n", "# Errors\n\nThe error of the plain call, a bad standard deviation or correlation\nmatrix.")]
        ///
        /// Citation: source: none (no external source text was read); locator: missing; read: none.
        pub fn $p(
            x: [f64; $n],
            u: [f64; $n],
            corr: Option<&Correlation<$n>>,
        ) -> Result<[PropagatedField<$n>; 2], UncertainError> {
            let m = join(&x, &u, &$inputs)?;
            $run(&m, corr, true)
        }
    };
}
pub(crate) use pair1;
pub(crate) use pair2;

const MEAN_OBLIQUITY_IN: [Input; 1] = [input!("jd_tt", JD_LO, JD_HI)];
fn run_mean_obliquity(
    m: &[Measured<f64>; 1],
    corr: Option<&Correlation<1>>,
    strict: bool,
) -> Result<Propagated<f64, 1>, UncertainError> {
    run1(
        &MEAN_OBLIQUITY_IN,
        m,
        corr,
        strict,
        |[a]| mean_obliquity(a),
        |[a]| mean_obliquity_d(a),
    )
}
pair1!(
    "frames",
    "mean_obliquity",
    mean_obliquity_u,
    mean_obliquity_propagate,
    run_mean_obliquity,
    MEAN_OBLIQUITY_IN,
    1,
    jd_tt = "2451545.0"
);

const NUTATION_IN: [Input; 1] = [input!("jd_tt", JD_LO, JD_HI)];
fn run_nutation(
    m: &[Measured<f64>; 1],
    corr: Option<&Correlation<1>>,
    strict: bool,
) -> Result<[PropagatedField<1>; 2], UncertainError> {
    run2(
        &NUTATION_IN,
        m,
        corr,
        strict,
        |[a]| nutation(a).map(|n| (n.longitude, n.obliquity)),
        |[a]| {
            let (p, e) = nutation_d(a);
            [p, e]
        },
    )
}
pair2!(
    "frames",
    "nutation",
    nutation_u,
    nutation_propagate,
    run_nutation,
    NUTATION_IN,
    1,
    NutationU {
        longitude,
        obliquity
    },
    jd_tt = "2451545.0"
);

const ECL_EQ_IN: [Input; 3] = [
    input!("longitude", ANY.0, ANY.1),
    input!("latitude", LAT_LO, LAT_HI),
    input!("obliquity", LAT_LO, LAT_HI),
];
fn run_ecl_eq(
    m: &[Measured<f64>; 3],
    corr: Option<&Correlation<3>>,
    strict: bool,
) -> Result<[PropagatedField<3>; 2], UncertainError> {
    run2(
        &ECL_EQ_IN,
        m,
        corr,
        strict,
        |[l, b, e]| ecliptic_to_equatorial(l, b, e).map(|r| (r.right_ascension, r.declination)),
        |[l, b, e]| ecl_eq_d(l, b, e),
    )
}
pair2!(
    "frames",
    "ecliptic_to_equatorial",
    ecliptic_to_equatorial_u,
    ecliptic_to_equatorial_propagate,
    run_ecl_eq,
    ECL_EQ_IN,
    3,
    EquatorialU {
        right_ascension,
        declination
    },
    longitude = "1.0",
    latitude = "0.2",
    obliquity = "0.409"
);

const EQ_ECL_IN: [Input; 3] = [
    input!("right_ascension", ANY.0, ANY.1),
    input!("declination", LAT_LO, LAT_HI),
    input!("obliquity", LAT_LO, LAT_HI),
];
fn run_eq_ecl(
    m: &[Measured<f64>; 3],
    corr: Option<&Correlation<3>>,
    strict: bool,
) -> Result<[PropagatedField<3>; 2], UncertainError> {
    run2(
        &EQ_ECL_IN,
        m,
        corr,
        strict,
        |[a, d, e]| equatorial_to_ecliptic(a, d, e).map(|r| (r.longitude, r.latitude)),
        |[a, d, e]| {
            let (sa, ca, sd, cd, se, ce) = (a.sin(), a.cos(), d.sin(), d.cos(), e.sin(), e.cos());
            let x = cd * ca;
            let y = cd * sa * ce + sd * se;
            let z = sd * ce - cd * sa * se;
            [y.atan2(x), z.atan2(x.hypot(y))]
        },
    )
}
pair2!(
    "frames",
    "equatorial_to_ecliptic",
    equatorial_to_ecliptic_u,
    equatorial_to_ecliptic_propagate,
    run_eq_ecl,
    EQ_ECL_IN,
    3,
    EclipticU {
        longitude,
        latitude
    },
    right_ascension = "1.0",
    declination = "0.2",
    obliquity = "0.409"
);

const EQ_HOR_IN: [Input; 3] = [
    input!("hour_angle", ANY.0, ANY.1),
    input!("declination", LAT_LO, LAT_HI),
    input!("latitude", LAT_LO, LAT_HI),
];
fn run_eq_hor(
    m: &[Measured<f64>; 3],
    corr: Option<&Correlation<3>>,
    strict: bool,
) -> Result<[PropagatedField<3>; 2], UncertainError> {
    run2(
        &EQ_HOR_IN,
        m,
        corr,
        strict,
        |[h, d, p]| equatorial_to_horizontal(h, d, p).map(|r| (r.azimuth, r.altitude)),
        |[h, d, p]| eq_hor_d(h, d, p),
    )
}
pair2!(
    "frames",
    "equatorial_to_horizontal",
    equatorial_to_horizontal_u,
    equatorial_to_horizontal_propagate,
    run_eq_hor,
    EQ_HOR_IN,
    3,
    HorizontalU { azimuth, altitude },
    hour_angle = "1.0",
    declination = "0.2",
    latitude = "0.8"
);

const HOR_EQ_IN: [Input; 3] = [
    input!("azimuth", ANY.0, ANY.1),
    input!("altitude", LAT_LO, LAT_HI),
    input!("latitude", LAT_LO, LAT_HI),
];
fn run_hor_eq(
    m: &[Measured<f64>; 3],
    corr: Option<&Correlation<3>>,
    strict: bool,
) -> Result<[PropagatedField<3>; 2], UncertainError> {
    run2(
        &HOR_EQ_IN,
        m,
        corr,
        strict,
        |[a, h, p]| horizontal_to_equatorial(a, h, p).map(|r| (r.hour_angle, r.declination)),
        |[a, h, p]| {
            let (sa, ca, sh, ch, sp, cp) = (a.sin(), a.cos(), h.sin(), h.cos(), p.sin(), p.cos());
            let x = ch * ca;
            let y = ch * sa;
            let sd = cp * x + sp * sh;
            let ch_dec = -(sp * x) + cp * sh;
            [(-y).atan2(ch_dec), sd.atan2(y.hypot(ch_dec))]
        },
    )
}
pair2!(
    "frames",
    "horizontal_to_equatorial",
    horizontal_to_equatorial_u,
    horizontal_to_equatorial_propagate,
    run_hor_eq,
    HOR_EQ_IN,
    3,
    HourAngleDeclinationU {
        hour_angle,
        declination
    },
    azimuth = "1.0",
    altitude = "0.5",
    latitude = "0.8"
);

const PARALLACTIC_IN: [Input; 3] = [
    input!("hour_angle", ANY.0, ANY.1),
    input!("declination", LAT_LO, LAT_HI),
    input!("latitude", LAT_LO, LAT_HI),
];
fn run_parallactic(
    m: &[Measured<f64>; 3],
    corr: Option<&Correlation<3>>,
    strict: bool,
) -> Result<Propagated<f64, 3>, UncertainError> {
    run1(
        &PARALLACTIC_IN,
        m,
        corr,
        strict,
        |[h, d, p]| parallactic_angle(h, d, p),
        |[h, d, p]| {
            let (sh, ch, sd, cd, sp, cp) = (h.sin(), h.cos(), d.sin(), d.cos(), p.sin(), p.cos());
            (sh * cp).atan2(sp * cd - cp * sd * ch)
        },
    )
}
pair1!(
    "frames",
    "parallactic_angle",
    parallactic_angle_u,
    parallactic_angle_propagate,
    run_parallactic,
    PARALLACTIC_IN,
    3,
    hour_angle = "1.0",
    declination = "0.2",
    latitude = "0.8"
);

const GMST_IN: [Input; 1] = [input!("jd_ut1", JD_LO, JD_HI)];
fn run_gmst(
    m: &[Measured<f64>; 1],
    corr: Option<&Correlation<1>>,
    strict: bool,
) -> Result<Propagated<f64, 1>, UncertainError> {
    run1(
        &GMST_IN,
        m,
        corr,
        strict,
        |[a]| greenwich_mean_sidereal_time(a),
        |[a]| gmst_d(a),
    )
}
pair1!(
    "frames",
    "greenwich_mean_sidereal_time",
    greenwich_mean_sidereal_time_u,
    greenwich_mean_sidereal_time_propagate,
    run_gmst,
    GMST_IN,
    1,
    jd_ut1 = "2451545.0"
);

const GAST_IN: [Input; 2] = [
    input!("jd_ut1", JD_LO, JD_HI),
    input!("jd_tt", JD_LO, JD_HI),
];
fn run_gast(
    m: &[Measured<f64>; 2],
    corr: Option<&Correlation<2>>,
    strict: bool,
) -> Result<Propagated<f64, 2>, UncertainError> {
    run1(
        &GAST_IN,
        m,
        corr,
        strict,
        |[a, b]| greenwich_apparent_sidereal_time(a, b),
        |[a, b]| {
            let (dpsi, deps) = nutation_d(b);
            let eps = mean_obliquity_d(b) + deps;
            gmst_d(a) + dpsi * eps.cos()
        },
    )
}
pair1!(
    "frames",
    "greenwich_apparent_sidereal_time",
    greenwich_apparent_sidereal_time_u,
    greenwich_apparent_sidereal_time_propagate,
    run_gast,
    GAST_IN,
    2,
    jd_ut1 = "2451545.0",
    jd_tt = "2451545.0"
);

const SEPARATION_IN: [Input; 4] = [
    input!("ra1", ANY.0, ANY.1),
    input!("dec1", LAT_LO, LAT_HI),
    input!("ra2", ANY.0, ANY.1),
    input!("dec2", LAT_LO, LAT_HI),
];
fn run_separation(
    m: &[Measured<f64>; 4],
    corr: Option<&Correlation<4>>,
    strict: bool,
) -> Result<Propagated<f64, 4>, UncertainError> {
    run1(
        &SEPARATION_IN,
        m,
        corr,
        strict,
        |[a, b, c, d]| angular_separation(a, b, c, d),
        |[ra1, d1, ra2, d2]| {
            let da = ra2 - ra1;
            let (s1, c1, s2, c2) = (d1.sin(), d1.cos(), d2.sin(), d2.cos());
            let (sa, ca) = (da.sin(), da.cos());
            let num = (c2 * sa).hypot(c1 * s2 - s1 * c2 * ca);
            num.atan2(s1 * s2 + c1 * c2 * ca)
        },
    )
}
pair1!(
    "frames",
    "angular_separation",
    angular_separation_u,
    angular_separation_propagate,
    run_separation,
    SEPARATION_IN,
    4,
    ra1 = "1.0",
    dec1 = "0.2",
    ra2 = "1.3",
    dec2 = "0.4"
);

const PRECESS_IN: [Input; 4] = [
    input!("right_ascension", ANY.0, ANY.1),
    input!("declination", LAT_LO, LAT_HI),
    input!("jd_tt_from", JD_LO, JD_HI),
    input!("jd_tt_to", JD_LO, JD_HI),
];
fn run_precess(
    m: &[Measured<f64>; 4],
    corr: Option<&Correlation<4>>,
    strict: bool,
) -> Result<[PropagatedField<4>; 2], UncertainError> {
    run2(
        &PRECESS_IN,
        m,
        corr,
        strict,
        |[a, d, f, t]| precess_equatorial(a, d, f, t).map(|r| (r.right_ascension, r.declination)),
        |[ra, dec, from, to]| {
            let t0 = jd_centuries(from);
            let t = jd_centuries(to) - t0;
            let base = ((t0 * -0.000_139 + 1.396_56) * t0) + 2_306.218_1;
            let zeta = ((((t * 0.017_998 + (t0 * -0.000_344 + 0.301_88)) * t) + base) * t) * ARCSEC;
            let z = ((((t * 0.018_203 + (t0 * 0.000_066 + 1.094_68)) * t) + base) * t) * ARCSEC;
            let theta_base = ((t0 * -0.000_217 + -0.853_30) * t0) + 2_004.310_9;
            let theta =
                ((((t * -0.041_833 - (t0 * 0.000_217 + 0.426_65)) * t) + theta_base) * t) * ARCSEC;
            let (sd, cd) = (dec.sin(), dec.cos());
            let a = ra + zeta;
            let (x1, y1, z1) = (cd * a.cos(), cd * a.sin(), sd);
            let (st, ct) = (theta.sin(), theta.cos());
            let (x2, z2) = (ct * x1 - st * z1, st * x1 + ct * z1);
            let (sz, cz) = (z.sin(), z.cos());
            let x3 = cz * x2 - sz * y1;
            let y3 = sz * x2 + cz * y1;
            [y3.atan2(x3), z2.atan2(x3.hypot(y3))]
        },
    )
}
pair2!(
    "frames",
    "precess_equatorial",
    precess_equatorial_u,
    precess_equatorial_propagate,
    run_precess,
    PRECESS_IN,
    4,
    EquatorialU {
        right_ascension,
        declination
    },
    right_ascension = "1.0",
    declination = "0.2",
    jd_tt_from = "2451545.0",
    jd_tt_to = "2460000.0"
);

const EQ_GAL_IN: [Input; 2] = [
    input!("right_ascension", ANY.0, ANY.1),
    input!("declination", LAT_LO, LAT_HI),
];
fn run_eq_gal(
    m: &[Measured<f64>; 2],
    corr: Option<&Correlation<2>>,
    strict: bool,
) -> Result<[PropagatedField<2>; 2], UncertainError> {
    run2(
        &EQ_GAL_IN,
        m,
        corr,
        strict,
        |[a, d]| equatorial_to_galactic(a, d).map(|r| (r.longitude, r.latitude)),
        |[ra, dec]| {
            let ap = deg_to_rad(GALACTIC_POLE_RA_DEG);
            let dp = deg_to_rad(GALACTIC_POLE_DEC_DEG);
            let (sd, cd) = (dec.sin(), dec.cos());
            let da = ra + -ap;
            let (x1, y1, z1) = (cd * da.cos(), cd * da.sin(), sd);
            let (sp, cp) = (libm::sin(dp), libm::cos(dp));
            let x2 = x1 * sp - z1 * cp;
            let z2 = x1 * cp + z1 * sp;
            [
                -(y1.atan2(-x2)) + deg_to_rad(GALACTIC_NCP_LONGITUDE_DEG),
                z2.atan2(x2.hypot(y1)),
            ]
        },
    )
}
pair2!(
    "frames",
    "equatorial_to_galactic",
    equatorial_to_galactic_u,
    equatorial_to_galactic_propagate,
    run_eq_gal,
    EQ_GAL_IN,
    2,
    GalacticU {
        longitude,
        latitude
    },
    right_ascension = "1.0",
    declination = "0.2"
);

const GAL_EQ_IN: [Input; 2] = [
    input!("longitude", ANY.0, ANY.1),
    input!("latitude", LAT_LO, LAT_HI),
];
fn run_gal_eq(
    m: &[Measured<f64>; 2],
    corr: Option<&Correlation<2>>,
    strict: bool,
) -> Result<[PropagatedField<2>; 2], UncertainError> {
    run2(
        &GAL_EQ_IN,
        m,
        corr,
        strict,
        |[l, b]| galactic_to_equatorial(l, b).map(|r| (r.right_ascension, r.declination)),
        |[lon, lat]| {
            let ap = deg_to_rad(GALACTIC_POLE_RA_DEG);
            let dp = deg_to_rad(GALACTIC_POLE_DEC_DEG);
            let phi = -lon + deg_to_rad(GALACTIC_NCP_LONGITUDE_DEG);
            let (sb, cb) = (lat.sin(), lat.cos());
            let (x2, y2, z2) = (-(cb * phi.cos()), cb * phi.sin(), sb);
            let (sp, cp) = (libm::sin(dp), libm::cos(dp));
            let x1 = x2 * sp + z2 * cp;
            let z1 = z2 * sp - x2 * cp;
            let (sa, ca) = (libm::sin(ap), libm::cos(ap));
            let x = x1 * ca - y2 * sa;
            let y = x1 * sa + y2 * ca;
            [y.atan2(x), z1.atan2(x.hypot(y))]
        },
    )
}
pair2!(
    "frames",
    "galactic_to_equatorial",
    galactic_to_equatorial_u,
    galactic_to_equatorial_propagate,
    run_gal_eq,
    GAL_EQ_IN,
    2,
    EquatorialU {
        right_ascension,
        declination
    },
    longitude = "1.0",
    latitude = "0.2"
);

#[rustfmt::skip]
#[path = "generated/frames.rs"]
mod forms;
pub use forms::*;
