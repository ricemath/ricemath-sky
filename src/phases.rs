//! Lunar illumination and the next principal phase, using the apparent Sun and Moon positions.
//!
//! Citation: source: none (no external source text was read); locator: missing; read: none.
//!
//! Principal phases are roots of the apparent longitude difference minus a multiple of pi/2.
//! The search brackets in one-day steps, then bisects to a width of at most 2^-30 day.

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use crate::constants::{ASTRONOMICAL_UNIT_KM, EARTH_EQUATORIAL_RADIUS_KM};
use crate::constants::{J2000, JD_SPAN};
use crate::error::{Error, check_delta_t, check_finite, check_jd, check_latitude};
use crate::frames::{
    angular_separation, greenwich_apparent_sidereal_time, mean_obliquity, nutation,
};
use crate::illumination::{illuminated_fraction, phase_angle};
use crate::math::wrap_tau;
use crate::moon::{moon_position, moon_position_d};
use crate::parallax::geocentric_observer;
use crate::sun::{sun_position, sun_position_d};
use crate::time::ut1_from_tt;
use crate::uncertain::{
    Correlation, Dual, Field, Input, Measured, Propagated, PropagatedField, Unavailable, Uncertain,
    UncertainError, check_corr, check_std, field, input, join, near_limit, output, sigma, split,
};

/// The illumination of the Moon seen from the centre of the Earth.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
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
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub elongation: f64,
    /// The phase angle (Sun - Moon - Earth), radians in `[0, pi]`.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub phase_angle: f64,
    /// The illuminated fraction of the disk, in `[0, 1]`.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub illuminated_fraction: f64,
}

/// A principal phase, defined by the apparent longitude difference in multiples of pi/2.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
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
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    New,
    /// The Moon is 90 degrees east of the Sun.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    FirstQuarter,
    /// The Moon is 180 degrees east of the Sun.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    Full,
    /// The Moon is 270 degrees east of the Sun.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    LastQuarter,
}

/// The next principal phase after a time, found from the longitude difference.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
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
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub quarter: Quarter,
    /// Its time, TT Julian day.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub jd_tt: f64,
}

/// Gives the elongation, the phase angle and the lit fraction of the Moon at a TT time in one
/// call. Use it to show how lit the Moon is.
///
/// Computes lunar elongation, phase angle and illuminated fraction at `jd_tt`.
///
/// Citation: source: none read (see `spec/phases.yaml`); locator: missing; read: none.
///
/// The elongation is the angular separation of the apparent ecliptic positions.
/// The phase angle is `atan2(R sin(psi), Delta - R cos(psi))` and the fraction is
/// `cos(i / 2)^2`, using distances in kilometres. `jd_tt` is a TT Julian day.
///
/// # Usage
///
/// Use this for lunar phase geometry at an instant; use [`next_moon_quarter`]
/// to find the time of a principal phase.
/// `jd_tt` is a finite TT Julian day within 365250 days of J2000.0.
/// Elongation and phase angle are radians in `[0, pi]`; the fraction is in `[0, 1]`.
/// Do not confuse elongation at Earth with phase angle at the Moon or supply UT1.
/// Keep the Julian day in `f64`; rounding it through `f32` loses time resolution.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for `"jd_tt"` unless finite and within 365250 days
/// of J2000.0. Errors from the position and illumination functions propagate unchanged.
///
/// # Examples
///
/// ```
/// use ricemath_sky::moon_illumination;
/// let m = moon_illumination(2_451_545.0).unwrap();
/// assert!((0.0..=1.0).contains(&m.illuminated_fraction));
/// ```
///
/// # See also
///
/// [`next_moon_quarter`] searches for the next principal phase;
/// [`crate::phase_angle`] and [`crate::illuminated_fraction`] accept geometry directly.
///
/// Background: [Lunar phase](https://en.wikipedia.org/wiki/Lunar_phase).
///
/// # References
///
/// Method: `docs/methods/phases.md#moon_illumination`. Status: gap: the only named source (Meeus) was not read.
///
/// - Meeus, J. (edition not given in the spec), Astronomical Algorithms; not read: no one has read this work yet; locator: missing; read: none.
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

/// Finds the next new Moon, first quarter, full Moon or last quarter after a TT time, and when it
/// happens.
///
/// Finds the next new Moon, first quarter, full Moon or last quarter after `jd_tt`.
///
/// Citation: source: none read (see `spec/phases.yaml`); locator: missing; read: none.
///
/// Counts thresholds pi/2, pi and 3pi/2 in the apparent longitude difference to select
/// the next multiple of pi/2. Brackets its wrapped residual in at most ten one-day
/// steps, then bisects while the bracket exceeds 2^-30 day. Returns its midpoint.
/// `jd_tt` is a finite TT Julian day within 365250 days of J2000.0; the search must
/// also stay within that range.
///
/// # Usage
///
/// Use this for the next principal phase strictly after a TT instant; use
/// [`moon_illumination`] for the lit fraction at a chosen instant.
/// `jd_tt` is a finite TT Julian day within 365250 days of J2000.0; the search
/// may need up to ten more days within that range.
/// A quarter is defined by apparent longitude difference, not an exact
/// illuminated fraction. The returned Julian day is TT, not UT1.
/// Keep Julian days in `f64` rather than rounding them through `f32`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for `"jd_tt"` if the start or a sampled time is
/// outside the model range or non-finite. Position errors propagate unchanged.
/// Returns [`Error::NoConvergence`] if no crossing is bracketed in ten days.
///
/// # Examples
///
/// ```
/// use ricemath_sky::next_moon_quarter;
/// let start = 2_451_545.0;
/// let q = next_moon_quarter(start).unwrap();
/// assert!(q.jd_tt > start && q.jd_tt - start < 8.0);
/// ```
///
/// # See also
///
/// [`moon_illumination`] evaluates phase geometry without a time search;
/// [`crate::ut1_from_tt`] converts the returned TT time with a supplied delta T.
///
/// Background: [Lunar phase](https://en.wikipedia.org/wiki/Lunar_phase).
///
/// # References
///
/// Method: `docs/methods/phases.md#next_moon_quarter`. Status: gap: the only named source (Meeus) was not read.
///
/// - Meeus, J. (edition not given in the spec), Astronomical Algorithms; not read: no one has read this work yet; locator: missing; read: none.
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

/// A lunar distance extremum in the truncated Moon model.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoonApsis {
    /// True for perigee (minimum distance), false for apogee (maximum distance).
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub perigee: bool,
    /// Event time as a TT Julian day.
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub jd_tt: f64,
    /// Geocentric distance in kilometres at the event.
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub distance: f64,
}
/// A crossing of the ecliptic by the Moon.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoonNode {
    /// True when latitude crosses from south to north.
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub ascending: bool,
    /// Event time as a TT Julian day.
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub jd_tt: f64,
}
fn lunar_crossing(jd_tt: f64, apsis: bool) -> Result<(f64, bool), Error> {
    check_jd("jd_tt", jd_tt)?;
    let value = |t| -> Result<f64, Error> {
        Ok(if apsis {
            moon_position(t + 1.0 / 128.0)?.distance - moon_position(t - 1.0 / 128.0)?.distance
        } else {
            moon_position(t)?.latitude
        })
    };
    let (step, steps) = if apsis { (0.25, 80) } else { (1.0, 16) };
    let (mut a, mut ga) = (jd_tt, value(jd_tt)?);
    for _ in 0..steps {
        let mut b = a + step;
        let gb = value(b)?;
        if (ga < 0.0 && gb >= 0.0) || (ga > 0.0 && gb <= 0.0) {
            let rising = ga < 0.0;
            while b - a > 1.0 / 1_073_741_824.0 {
                let mid = a.midpoint(b);
                if (value(mid)? < 0.0) == rising {
                    a = mid;
                } else {
                    b = mid;
                }
            }
            return Ok((a.midpoint(b), rising));
        }
        (a, ga) = (b, gb);
    }
    Err(Error::NoConvergence {
        reason: "no lunar event bracketed within the scan limit",
    })
}
/// Finds the next lunar perigee or apogee after `jd_tt`.
/// Scans `d(t+2^-7)-d(t-2^-7)` in 80 quarter-day steps; bisects to `2^-30` day.
///
/// Citation: source: none read (see `spec/moon_apsides.yaml`); locator: missing; read: none.
///
/// # Usage
///
/// Supply a TT Julian day within the model range, leaving room for the scan and its
/// distance samples. The result gives the event time, distance in kilometres, and whether
/// the extremum is perigee.
///
/// # Errors
/// Invalid starts or samples give [`Error::InvalidInput`]; no bracket gives [`Error::NoConvergence`].
/// # Examples
/// ```
/// let event = ricemath_sky::phases::next_moon_apsis(2_451_545.0).unwrap();
/// assert!(event.jd_tt > 2_451_545.0);
/// ```
///
/// # See also
///
/// [`moon_position`] gives the lunar distance at a chosen time; [`next_moon_node`] finds
/// the next crossing of the ecliptic.
///
/// # References
///
/// Method: `docs/methods/phases.md#next_moon_apsis`. Status: gap: no source named; no derivation yet.
///
/// - This repository (algorithm).
pub fn next_moon_apsis(jd_tt: f64) -> Result<MoonApsis, Error> {
    let (jd_tt, perigee) = lunar_crossing(jd_tt, true)?;
    let distance = moon_position(jd_tt)?.distance;
    Ok(MoonApsis {
        perigee,
        jd_tt,
        distance,
    })
}
/// Finds the next ascending or descending lunar node after `jd_tt`.
/// Scans latitude in 16 one-day steps; bisects to `2^-30` day.
///
/// Citation: source: none read (see `spec/moon_apsides.yaml`); locator: missing; read: none.
///
/// # Usage
///
/// Supply a TT Julian day within the model range, leaving room for the scan. The result
/// gives the crossing time and whether the Moon crosses from south to north.
///
/// # Errors
/// Invalid starts or samples give [`Error::InvalidInput`]; no bracket gives [`Error::NoConvergence`].
/// # Examples
/// ```
/// let event = ricemath_sky::phases::next_moon_node(2_451_545.0).unwrap();
/// assert!(event.jd_tt > 2_451_545.0);
/// ```
///
/// # See also
///
/// [`moon_position`] gives the lunar latitude at a chosen time; [`next_moon_apsis`] finds
/// the next distance extremum.
///
/// # References
///
/// Method: `docs/methods/phases.md#next_moon_node`. Status: gap: no source named; no derivation yet.
///
/// - This repository (algorithm).
pub fn next_moon_node(jd_tt: f64) -> Result<MoonNode, Error> {
    let (jd_tt, ascending) = lunar_crossing(jd_tt, false)?;
    Ok(MoonNode { ascending, jd_tt })
}

