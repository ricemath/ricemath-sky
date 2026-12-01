//! Lunar illumination and the next principal phase, using the apparent Sun and Moon positions.
//!
//! Principal phases are roots of the apparent longitude difference minus a multiple of pi/2.
//! The search brackets in one-day steps, then bisects to a width of at most 2^-30 day.

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use crate::constants::ASTRONOMICAL_UNIT_KM;
use crate::error::{Error, check_jd};
use crate::frames::angular_separation;
use crate::illumination::{illuminated_fraction, phase_angle};
use crate::math::wrap_tau;
use crate::moon::moon_position;
use crate::sun::sun_position;

/// The illumination of the Moon seen from the centre of the Earth.
///
/// Elongation is the angular separation of the apparent ecliptic positions. The phase
/// angle uses the Sun and Moon distances; the fraction is `cos(phase_angle / 2)^2`.
///
/// # Example
///
/// ```
/// use ricemath_sky::phases::MoonIllumination;
/// let m = MoonIllumination { elongation: 0.0, phase_angle: core::f64::consts::PI,
///                            illuminated_fraction: 0.0 };
/// assert!(m.illuminated_fraction.abs() < f64::EPSILON);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoonIllumination {
    /// The angle between the Sun and the Moon, radians in `[0, pi]`.
    pub elongation: f64,
    /// The phase angle (Sun - Moon - Earth), radians in `[0, pi]`.
    pub phase_angle: f64,
    /// The illuminated fraction of the disk, in `[0, 1]`.
    pub illuminated_fraction: f64,
}

/// A principal phase, defined by the apparent longitude difference in multiples of pi/2.
///
/// # Example
///
/// ```
/// use ricemath_sky::phases::Quarter;
/// assert_eq!(Quarter::New, Quarter::New);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Quarter {
    /// The apparent longitudes of the Moon and the Sun are equal.
    New,
    /// The Moon is 90 degrees east of the Sun.
    FirstQuarter,
    /// The Moon is 180 degrees east of the Sun.
    Full,
    /// The Moon is 270 degrees east of the Sun.
    LastQuarter,
}

/// The next principal phase after a time, found from the longitude difference.
///
/// # Example
///
/// ```
/// use ricemath_sky::phases::{MoonQuarter, Quarter};
/// let q = MoonQuarter { quarter: Quarter::New, jd_tt: 2_451_545.0 };
/// assert!((q.jd_tt - 2_451_545.0).abs() < f64::EPSILON);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoonQuarter {
    /// Which phase.
    pub quarter: Quarter,
    /// Its time, TT Julian day.
    pub jd_tt: f64,
}

/// Computes lunar elongation, phase angle and illuminated fraction at `jd_tt`.
///
/// The elongation is the angular separation of the apparent ecliptic positions.
/// The phase angle is `atan2(R sin(psi), Delta - R cos(psi))` and the fraction is
/// `cos(i / 2)^2`, using distances in kilometres. `jd_tt` is a TT Julian day.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for `"jd_tt"` unless finite and within 365250 days
/// of J2000.0. Errors from the position and illumination functions propagate unchanged.
///
/// # Example
///
/// ```
/// use ricemath_sky::phases::moon_illumination;
/// let m = moon_illumination(2_451_545.0).unwrap();
/// assert!((0.0..=1.0).contains(&m.illuminated_fraction));
/// ```
pub fn moon_illumination(jd_tt: f64) -> Result<MoonIllumination, Error> {
    check_jd("jd_tt", jd_tt)?;
    let s = sun_position(jd_tt)?;
    let m = moon_position(jd_tt)?;
    let elongation =
        angular_separation(s.apparent_longitude, 0.0, m.apparent_longitude, m.latitude)?;
    let phase_angle = phase_angle(elongation, s.distance * ASTRONOMICAL_UNIT_KM, m.distance)?;
    Ok(MoonIllumination {
        elongation,
        phase_angle,
        illuminated_fraction: illuminated_fraction(phase_angle)?,
    })
}

/// The apparent longitude difference in `[0, 2 pi)`.
fn longitude_difference(jd_tt: f64) -> Result<f64, Error> {
    let m = moon_position(jd_tt)?;
    let s = sun_position(jd_tt)?;
    Ok(wrap_tau(m.apparent_longitude - s.apparent_longitude))
}

/// The residual from a target longitude difference, reduced to `(-pi, pi]`.
fn residual(jd_tt: f64, target: f64) -> Result<f64, Error> {
    let r = wrap_tau(longitude_difference(jd_tt)? - target);
    Ok(if r > PI { r - TAU } else { r })
}

/// Finds the next new Moon, first quarter, full Moon or last quarter after `jd_tt`.
///
/// Counts thresholds pi/2, pi and 3pi/2 in the apparent longitude difference to select
/// the next multiple of pi/2. Brackets its wrapped residual in at most ten one-day
/// steps, then bisects while the bracket exceeds 2^-30 day. Returns its midpoint.
/// `jd_tt` is a finite TT Julian day within 365250 days of J2000.0; the search must
/// also stay within that range.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for `"jd_tt"` if the start or a sampled time is
/// outside the model range or non-finite. Position errors propagate unchanged.
/// Returns [`Error::NoConvergence`] if no crossing is bracketed in ten days.
///
/// # Example
///
/// ```
/// use ricemath_sky::phases::next_moon_quarter;
/// let start = 2_451_545.0;
/// let q = next_moon_quarter(start).unwrap();
/// assert!(q.jd_tt > start && q.jd_tt - start < 8.0);
/// ```
pub fn next_moon_quarter(jd_tt: f64) -> Result<MoonQuarter, Error> {
    check_jd("jd_tt", jd_tt)?;
    let q = longitude_difference(jd_tt)?;
    let mut k = 1_u32;
    for j in 1..=3 {
        if q >= f64::from(j) * FRAC_PI_2 {
            k += 1;
        }
    }
    let target = f64::from(k) * FRAC_PI_2;
    let quarter = match k % 4 {
        0 => Quarter::New,
        1 => Quarter::FirstQuarter,
        2 => Quarter::Full,
        _ => Quarter::LastQuarter,
    };
    let mut a = jd_tt;
    let mut ga = residual(a, target)?;
    for _ in 0..10 {
        let mut b = a + 1.0;
        let gb = residual(b, target)?;
        if ga < 0.0 && gb >= 0.0 {
            while b - a > 1.0 / 1_073_741_824.0 {
                let mid = a.midpoint(b);
                if residual(mid, target)? < 0.0 {
                    a = mid;
                } else {
                    b = mid;
                }
            }
            return Ok(MoonQuarter {
                quarter,
                jd_tt: a.midpoint(b),
            });
        }
        a = b;
        ga = gb;
    }
    Err(Error::NoConvergence {
        reason: "no lunar quarter bracketed in ten days",
    })
}