/// The deepest shadow reached by the lunar disk in this model.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LunarEclipseKind {
    /// The disk enters only the penumbra.
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    Penumbral,
    /// Part of the disk enters the umbra.
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    Partial,
    /// The whole disk enters the umbra.
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    Total,
}
/// Greatest lunar eclipse in the truncated Sun and Moon model.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LunarEclipse {
    /// Deepest shadow reached.
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub kind: LunarEclipseKind,
    /// Time of minimum separation, TT Julian day.
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub jd_tt: f64,
    /// Moon to antisolar point separation in radians.
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub separation: f64,
    /// Fraction of a lunar diameter inside the umbra; may be negative.
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub umbral_magnitude: f64,
    /// Fraction of a lunar diameter inside the penumbra.
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub penumbral_magnitude: f64,
}
/// Computes angular umbral and penumbral radii at the lunar distance, in radians.
/// Uses `1.02 (p_m + p_s -/+ s_s)`, with solar semidiameter `959.63 / r_au` arcsec.
/// The 1.02 shadow enlargement is the stated Chauvenet model; no source text was read.
/// # Usage
/// Supply a TT Julian day within 365250 days of J2000.0. Returns `(umbra, penumbra)`.
/// # Errors
/// Returns [`Error::InvalidInput`] for non-finite or out-of-range `jd_tt`.
/// # Examples
/// ```
/// let (u, p) = ricemath_sky::phases::lunar_shadow_radii(2_451_545.0).unwrap();
/// assert!(u > 0.0 && p > u);
/// ```
/// # See also
/// [`next_lunar_eclipse`] searches for greatest eclipse.
///
/// Citation: source: none read (see `spec/lunar_eclipse.yaml`); locator: missing; read: none.
///
/// # References
///
/// Method: `docs/methods/phases.md#lunar_shadow_radii`. Status: gap: no source named; the 1.02 enlargement is a stated model.
///
/// - This repository (algorithm).
pub fn lunar_shadow_radii(jd_tt: f64) -> Result<(f64, f64), Error> {
    check_jd("jd_tt", jd_tt)?;
    let moon = moon_position(jd_tt)?;
    let sun = sun_position(jd_tt)?;
    let parallax = moon.parallax + libm::asin(6378.14 / (sun.distance * ASTRONOMICAL_UNIT_KM));
    let semidiameter = 959.63 * PI / (180.0 * 3600.0 * sun.distance);
    Ok((
        1.02 * (parallax - semidiameter),
        1.02 * (parallax + semidiameter),
    ))
}
fn shadow_separation(jd_tt: f64) -> Result<f64, Error> {
    let moon = moon_position(jd_tt)?;
    let sun = sun_position(jd_tt)?;
    angular_separation(
        moon.apparent_longitude,
        moon.latitude,
        wrap_tau(sun.apparent_longitude + PI),
        0.0,
    )
}
fn greatest_eclipse(full: f64) -> Result<LunarEclipse, Error> {
    let difference = |t| -> Result<f64, Error> {
        Ok(shadow_separation(t + 1.0 / 128.0)? - shadow_separation(t - 1.0 / 128.0)?)
    };
    let (mut a, mut b) = (full - 0.25, full + 0.25);
    if difference(a)? >= 0.0 || difference(b)? <= 0.0 {
        return Err(Error::NoConvergence {
            reason: "no shadow minimum bracketed near full Moon",
        });
    }
    while b - a > 1.0 / 1_073_741_824.0 {
        let mid = a.midpoint(b);
        if difference(mid)? < 0.0 {
            a = mid;
        } else {
            b = mid;
        }
    }
    let jd_tt = a.midpoint(b);
    let separation = shadow_separation(jd_tt)?;
    let (umbra, penumbra) = lunar_shadow_radii(jd_tt)?;
    let radius = libm::asin(1737.4 / moon_position(jd_tt)?.distance);
    let kind = if separation <= umbra - radius {
        LunarEclipseKind::Total
    } else if separation < umbra + radius {
        LunarEclipseKind::Partial
    } else {
        LunarEclipseKind::Penumbral
    };
    Ok(LunarEclipse {
        kind,
        jd_tt,
        separation,
        umbral_magnitude: (umbra + radius - separation) / (2.0 * radius),
        penumbral_magnitude: (penumbra + radius - separation) / (2.0 * radius),
    })
}
/// Finds the next lunar eclipse among at most eight subsequent full Moons.
/// Minimizes antisolar separation within full Moon +/- 0.25 day by bisecting
/// `sep(t+2^-7)-sep(t-2^-7)` to `2^-30` day. Magnitudes use the lunar disk diameter.
/// # Usage
/// Supply TT within 365250 days of J2000.0, leaving room for all search samples.
/// Searches subsequent full Moons and returns greatest eclipse strictly after the start.
/// # Errors
/// Invalid starts or sampled times return [`Error::InvalidInput`] for `jd_tt`.
/// Returns [`Error::NoConvergence`] if no minimum is bracketed or no eclipse is found.
/// # Examples
/// ```
/// let e = ricemath_sky::phases::next_lunar_eclipse(2_451_545.0).unwrap();
/// assert!(e.jd_tt > 2_451_545.0 && e.penumbral_magnitude > 0.0);
/// ```
/// # See also
/// [`lunar_shadow_radii`] evaluates shadow geometry; [`next_moon_quarter`] finds phases.
///
/// Citation: source: none read (see `spec/lunar_eclipse.yaml`); locator: missing; read: none.
///
/// # References
///
/// Method: `docs/methods/phases.md#next_lunar_eclipse`. Status: gap: no source named; no derivation yet.
///
/// - This repository (algorithm).
pub fn next_lunar_eclipse(jd_tt: f64) -> Result<LunarEclipse, Error> {
    check_jd("jd_tt", jd_tt)?;
    let mut cursor = jd_tt;
    for _ in 0..8 {
        let full = loop {
            let q = next_moon_quarter(cursor)?;
            cursor = q.jd_tt + 1e-7;
            if q.quarter == Quarter::Full {
                break q.jd_tt;
            }
        };
        let eclipse = greatest_eclipse(full)?;
        if eclipse.jd_tt > jd_tt && eclipse.penumbral_magnitude > 0.0 {
            return Ok(eclipse);
        }
    }
    Err(Error::NoConvergence {
        reason: "no lunar eclipse among eight full Moons",
    })
}
/// Kind of a solar eclipse at greatest eclipse.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SolarEclipseKind {
    /// The shadow axis misses the Earth sphere; only the penumbra touches it.
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    Partial,
    /// The axis meets the sphere and the Moon looks smaller than the Sun there.
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    Annular,
    /// The axis meets the sphere and the Moon looks larger than the Sun there.
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    Total,
}
/// Greatest solar eclipse in the truncated Sun and Moon model.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolarEclipse {
    /// Kind of the eclipse.
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub kind: SolarEclipseKind,
    /// Time of least shadow-axis distance, TT Julian day.
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub jd_tt: f64,
    /// Distance of the shadow axis from the geocentre in Earth equatorial radii.
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub axis_distance: f64,
}
const SUN_RADIUS_KM: f64 = 695_700.0;
const MOON_RADIUS_KM: f64 = 1_737.4;
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
/// Returns the axis distance and Sun-Moon distance in km, and the km from the Moon to the geocentre plane.
fn axis_geometry(jd_tt: f64) -> Result<(f64, f64, f64), Error> {
    let moon = moon_position(jd_tt)?;
    let sun = sun_position(jd_tt)?;
    let rs = sun.distance * ASTRONOMICAL_UNIT_KM;
    let (sl, scl) = libm::sincos(sun.apparent_longitude);
    let (ml, mcl) = libm::sincos(moon.apparent_longitude);
    let (lat_s, lat_c) = libm::sincos(moon.latitude);
    let s = [rs * scl, rs * sl, 0.0];
    let m = [
        moon.distance * lat_c * mcl,
        moon.distance * lat_c * ml,
        moon.distance * lat_s,
    ];
    let w = [m[0] - s[0], m[1] - s[1], m[2] - s[2]];
    let len = libm::sqrt(dot(w, w));
    let d = [w[0] / len, w[1] / len, w[2] / len];
    let along = dot(m, d);
    let p = [
        m[0] - along * d[0],
        m[1] - along * d[1],
        m[2] - along * d[2],
    ];
    Ok((libm::sqrt(dot(p, p)), len, -along))
}
fn axis_distance(jd_tt: f64) -> Result<f64, Error> {
    Ok(axis_geometry(jd_tt)?.0 / EARTH_EQUATORIAL_RADIUS_KM)
}
fn greatest_solar(new: f64) -> Result<(SolarEclipse, bool), Error> {
    let difference = |t| -> Result<f64, Error> {
        Ok(axis_distance(t + 1.0 / 128.0)? - axis_distance(t - 1.0 / 128.0)?)
    };
    let (mut a, mut b) = (new - 0.25, new + 0.25);
    if difference(a)? >= 0.0 || difference(b)? <= 0.0 {
        return Err(Error::NoConvergence {
            reason: "no axis minimum bracketed near new Moon",
        });
    }
    while b - a > 1.0 / 1_073_741_824.0 {
        let mid = a.midpoint(b);
        if difference(mid)? < 0.0 {
            a = mid;
        } else {
            b = mid;
        }
    }
    let jd_tt = a.midpoint(b);
    let (perp, length, behind) = axis_geometry(jd_tt)?;
    let distance = perp / EARTH_EQUATORIAL_RADIUS_KM;
    let radius = MOON_RADIUS_KM + behind * (SUN_RADIUS_KM + MOON_RADIUS_KM) / length;
    let kind = if distance >= 1.0 || perp >= EARTH_EQUATORIAL_RADIUS_KM {
        SolarEclipseKind::Partial
    } else {
        // Nearest point where the axis meets the sphere, measured from the Moon.
        let near = behind
            - libm::sqrt(EARTH_EQUATORIAL_RADIUS_KM * EARTH_EQUATORIAL_RADIUS_KM - perp * perp);
        if MOON_RADIUS_KM * (near + length) > SUN_RADIUS_KM * near {
            SolarEclipseKind::Total
        } else {
            SolarEclipseKind::Annular
        }
    };
    let touches = perp < EARTH_EQUATORIAL_RADIUS_KM + radius;
    Ok((
        SolarEclipse {
            kind,
            jd_tt,
            axis_distance: distance,
        },
        touches,
    ))
}
/// Finds the next solar eclipse among at most eight subsequent new Moons.
///
/// Citation: source: none read (see `spec/solar_eclipse.yaml`); locator: missing; read: none.
///
/// Uses geocentric Sun and Moon vectors, a spherical Earth of
/// [`crate::constants::EARTH_EQUATORIAL_RADIUS_KM`], the Sun radius 695700 km and the Moon
/// radius 1737.4 km. The axis distance is minimised within new Moon +/- 0.25 day by bisecting
/// `f(t+2^-7)-f(t-2^-7)` to `2^-30` day. An eclipse needs the axis distance times the Earth
/// radius below the Earth radius plus the penumbral radius at the plane through the geocentre.
///
/// # Usage
///
/// Supply TT within 365250 days of J2000.0, leaving room for all search samples. The result
/// is the greatest eclipse strictly after the start. `axis_distance` is in Earth radii.
///
/// # Errors
///
/// Invalid starts or sampled times return [`Error::InvalidInput`] for `jd_tt`. Returns
/// [`Error::NoConvergence`] if no minimum is bracketed or no eclipse is found.
///
/// # Examples
///
/// ```
/// let e = ricemath_sky::phases::next_solar_eclipse(2_451_545.0).unwrap();
/// assert!(e.jd_tt > 2_451_545.0 && e.axis_distance < 1.6);
/// ```
///
/// # See also
///
/// [`next_lunar_eclipse`] for the Moon in the Earth shadow; [`next_moon_quarter`] finds phases.
///
/// # References
///
/// Method: `docs/methods/phases.md#next_solar_eclipse`. Status: gap: no source named; no derivation yet.
///
/// - This repository (algorithm).
pub fn next_solar_eclipse(jd_tt: f64) -> Result<SolarEclipse, Error> {
    check_jd("jd_tt", jd_tt)?;
    let mut cursor = jd_tt;
    for _ in 0..8 {
        let new = loop {
            let q = next_moon_quarter(cursor)?;
            cursor = q.jd_tt + 1e-7;
            if q.quarter == Quarter::New {
                break q.jd_tt;
            }
        };
        let (eclipse, touches) = greatest_solar(new)?;
        if eclipse.jd_tt > jd_tt && touches {
            return Ok(eclipse);
        }
    }
    Err(Error::NoConvergence {
        reason: "no solar eclipse among eight new Moons",
    })
}

/// Kind of a solar eclipse as one observer sees it.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LocalSolarEclipseKind {
    /// The Moon covers a part of the Sun disk at maximum.
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    Partial,
    /// The whole Moon disk is inside the Sun disk at maximum.
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    Annular,
    /// The Moon disk covers the whole Sun disk at maximum.
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    Total,
}
/// One instant of a local solar eclipse.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocalContact {
    /// Time, TT Julian day.
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub jd_tt: f64,
    /// Topocentric altitude of the Sun centre in radians, without refraction. A negative value
    /// means that the Sun is below the geometric horizon.
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub sun_altitude: f64,
}
/// Local circumstances of a solar eclipse in the truncated Sun and Moon model.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocalSolarEclipse {
    /// Kind seen by the observer.
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub kind: LocalSolarEclipseKind,
    /// Least separation of the two disk centres.
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub maximum: LocalContact,
    /// Fraction of the Sun diameter inside the Moon disk at maximum, along the line of
    /// centres: `(s_sun + s_moon - separation) / (2 s_sun)`. Above 1 for a total eclipse.
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub magnitude: f64,
    /// Moon diameter over Sun diameter at maximum. Some tables give this ratio as the
    /// magnitude of a total or annular eclipse.
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub moon_sun_ratio: f64,
    /// First contact: the disks first touch.
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub first_contact: LocalContact,
    /// Second contact: the total or annular phase begins; `None` for a partial eclipse.
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub second_contact: Option<LocalContact>,
    /// Third contact: the total or annular phase ends; `None` for a partial eclipse.
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub third_contact: Option<LocalContact>,
    /// Fourth contact: the disks last touch.
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub fourth_contact: LocalContact,
}
#[derive(Clone, Copy)]
struct Observer {
    delta_t: f64,
    latitude: f64,
    longitude: f64,
    rho_sin: f64,
    rho_cos: f64,
}
/// The two disks as the observer sees them, angles in radians.
struct Disks {
    separation: f64,
    sun: f64,
    moon: f64,
    sun_altitude: f64,
}
impl Observer {
    fn disks(&self, jd_tt: f64) -> Result<Disks, Error> {
        let moon = moon_position(jd_tt)?;
        let sun = sun_position(jd_tt)?;
        let obliquity = mean_obliquity(jd_tt)? + nutation(jd_tt)?.obliquity;
        let (se, ce) = libm::sincos(obliquity);
        let equatorial = |longitude: f64, latitude: f64, distance: f64| {
            let (sl, cl) = libm::sincos(longitude);
            let (sb, cb) = libm::sincos(latitude);
            let (x, y, z) = (cb * cl, cb * sl, sb);
            [
                distance * x,
                distance * (y * ce - z * se),
                distance * (y * se + z * ce),
            ]
        };
        let jd_ut1 = ut1_from_tt(jd_tt, self.delta_t)?;
        let lst = greenwich_apparent_sidereal_time(jd_ut1, jd_tt)? + self.longitude;
        let (st, ct) = libm::sincos(lst);
        let (sp, cp) = libm::sincos(self.latitude);
        let radius = EARTH_EQUATORIAL_RADIUS_KM;
        let observer = [
            radius * self.rho_cos * ct,
            radius * self.rho_cos * st,
            radius * self.rho_sin,
        ];
        let seen = |v: [f64; 3]| [v[0] - observer[0], v[1] - observer[1], v[2] - observer[2]];
        let s = seen(equatorial(
            sun.apparent_longitude,
            0.0,
            sun.distance * ASTRONOMICAL_UNIT_KM,
        ));
        let m = seen(equatorial(
            moon.apparent_longitude,
            moon.latitude,
            moon.distance,
        ));
        let cross = [
            s[1] * m[2] - s[2] * m[1],
            s[2] * m[0] - s[0] * m[2],
            s[0] * m[1] - s[1] * m[0],
        ];
        let sun_range = libm::sqrt(dot(s, s));
        Ok(Disks {
            separation: libm::atan2(libm::sqrt(dot(cross, cross)), dot(s, m)),
            sun: libm::asin(SUN_RADIUS_KM / sun_range),
            moon: libm::asin(MOON_RADIUS_KM / libm::sqrt(dot(m, m))),
            sun_altitude: libm::asin(dot(s, [cp * ct, cp * st, sp]) / sun_range),
        })
    }

    fn at(&self, jd_tt: f64) -> Result<LocalContact, Error> {
        Ok(LocalContact {
            jd_tt,
            sun_altitude: self.disks(jd_tt)?.sun_altitude,
        })
    }

    /// The contact between maximum `top` and `end`: outer when `inner` is false.
    fn contact(&self, top: f64, end: f64, inner: bool) -> Result<LocalContact, Error> {
        let gap = |t| -> Result<f64, Error> {
            let d = self.disks(t)?;
            let limit = if inner {
                libm::fabs(d.moon - d.sun)
            } else {
                d.sun + d.moon
            };
            Ok(d.separation - limit)
        };
        if gap(end)? <= 0.0 {
            return Err(Error::NoConvergence {
                reason: "a contact is outside the search window",
            });
        }
        let (mut inside, mut outside) = (top, end);
        while libm::fabs(outside - inside) > 1.0 / 1_073_741_824.0 {
            let mid = inside.midpoint(outside);
            if gap(mid)? < 0.0 {
                inside = mid;
            } else {
                outside = mid;
            }
        }
        self.at(inside.midpoint(outside))
    }

    /// The time of least separation within `jd_tt` +/- 0.25 day.
    fn maximum(&self, jd_tt: f64) -> Result<f64, Error> {
        let square = |t| -> Result<f64, Error> {
            let s = self.disks(t)?.separation;
            Ok(s * s)
        };
        let step = 1.0 / 96.0;
        let (mut best, mut least) = (jd_tt, f64::INFINITY);
        for i in -24_i32..=24 {
            let t = jd_tt + f64::from(i) * step;
            let value = square(t)?;
            if value < least {
                (best, least) = (t, value);
            }
        }
        let h = 1.0 / 65_536.0;
        let (mut a, mut b) = (best - step, best + step);
        while b - a > 1.0 / 1_073_741_824.0 {
            let mid = a.midpoint(b);
            if square(mid + h)? < square(mid - h)? {
                a = mid;
            } else {
                b = mid;
            }
        }
        Ok(a.midpoint(b))
    }
}
/// The contact times and magnitude of a solar eclipse for one observer.
///
/// Citation: source: none read (see `spec/local_solar_eclipse.yaml`); locator: missing; read: none.
///
/// The Sun and Moon of [`sun_position`] and [`moon_position`] are moved to the observer on the
/// Earth ellipsoid (parallax of both bodies). The maximum is the least separation of the disk
/// centres within `jd_tt` +/- 0.25 day. The contacts are the times when the separation equals
/// the sum (first, fourth) or the difference (second, third) of the semidiameters, with the
/// Sun radius 695700 km and the Moon radius 1737.4 km. The Moon limb is a circle.
///
/// # Usage
///
/// Supply `jd_tt`, a TT Julian day near the eclipse, for example the time of
/// [`next_solar_eclipse`]; it is within 365250 days of J2000.0, with room for 0.5 day of
/// search. `delta_t` is `TT - UT1` in seconds. `latitude` (geodetic, north positive) and
/// `longitude` (east positive) are radians; `height_m` is metres above the ellipsoid in
/// `[-10000, 100000]`. `Ok(None)` means that the disks do not overlap for this observer. A
/// result can have the Sun below the horizon: read each `sun_altitude`.
///
/// # Errors
///
/// [`Error::InvalidInput`], in argument order: `"jd_tt"`, `"delta_t"`, `"latitude"`,
/// `"longitude"`, `"height_m"`; a sampled time out of range also names `"jd_tt"` or
/// `"jd_ut1"`. [`Error::NoConvergence`] when an eclipse is found but a contact is outside the
/// search window (`jd_tt` is far from the eclipse).
///
/// # Examples
///
/// ```
/// use ricemath_sky::phases::{local_solar_eclipse, next_solar_eclipse};
/// let greatest = next_solar_eclipse(2_460_310.5).unwrap();
/// let (lat, lon) = (32.78_f64.to_radians(), (-96.80_f64).to_radians());
/// let e = local_solar_eclipse(greatest.jd_tt, 69.0, lat, lon, 150.0).unwrap().unwrap();
/// assert!(e.first_contact.jd_tt < e.maximum.jd_tt && e.magnitude > 1.0);
/// ```
///
/// # See also
///
/// [`next_solar_eclipse`] finds the eclipse for the Earth as a whole.
///
/// # References
///
/// Method: `docs/methods/phases.md#local_solar_eclipse`. Status: gap: no source named; no derivation yet.
///
/// - This repository (algorithm).
pub fn local_solar_eclipse(
    jd_tt: f64,
    delta_t: f64,
    latitude: f64,
    longitude: f64,
    height_m: f64,
) -> Result<Option<LocalSolarEclipse>, Error> {
    check_jd("jd_tt", jd_tt)?;
    check_delta_t("delta_t", delta_t)?;
    check_latitude("latitude", latitude)?;
    check_finite("longitude", longitude)?;
    let place = geocentric_observer(latitude, height_m)?;
    let observer = Observer {
        delta_t,
        latitude,
        longitude: wrap_tau(longitude),
        rho_sin: place.rho_sin,
        rho_cos: place.rho_cos,
    };
    let top = observer.maximum(jd_tt)?;
    let d = observer.disks(top)?;
    if d.separation >= d.sun + d.moon {
        return Ok(None);
    }
    let central = d.separation < libm::fabs(d.moon - d.sun);
    let kind = match (central, d.moon > d.sun) {
        (false, _) => LocalSolarEclipseKind::Partial,
        (true, false) => LocalSolarEclipseKind::Annular,
        (true, true) => LocalSolarEclipseKind::Total,
    };
    let inner = |end| -> Result<Option<LocalContact>, Error> {
        if central {
            observer.contact(top, end, true).map(Some)
        } else {
            Ok(None)
        }
    };
    Ok(Some(LocalSolarEclipse {
        kind,
        maximum: observer.at(top)?,
        magnitude: (d.sun + d.moon - d.separation) / (2.0 * d.sun),
        moon_sun_ratio: d.moon / d.sun,
        first_contact: observer.contact(top, top - 0.25, false)?,
        second_contact: inner(top - 0.25)?,
        third_contact: inner(top + 0.25)?,
        fourth_contact: observer.contact(top, top + 0.25, false)?,
    }))
}

/// One local eclipse contact with independent-input standard deviations.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocalContactU {
    /// TT Julian day, with standard deviation in days.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub jd_tt: Uncertain<f64>,
    /// Geometric Sun altitude, with standard deviation in radians.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub sun_altitude: Uncertain<f64>,
}

/// Local eclipse circumstances with independent-input standard deviations.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocalSolarEclipseU {
    /// The unchanged eclipse class; it has no real-valued standard deviation.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub kind: LocalSolarEclipseKind,
    /// Least separation of the disk centres.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub maximum: LocalContactU,
    /// Fraction of the Sun diameter covered along the line of centres.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub magnitude: Uncertain<f64>,
    /// Moon diameter divided by Sun diameter.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub moon_sun_ratio: Uncertain<f64>,
    /// First exterior contact.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub first_contact: LocalContactU,
    /// First interior contact, absent for a partial eclipse.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub second_contact: Option<LocalContactU>,
    /// Last interior contact, absent for a partial eclipse.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub third_contact: Option<LocalContactU>,
    /// Last exterior contact.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub fourth_contact: LocalContactU,
}

/// Real fields in contact order; absent inner contacts have constant zero placeholders.
fn local_eclipse_fields(e: LocalSolarEclipse) -> [f64; 12] {
    let second = e.second_contact.unwrap_or(LocalContact {
        jd_tt: 0.0,
        sun_altitude: 0.0,
    });
    let third = e.third_contact.unwrap_or(LocalContact {
        jd_tt: 0.0,
        sun_altitude: 0.0,
    });
    [
        e.maximum.jd_tt,
        e.maximum.sun_altitude,
        e.magnitude,
        e.moon_sun_ratio,
        e.first_contact.jd_tt,
        e.first_contact.sun_altitude,
        second.jd_tt,
        second.sun_altitude,
        third.jd_tt,
        third.sun_altitude,
        e.fourth_contact.jd_tt,
        e.fourth_contact.sun_altitude,
    ]
}

/// Uncertain form of [`local_solar_eclipse`] for independent measured observer inputs.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
///
/// # Usage
///
/// Units and domains match the plain call. Standard deviations use days, seconds, radians,
/// radians and metres respectively. The central values keep the plain result bits.
/// Kind and optional contacts must stay unchanged at the differentiation samples.
/// `Ok(None)` means no eclipse at the central observer inputs.
///
/// Precision: first-order propagation with checked central differences. This estimates
/// input uncertainty only, not the error of the truncated astronomy model. Near a change
/// of eclipse class or a grazing contact a finite derivative may be unavailable.
///
/// # Errors
///
/// The plain call's errors, or `Unavailable` when a real field has no stable finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_sky::phases::local_solar_eclipse_u;
/// use ricemath_sky::uncertain::Measured;
/// let e = local_solar_eclipse_u(
///     Measured::exact(2_460_409.26), Measured::exact(69.0),
///     Measured::exact(32.78_f64.to_radians()),
///     Measured::exact((-96.80_f64).to_radians()), Measured::exact(150.0),
/// ).unwrap().unwrap();
/// assert!(e.magnitude.value > 1.0);
/// assert_eq!(e.magnitude.std_dev, 0.0);
/// ```
///
/// # See also
///
/// [`local_solar_eclipse`], [`next_solar_eclipse_u`]
///
/// # References
///
/// Method: `docs/methods/phases.md#local_solar_eclipse_u`. Status: complete.
///
/// - This repository (derived).
pub fn local_solar_eclipse_u(
    jd_tt: Measured<f64>,
    delta_t: Measured<f64>,
    latitude: Measured<f64>,
    longitude: Measured<f64>,
    height_m: Measured<f64>,
) -> Result<Option<LocalSolarEclipseU>, UncertainError> {
    let (x, u) = split(&[jd_tt, delta_t, latitude, longitude, height_m]);
    let [jd, dt, lat, lon, height] = x;
    let Some(e) = local_solar_eclipse(jd, dt, lat, lon, height)? else {
        return Ok(None);
    };
    let f = |v: &[f64; 5]| {
        let [jd, dt, lat, lon, height] = *v;
        let r = local_solar_eclipse(jd, dt, lat, lon, height).ok()??;
        (r.kind == e.kind
            && r.second_contact.is_some() == e.second_contact.is_some()
            && r.third_contact.is_some() == e.third_contact.is_some())
        .then(|| local_eclipse_fields(r))
    };
    let (s, warning) = crate::numeric_slope::std_devs(
        f,
        &["jd_tt", "delta_t", "latitude", "longitude", "height_m"],
        &x,
        &u,
    )?;
    let values = local_eclipse_fields(e);
    let mut outputs = values.map(|value| Uncertain {
        value,
        std_dev: 0.0,
        warning,
    });
    for (o, std_dev) in outputs.iter_mut().zip(s) {
        o.std_dev = std_dev;
    }
    let [
        mt,
        ma,
        magnitude,
        moon_sun_ratio,
        ft,
        fa,
        st,
        sa,
        tt,
        ta,
        lt,
        la,
    ] = outputs;
    Ok(Some(LocalSolarEclipseU {
        kind: e.kind,
        maximum: LocalContactU {
            jd_tt: mt,
            sun_altitude: ma,
        },
        magnitude,
        moon_sun_ratio,
        first_contact: LocalContactU {
            jd_tt: ft,
            sun_altitude: fa,
        },
        second_contact: e.second_contact.map(|_| LocalContactU {
            jd_tt: st,
            sun_altitude: sa,
        }),
        third_contact: e.third_contact.map(|_| LocalContactU {
            jd_tt: tt,
            sun_altitude: ta,
        }),
        fourth_contact: LocalContactU {
            jd_tt: lt,
            sun_altitude: la,
        },
    }))
}

const PHASES_JD_IN: [Input; 1] = [input!("jd_tt", J2000 - JD_SPAN, J2000 + JD_SPAN)];

/// The reciprocal of a value with derivatives.
fn recip<const N: usize>(x: Dual<N>) -> Dual<N> {
    let inv = 1.0 / x.v;
    let mut g = x.g;
    for s in &mut g {
        *s *= -inv * inv;
    }
    Dual { v: inv, g }
}

/// The arc sine of a value with derivatives.
fn asin_d<const N: usize>(x: Dual<N>) -> Dual<N> {
    let d = 1.0 / libm::sqrt(1.0 - x.v * x.v);
    let mut g = x.g;
    for s in &mut g {
        *s *= d;
    }
    Dual {
        v: libm::asin(x.v),
        g,
    }
}

/// The three outputs of [`moon_illumination`] with derivatives.
fn moon_illumination_d<const N: usize>(jd: Dual<N>) -> [Dual<N>; 3] {
    let s = sun_position_d(jd);
    let m = moon_position_d(jd);
    let da = m[4] - s[1];
    let (s2, c2) = (m[1].sin(), m[1].cos());
    let num = (c2 * da.sin()).hypot(s2);
    let elongation = num.atan2(c2 * da.cos());
    let sun = s[2] * ASTRONOMICAL_UNIT_KM;
    let phase = (sun * elongation.sin()).atan2(m[2] - sun * elongation.cos());
    let half = (phase / 2.0).cos();
    [elongation, phase, half * half]
}

fn run_moon_illumination(
    m: &[Measured<f64>; 1],
    corr: Option<&Correlation<1>>,
    strict: bool,
) -> Result<[PropagatedField<1>; 3], UncertainError> {
    let (x, u) = split(m);
    check_std(&u, &PHASES_JD_IN)?;
    if let Some(c) = corr {
        check_corr(c)?;
    }
    let p = moon_illumination(x[0])?;
    let [d0, d1, d2] = moon_illumination_d(Dual::<1>::var(x[0], 0));
    let w = near_limit(&x, &u, &PHASES_JD_IN);
    let o = |v: f64, g: Dual<1>| output(v, g.g, &u, corr, &PHASES_JD_IN, w, strict);
    Ok([
        o(p.elongation, d0),
        o(p.phase_angle, d1),
        o(p.illuminated_fraction, d2),
    ])
}

/// The uncertain form of [`MoonIllumination`].
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct MoonIlluminationU {
    /// The elongation, radians.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub elongation: Field<f64>,
    /// The phase angle, radians.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub phase_angle: Field<f64>,
    /// The illuminated fraction.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub illuminated_fraction: Field<f64>,
}

/// Uncertain form of [`moon_illumination`]: one [`Measured`] TT Julian day. The values have the
/// bits of the plain result. At a new Moon with zero lunar latitude the elongation has no
/// single slope: the output is unavailable when the day has a standard deviation.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
///
/// # Usage
///
/// Give an exact day as `Measured::exact`. A standard deviation is in days.
///
/// # Errors
///
/// The error of the plain call, or a bad standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_sky::phases::moon_illumination_u;
/// use ricemath_sky::uncertain::Measured;
/// let r = moon_illumination_u(Measured::new(2_451_545.0, 1e-4).unwrap()).unwrap();
/// assert!(r.illuminated_fraction.is_ok());
/// ```
///
/// # See also
///
/// [`moon_illumination`]
///
/// # References
///
/// Same as [`moon_illumination`]: see its references. Status: gap: same as `moon_illumination`, which is a gap.
pub fn moon_illumination_u(jd_tt: Measured<f64>) -> Result<MoonIlluminationU, UncertainError> {
    let [a, b, c] = run_moon_illumination(&[jd_tt], None, false)?;
    Ok(MoonIlluminationU {
        elongation: field(a),
        phase_angle: field(b),
        illuminated_fraction: field(c),
    })
}

/// The `_propagate` form of [`moon_illumination`]: arrays of value and standard deviation, an
/// optional correlation matrix, and the full gradient of each output.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
///
/// # Usage
///
/// Pass the day, its standard deviation and, optionally, a matrix.
///
/// # Errors
///
/// The error of the plain call, a bad standard deviation or a bad correlation matrix.
///
/// # Examples
///
/// ```
/// let r = ricemath_sky::phases::moon_illumination_propagate([2_451_545.0], [1e-4], None).unwrap();
/// assert!(r[2].is_ok());
/// ```
///
/// # See also
///
/// [`moon_illumination`], [`moon_illumination_u`]
///
/// # References
///
/// Same as [`moon_illumination`]: see its references. Status: gap: same as `moon_illumination`, which is a gap.
pub fn moon_illumination_propagate(
    x: [f64; 1],
    u: [f64; 1],
    corr: Option<&Correlation<1>>,
) -> Result<[PropagatedField<1>; 3], UncertainError> {
    let m = join(&x, &u, &PHASES_JD_IN)?;
    run_moon_illumination(&m, corr, true)
}

fn run_shadow_radii(
    m: &[Measured<f64>; 1],
    corr: Option<&Correlation<1>>,
    strict: bool,
) -> Result<[PropagatedField<1>; 2], UncertainError> {
    let (x, u) = split(m);
    check_std(&u, &PHASES_JD_IN)?;
    if let Some(c) = corr {
        check_corr(c)?;
    }
    let (umbra, penumbra) = lunar_shadow_radii(x[0])?;
    let jd = Dual::<1>::var(x[0], 0);
    let s = sun_position_d(jd);
    let mo = moon_position_d(jd);
    let inv_dist = recip(s[2]);
    let parallax = mo[3] + asin_d(inv_dist * (EARTH_SHADOW_KM / ASTRONOMICAL_UNIT_KM));
    let semidiameter = inv_dist * (959.63 * PI / (180.0 * 3600.0));
    let w = near_limit(&x, &u, &PHASES_JD_IN);
    let o = |v: f64, g: Dual<1>| output(v, g.g, &u, corr, &PHASES_JD_IN, w, strict);
    Ok([
        o(umbra, (parallax - semidiameter) * 1.02),
        o(penumbra, (parallax + semidiameter) * 1.02),
    ])
}

/// The Earth radius of the shadow model of [`lunar_shadow_radii`], kilometres.
const EARTH_SHADOW_KM: f64 = 6378.14;

/// The uncertain form of the result of [`lunar_shadow_radii`].
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct ShadowRadiiU {
    /// The umbral radius, radians.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub umbra: Field<f64>,
    /// The penumbral radius, radians.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub penumbra: Field<f64>,
}

/// Uncertain form of [`lunar_shadow_radii`]: one [`Measured`] TT Julian day. The values have
/// the bits of the plain result.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
///
/// # Usage
///
/// Give an exact day as `Measured::exact`. A standard deviation is in days.
///
/// # Errors
///
/// The error of the plain call, or a bad standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_sky::phases::lunar_shadow_radii_u;
/// use ricemath_sky::uncertain::Measured;
/// let r = lunar_shadow_radii_u(Measured::new(2_451_545.0, 1e-4).unwrap()).unwrap();
/// assert!(r.umbra.is_ok());
/// ```
///
/// # See also
///
/// [`lunar_shadow_radii`]
///
/// # References
///
/// Same as [`lunar_shadow_radii`]: see its references. Status: gap: same as `lunar_shadow_radii`, which is a gap.
pub fn lunar_shadow_radii_u(jd_tt: Measured<f64>) -> Result<ShadowRadiiU, UncertainError> {
    let [a, b] = run_shadow_radii(&[jd_tt], None, false)?;
    Ok(ShadowRadiiU {
        umbra: field(a),
        penumbra: field(b),
    })
}

/// The `_propagate` form of [`lunar_shadow_radii`]: arrays of value and standard deviation, an
/// optional correlation matrix, and the full gradient of the umbra and the penumbra.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
///
/// # Usage
///
/// Pass the day, its standard deviation and, optionally, a matrix.
///
/// # Errors
///
/// The error of the plain call, a bad standard deviation or a bad correlation matrix.
///
/// # Examples
///
/// ```
/// let r = ricemath_sky::phases::lunar_shadow_radii_propagate([2_451_545.0], [1e-4], None).unwrap();
/// assert!(r[0].is_ok());
/// ```
///
/// # See also
///
/// [`lunar_shadow_radii`], [`lunar_shadow_radii_u`]
///
/// # References
///
/// Same as [`lunar_shadow_radii`]: see its references. Status: gap: same as `lunar_shadow_radii`, which is a gap.
pub fn lunar_shadow_radii_propagate(
    x: [f64; 1],
    u: [f64; 1],
    corr: Option<&Correlation<1>>,
) -> Result<[PropagatedField<1>; 2], UncertainError> {
    let m = join(&x, &u, &PHASES_JD_IN)?;
    run_shadow_radii(&m, corr, true)
}

fn run_next_moon_quarter(
    m: &[Measured<f64>; 1],
    corr: Option<&Correlation<1>>,
    strict: bool,
) -> Result<(Quarter, Propagated<f64, 1>), UncertainError> {
    let (x, u) = split(m);
    check_std(&u, &PHASES_JD_IN)?;
    if let Some(c) = corr {
        check_corr(c)?;
    }
    let q = next_moon_quarter(x[0])?;
    // The root of the longitude difference minus the target: the start day only selects the
    // quarter, so its derivative is 0. The nearest quarter is a different one when the start
    // passes the crossing.
    let jd = Dual::<1>::var(q.jd_tt, 0);
    let slope = (moon_position_d(jd)[4] - sun_position_d(jd)[1]).g[0];
    let g = if slope > 0.0 && slope.is_finite() {
        [0.0]
    } else {
        [f64::NAN]
    };
    let w = near_limit(&x, &u, &PHASES_JD_IN);
    let out = output(q.jd_tt, g, &u, corr, &PHASES_JD_IN, w, strict)
        .map_err(UncertainError::Unavailable)?;
    let d = [-1.0];
    if sigma(&d, &u, corr, &PHASES_JD_IN, false).is_ok_and(|s| s > 0.0 && q.jd_tt - x[0] < 2.0 * s)
    {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the quarter is within 2 standard deviations of the start day",
        }));
    }
    Ok((q.quarter, out))
}

/// The uncertain form of [`MoonQuarter`].
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct MoonQuarterU {
    /// Which phase.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub quarter: Quarter,
    /// The TT Julian day of the quarter.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub jd_tt: Uncertain<f64>,
}

/// Uncertain form of [`next_moon_quarter`]: one [`Measured`] TT Julian day. The value has the
/// bits of the plain result. The start day only selects the quarter, so the standard deviation
/// of the result is 0 (the only input has no slope); when the quarter is within 2 standard
/// deviations of the start day, the next quarter is another one and the result is an error
/// (unavailable).
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
///
/// # Usage
///
/// Give an exact day as `Measured::exact`. A standard deviation is in days.
///
/// # Errors
///
/// The error of the plain call, a bad standard deviation, or `Unavailable` near the quarter.
///
/// # Examples
///
/// ```
/// use ricemath_sky::phases::next_moon_quarter_u;
/// use ricemath_sky::uncertain::Measured;
/// let r = next_moon_quarter_u(Measured::new(2_451_545.0, 1e-4).unwrap()).unwrap();
/// assert!(r.jd_tt.value > 2_451_545.0);
/// ```
///
/// # See also
///
/// [`next_moon_quarter`]
///
/// # References
///
/// Same as [`next_moon_quarter`]: see its references. Status: gap: same as `next_moon_quarter`, which is a gap.
pub fn next_moon_quarter_u(jd_tt: Measured<f64>) -> Result<MoonQuarterU, UncertainError> {
    let (quarter, p) = run_next_moon_quarter(&[jd_tt], None, false)?;
    Ok(MoonQuarterU {
        quarter,
        jd_tt: p.output,
    })
}

/// The `_propagate` form of [`next_moon_quarter`]: arrays of value and standard deviation, an
/// optional correlation matrix, and the full gradient of the quarter time.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
///
/// # Usage
///
/// Pass the day, its standard deviation and, optionally, a matrix.
///
/// # Errors
///
/// The error of the plain call, a bad standard deviation or a bad correlation matrix.
///
/// # Examples
///
/// ```
/// let r = ricemath_sky::phases::next_moon_quarter_propagate([2_451_545.0], [1e-4], None);
/// assert!(r.is_ok());
/// ```
///
/// # See also
///
/// [`next_moon_quarter`], [`next_moon_quarter_u`]
///
/// # References
///
/// Same as [`next_moon_quarter`]: see its references. Status: gap: same as `next_moon_quarter`, which is a gap.
pub fn next_moon_quarter_propagate(
    x: [f64; 1],
    u: [f64; 1],
    corr: Option<&Correlation<1>>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    let m = join(&x, &u, &PHASES_JD_IN)?;
    run_next_moon_quarter(&m, corr, true).map(|r| r.1)
}

/// Start-day-only propagation of a searched event. The start day only selects the event, so
/// the derivative of every output is 0; when the event is within 2 standard deviations of the
/// start day, the selection can change and the result is unavailable (an error).
fn run_start_only(
    event: f64,
    event_jd: f64,
    plain: &dyn Fn(f64) -> Option<f64>,
    start: f64,
    m: &[Measured<f64>; 1],
    corr: Option<&Correlation<1>>,
    strict: bool,
) -> Result<Propagated<f64, 1>, UncertainError> {
    let (x, u) = split(m);
    check_std(&u, &PHASES_JD_IN)?;
    if let Some(c) = corr {
        check_corr(c)?;
    }
    let w = near_limit(&x, &u, &PHASES_JD_IN);
    let out = output(event, [0.0], &u, corr, &PHASES_JD_IN, w, strict)
        .map_err(UncertainError::Unavailable)?;
    if let Ok(s) = sigma(&[1.0], &u, corr, &PHASES_JD_IN, false) {
        // The event that the search selects must be the same 2 standard deviations before
        // and after the start day.
        let moved = |d: f64| plain(start + d).is_some_and(|t| (t - event_jd).abs() > 1e-3);
        if s > 0.0 && (moved(-2.0 * s) || moved(2.0 * s)) {
            return Err(UncertainError::Unavailable(Unavailable {
                reason: "the selected event changes within 2 standard deviations of the start day",
            }));
        }
    }
    Ok(out)
}

/// The uncertain form of [`MoonApsis`].
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct MoonApsisU {
    /// True for perigee.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub perigee: bool,
    /// The TT Julian day of the event.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub jd_tt: Uncertain<f64>,
    /// The distance in kilometres at the event.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub distance: Uncertain<f64>,
}

/// The uncertain form of [`MoonNode`].
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct MoonNodeU {
    /// True for an ascending node.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub ascending: bool,
    /// The TT Julian day of the crossing.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub jd_tt: Uncertain<f64>,
}

/// The uncertain form of [`LunarEclipse`].
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct LunarEclipseU {
    /// Deepest shadow reached.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub kind: LunarEclipseKind,
    /// Time of minimum separation, TT Julian day.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub jd_tt: Uncertain<f64>,
    /// Separation in radians.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub separation: Uncertain<f64>,
    /// Umbral magnitude.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub umbral_magnitude: Uncertain<f64>,
    /// Penumbral magnitude.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub penumbral_magnitude: Uncertain<f64>,
}

/// The uncertain form of [`SolarEclipse`].
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct SolarEclipseU {
    /// Kind of the eclipse.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub kind: SolarEclipseKind,
    /// Time of least shadow-axis distance, TT Julian day.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub jd_tt: Uncertain<f64>,
    /// Axis distance in Earth equatorial radii.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub axis_distance: Uncertain<f64>,
}

/// Uncertain form of [`next_moon_apsis`]: one [`Measured`] TT Julian day, the start of the
/// search. The start only selects the event, so the standard deviation of each output is 0;
/// within 2 standard deviations of the start day the result is an error (unavailable). The
/// values have the bits of the plain result.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
///
/// # Usage
///
/// Give an exact day as `Measured::exact`. A standard deviation is in days.
///
/// # Errors
///
/// The error of the plain call, a bad standard deviation, or `Unavailable` near the event.
///
/// # Examples
///
/// ```
/// use ricemath_sky::phases::next_moon_apsis_u;
/// use ricemath_sky::uncertain::Measured;
/// let r = next_moon_apsis_u(Measured::new(2_451_545.0, 1e-4).unwrap()).unwrap();
/// assert!(r.jd_tt.value > 2_451_545.0);
/// ```
///
/// # See also
///
/// [`next_moon_apsis`]
///
/// # References
///
/// Same as [`next_moon_apsis`]: see its references. Status: gap: same as `next_moon_apsis`, which is a gap.
pub fn next_moon_apsis_u(jd_tt: Measured<f64>) -> Result<MoonApsisU, UncertainError> {
    let e = next_moon_apsis(jd_tt.value())?;
    let f = |v: f64| {
        run_start_only(
            v,
            e.jd_tt,
            &|t| next_moon_apsis(t).ok().map(|r| r.jd_tt),
            jd_tt.value(),
            &[jd_tt],
            None,
            false,
        )
        .map(|p| p.output)
    };
    Ok(MoonApsisU {
        perigee: e.perigee,
        jd_tt: f(e.jd_tt)?,
        distance: f(e.distance)?,
    })
}

/// The `_propagate` form of [`next_moon_apsis`]: arrays of value and standard deviation, an
/// optional correlation matrix, and the full gradient (0: the start only selects) of the
/// event time.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
///
/// # Usage
///
/// Pass the start day, its standard deviation and, optionally, a matrix.
///
/// # Errors
///
/// The error of the plain call, a bad standard deviation or a bad correlation matrix.
///
/// # Examples
///
/// ```
/// let r = ricemath_sky::phases::next_moon_apsis_propagate([2_451_545.0], [1e-4], None);
/// assert!(r.is_ok());
/// ```
///
/// # See also
///
/// [`next_moon_apsis`], [`next_moon_apsis_u`]
///
/// # References
///
/// Same as [`next_moon_apsis`]: see its references. Status: gap: same as `next_moon_apsis`, which is a gap.
pub fn next_moon_apsis_propagate(
    x: [f64; 1],
    u: [f64; 1],
    corr: Option<&Correlation<1>>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    let m = join(&x, &u, &PHASES_JD_IN)?;
    let e = next_moon_apsis(x[0])?;
    run_start_only(
        e.jd_tt,
        e.jd_tt,
        &|t| next_moon_apsis(t).ok().map(|r| r.jd_tt),
        x[0],
        &m,
        corr,
        true,
    )
}

/// Uncertain form of [`next_moon_node`]: one [`Measured`] TT Julian day, the start of the
/// search. The start only selects the event, so the standard deviation of the output is 0;
/// within 2 standard deviations of the start day the result is an error (unavailable).
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
///
/// # Usage
///
/// Give an exact day as `Measured::exact`. A standard deviation is in days.
///
/// # Errors
///
/// The error of the plain call, a bad standard deviation, or `Unavailable` near the event.
///
/// # Examples
///
/// ```
/// use ricemath_sky::phases::next_moon_node_u;
/// use ricemath_sky::uncertain::Measured;
/// let r = next_moon_node_u(Measured::new(2_451_545.0, 1e-4).unwrap()).unwrap();
/// assert!(r.jd_tt.value > 2_451_545.0);
/// ```
///
/// # See also
///
/// [`next_moon_node`]
///
/// # References
///
/// Same as [`next_moon_node`]: see its references. Status: gap: same as `next_moon_node`, which is a gap.
pub fn next_moon_node_u(jd_tt: Measured<f64>) -> Result<MoonNodeU, UncertainError> {
    let e = next_moon_node(jd_tt.value())?;
    let t = run_start_only(
        e.jd_tt,
        e.jd_tt,
        &|t| next_moon_node(t).ok().map(|r| r.jd_tt),
        jd_tt.value(),
        &[jd_tt],
        None,
        false,
    )?;
    Ok(MoonNodeU {
        ascending: e.ascending,
        jd_tt: t.output,
    })
}

/// The `_propagate` form of [`next_moon_node`]: arrays of value and standard deviation, an
/// optional correlation matrix, and the full gradient (0: the start only selects).
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
///
/// # Usage
///
/// Pass the start day, its standard deviation and, optionally, a matrix.
///
/// # Errors
///
/// The error of the plain call, a bad standard deviation or a bad correlation matrix.
///
/// # Examples
///
/// ```
/// let r = ricemath_sky::phases::next_moon_node_propagate([2_451_545.0], [1e-4], None);
/// assert!(r.is_ok());
/// ```
///
/// # See also
///
/// [`next_moon_node`], [`next_moon_node_u`]
///
/// # References
///
/// Same as [`next_moon_node`]: see its references. Status: gap: same as `next_moon_node`, which is a gap.
pub fn next_moon_node_propagate(
    x: [f64; 1],
    u: [f64; 1],
    corr: Option<&Correlation<1>>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    let m = join(&x, &u, &PHASES_JD_IN)?;
    let e = next_moon_node(x[0])?;
    run_start_only(
        e.jd_tt,
        e.jd_tt,
        &|t| next_moon_node(t).ok().map(|r| r.jd_tt),
        x[0],
        &m,
        corr,
        true,
    )
}

/// Uncertain form of [`next_lunar_eclipse`]: one [`Measured`] TT Julian day, the start of the
/// search. The start only selects the eclipse, so the standard deviation of each output is 0;
/// within 2 standard deviations of the start day the result is an error (unavailable).
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
///
/// # Usage
///
/// Give an exact day as `Measured::exact`. A standard deviation is in days.
///
/// # Errors
///
/// The error of the plain call, a bad standard deviation, or `Unavailable` near the eclipse.
///
/// # Examples
///
/// ```
/// use ricemath_sky::phases::next_lunar_eclipse_u;
/// use ricemath_sky::uncertain::Measured;
/// let r = next_lunar_eclipse_u(Measured::new(2_451_545.0, 1e-4).unwrap()).unwrap();
/// assert!(r.jd_tt.value > 2_451_545.0);
/// ```
///
/// # See also
///
/// [`next_lunar_eclipse`]
///
/// # References
///
/// Same as [`next_lunar_eclipse`]: see its references. Status: gap: same as `next_lunar_eclipse`, which is a gap.
pub fn next_lunar_eclipse_u(jd_tt: Measured<f64>) -> Result<LunarEclipseU, UncertainError> {
    let e = next_lunar_eclipse(jd_tt.value())?;
    let f = |v: f64| {
        run_start_only(
            v,
            e.jd_tt,
            &|t| next_lunar_eclipse(t).ok().map(|r| r.jd_tt),
            jd_tt.value(),
            &[jd_tt],
            None,
            false,
        )
        .map(|p| p.output)
    };
    Ok(LunarEclipseU {
        kind: e.kind,
        jd_tt: f(e.jd_tt)?,
        separation: f(e.separation)?,
        umbral_magnitude: f(e.umbral_magnitude)?,
        penumbral_magnitude: f(e.penumbral_magnitude)?,
    })
}

/// The `_propagate` form of [`next_lunar_eclipse`]: arrays of value and standard deviation, an
/// optional correlation matrix, and the full gradient (0: the start only selects) of the
/// eclipse time.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
///
/// # Usage
///
/// Pass the start day, its standard deviation and, optionally, a matrix.
///
/// # Errors
///
/// The error of the plain call, a bad standard deviation or a bad correlation matrix.
///
/// # Examples
///
/// ```
/// let r = ricemath_sky::phases::next_lunar_eclipse_propagate([2_451_545.0], [1e-4], None);
/// assert!(r.is_ok());
/// ```
///
/// # See also
///
/// [`next_lunar_eclipse`], [`next_lunar_eclipse_u`]
///
/// # References
///
/// Same as [`next_lunar_eclipse`]: see its references. Status: gap: same as `next_lunar_eclipse`, which is a gap.
pub fn next_lunar_eclipse_propagate(
    x: [f64; 1],
    u: [f64; 1],
    corr: Option<&Correlation<1>>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    let m = join(&x, &u, &PHASES_JD_IN)?;
    let e = next_lunar_eclipse(x[0])?;
    run_start_only(
        e.jd_tt,
        e.jd_tt,
        &|t| next_lunar_eclipse(t).ok().map(|r| r.jd_tt),
        x[0],
        &m,
        corr,
        true,
    )
}

/// Uncertain form of [`next_solar_eclipse`]: one [`Measured`] TT Julian day, the start of the
/// search. The start only selects the eclipse, so the standard deviation of each output is 0;
/// within 2 standard deviations of the start day the result is an error (unavailable).
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
///
/// # Usage
///
/// Give an exact day as `Measured::exact`. A standard deviation is in days.
///
/// # Errors
///
/// The error of the plain call, a bad standard deviation, or `Unavailable` near the eclipse.
///
/// # Examples
///
/// ```
/// use ricemath_sky::phases::next_solar_eclipse_u;
/// use ricemath_sky::uncertain::Measured;
/// let r = next_solar_eclipse_u(Measured::new(2_451_545.0, 1e-4).unwrap()).unwrap();
/// assert!(r.jd_tt.value > 2_451_545.0);
/// ```
///
/// # See also
///
/// [`next_solar_eclipse`]
///
/// # References
///
/// Same as [`next_solar_eclipse`]: see its references. Status: gap: same as `next_solar_eclipse`, which is a gap.
pub fn next_solar_eclipse_u(jd_tt: Measured<f64>) -> Result<SolarEclipseU, UncertainError> {
    let e = next_solar_eclipse(jd_tt.value())?;
    let f = |v: f64| {
        run_start_only(
            v,
            e.jd_tt,
            &|t| next_solar_eclipse(t).ok().map(|r| r.jd_tt),
            jd_tt.value(),
            &[jd_tt],
            None,
            false,
        )
        .map(|p| p.output)
    };
    Ok(SolarEclipseU {
        kind: e.kind,
        jd_tt: f(e.jd_tt)?,
        axis_distance: f(e.axis_distance)?,
    })
}

/// The `_propagate` form of [`next_solar_eclipse`]: arrays of value and standard deviation, an
/// optional correlation matrix, and the full gradient (0: the start only selects) of the
/// eclipse time.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
///
/// # Usage
///
/// Pass the start day, its standard deviation and, optionally, a matrix.
///
/// # Errors
///
/// The error of the plain call, a bad standard deviation or a bad correlation matrix.
///
/// # Examples
///
/// ```
/// let r = ricemath_sky::phases::next_solar_eclipse_propagate([2_451_545.0], [1e-4], None);
/// assert!(r.is_ok());
/// ```
///
/// # See also
///
/// [`next_solar_eclipse`], [`next_solar_eclipse_u`]
///
/// # References
///
/// Same as [`next_solar_eclipse`]: see its references. Status: gap: same as `next_solar_eclipse`, which is a gap.
pub fn next_solar_eclipse_propagate(
    x: [f64; 1],
    u: [f64; 1],
    corr: Option<&Correlation<1>>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    let m = join(&x, &u, &PHASES_JD_IN)?;
    let e = next_solar_eclipse(x[0])?;
    run_start_only(
        e.jd_tt,
        e.jd_tt,
        &|t| next_solar_eclipse(t).ok().map(|r| r.jd_tt),
        x[0],
        &m,
        corr,
        true,
    )
}

#[rustfmt::skip]
#[path = "generated/phases.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{Quarter, greatest_eclipse, greatest_solar, next_moon_quarter};
    use crate::error::Error;

    /// The first principal phase of the given kind after J2000.0.
    fn first(kind: Quarter) -> f64 {
        let mut t = 2_451_545.0;
        loop {
            let q = next_moon_quarter(t).unwrap();
            if q.quarter == kind {
                return q.jd_tt;
            }
            t = q.jd_tt + 1.0e-7;
        }
    }

    #[test]
    fn lunar_bracket_without_a_minimum_is_rejected() {
        // Given a centre two days before or after a full Moon, when the greatest eclipse is
        // searched in +/- 0.25 day, then the separation does not turn there and the result is
        // NoConvergence (the bracket test rejects one end that has the wrong sign).
        let full = first(Quarter::Full);
        for centre in [full - 2.0, full + 2.0] {
            assert!(matches!(
                greatest_eclipse(centre),
                Err(Error::NoConvergence { .. })
            ));
        }
        assert!(greatest_eclipse(full).is_ok());
    }

    #[test]
    fn solar_bracket_without_a_minimum_is_rejected() {
        // Given a centre two days before or after a new Moon, when the greatest solar eclipse
        // is searched in +/- 0.25 day, then the axis distance does not turn there and the
        // result is NoConvergence.
        let new = first(Quarter::New);
        for centre in [new - 2.0, new + 2.0] {
            assert!(matches!(
                greatest_solar(centre),
                Err(Error::NoConvergence { .. })
            ));
        }
        assert!(greatest_solar(new).is_ok());
    }

    /// Geocentric Sun and Moon vectors in km (ecliptic of date, Sun on the ecliptic).
    fn sun_and_moon(t: f64) -> ([f64; 3], [f64; 3]) {
        let moon = super::moon_position(t).unwrap();
        let sun = super::sun_position(t).unwrap();
        let rs = sun.distance * super::ASTRONOMICAL_UNIT_KM;
        let (lon, lat) = (moon.apparent_longitude, moon.latitude);
        (
            [
                rs * libm::cos(sun.apparent_longitude),
                rs * libm::sin(sun.apparent_longitude),
                0.0,
            ],
            [
                moon.distance * libm::cos(lat) * libm::cos(lon),
                moon.distance * libm::cos(lat) * libm::sin(lon),
                moon.distance * libm::sin(lat),
            ],
        )
    }

    fn norm(v: [f64; 3]) -> f64 {
        libm::hypot(libm::hypot(v[0], v[1]), v[2])
    }

    /// Margin of the exact tangent-cone test: positive when the penumbral cone meets the Earth
    /// sphere, in km.
    fn penumbra_margin(t: f64) -> f64 {
        let (s, m) = sun_and_moon(t);
        let w = [m[0] - s[0], m[1] - s[1], m[2] - s[2]];
        let length = norm(w);
        let d = [w[0] / length, w[1] / length, w[2] / length];
        let along = m[0] * d[0] + m[1] * d[1] + m[2] * d[2];
        let perp = libm::sqrt((norm(m) - along) * (norm(m) + along));
        // Outer tangent lines of the Sun and Moon spheres open with the half angle alpha.
        let sin_a = (super::SUN_RADIUS_KM + super::MOON_RADIUS_KM) / length;
        let cos_a = libm::sqrt(1.0 - sin_a * sin_a);
        let cone = super::MOON_RADIUS_KM / cos_a - along * sin_a / cos_a;
        cone + super::EARTH_EQUATORIAL_RADIUS_KM / cos_a - perp
    }

    /// Moon angular radius over Sun angular radius at the first point where the shadow axis
    /// meets the Earth sphere, or `None` when the axis misses the sphere.
    fn disk_ratio(t: f64) -> Option<f64> {
        let (s, m) = sun_and_moon(t);
        let w = [m[0] - s[0], m[1] - s[1], m[2] - s[2]];
        let length = norm(w);
        let d = [w[0] / length, w[1] / length, w[2] / length];
        let along = m[0] * d[0] + m[1] * d[1] + m[2] * d[2];
        let r = super::EARTH_EQUATORIAL_RADIUS_KM;
        let disc = along * along - (norm(m) * norm(m) - r * r);
        if disc <= 0.0 {
            return None;
        }
        let k = -along - libm::sqrt(disc);
        let x = [m[0] + k * d[0], m[1] + k * d[1], m[2] + k * d[2]];
        let to_moon = norm([m[0] - x[0], m[1] - x[1], m[2] - x[2]]);
        let to_sun = norm([s[0] - x[0], s[1] - x[1], s[2] - x[2]]);
        Some(
            libm::asin(super::MOON_RADIUS_KM / to_moon) / libm::asin(super::SUN_RADIUS_KM / to_sun),
        )
    }

    /// Checks one `greatest_solar` result against the exact geometry; returns the touch margin
    /// in km and the disk ratio of a central eclipse.
    fn check_solar(new: f64) -> (f64, Option<f64>) {
        let (e, touches) = greatest_solar(new).unwrap();
        let margin = penumbra_margin(e.jd_tt);
        // The plane test of the code and the exact cone differ by less than 0.2 km.
        if margin.abs() > 0.5 {
            assert_eq!(touches, margin > 0.0, "{}: margin {margin} km", e.jd_tt);
        }
        let ratio = disk_ratio(e.jd_tt).filter(|_| e.axis_distance < 1.0);
        match ratio {
            Some(ratio) => {
                let want = if ratio > 1.0 {
                    super::SolarEclipseKind::Total
                } else {
                    super::SolarEclipseKind::Annular
                };
                assert_eq!(e.kind, want, "{}: ratio {ratio}", e.jd_tt);
            }
            None => assert_eq!(e.kind, super::SolarEclipseKind::Partial, "{}", e.jd_tt),
        }
        (margin, ratio)
    }

    /// The first new Moon after `t`.
    fn new_after(mut t: f64) -> f64 {
        loop {
            let q = next_moon_quarter(t).unwrap();
            if q.quarter == Quarter::New {
                return q.jd_tt;
            }
            t = q.jd_tt + 1.0e-7;
        }
    }

    #[test]
    fn solar_kind_agrees_with_exact_disk_sizes() {
        // Given the new Moons of 30 years after J2000.0, when greatest_solar runs, then each
        // central eclipse is total exactly when the Moon disk is larger than the Sun disk at
        // the first point where the axis meets the Earth sphere, and the touch flag agrees
        // with the exact tangent cone of the Sun and Moon spheres.
        let (mut new, mut near_kind) = (new_after(2_451_545.0), 0);
        while new < 2_451_545.0 + 30.0 * 365.25 {
            if let (_, Some(ratio)) = check_solar(new) {
                near_kind += usize::from((ratio - 1.0).abs() < 0.01);
            }
            // A synodic month is longer than 29 days, so this finds the next new Moon.
            new = new_after(new + 29.0);
        }
        // The span holds central eclipses close to the total or annular limit.
        assert!(near_kind > 0, "{near_kind}");
    }

    #[test]
    fn solar_touch_agrees_with_exact_cone_near_the_limit() {
        // Given new Moons where the penumbra passes within 10 km of the Earth limb, when
        // greatest_solar runs, then the touch flag agrees with the exact tangent cone.
        for start in [2_305_136.5, 2_722_640.5, 2_117_617.5] {
            let (margin, _) = check_solar(new_after(start));
            assert!(margin > 0.5 && margin < 10.0, "{start}: margin {margin} km");
        }
    }

    #[test]
    fn solar_kind_is_annular_for_off_centre_eclipses_near_the_limit() {
        // Given central eclipses far from the Earth centre with disks of almost equal size,
        // when greatest_solar runs, then the kind is annular, as the exact disk sizes say.
        // The surface point is farther from the Moon here than one Earth radius suggests.
        for start in [2_401_815.5, 2_411_885.5, 2_463_357.5] {
            let (_, ratio) = check_solar(new_after(start));
            assert!(
                ratio.is_some_and(|r| r > 0.99 && r < 1.0),
                "{start}: {ratio:?}"
            );
        }
    }
}
