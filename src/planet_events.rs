//! Planet apsides (perihelion, aphelion) and planetary transits across the Sun.
//!
//! Citation: source: none (no external source text was read); locator: missing; read: none.
//!
//! The crate has no planet theory and no element table: the caller gives the orbit or the
//! positions. Two apsis methods are given, because they differ by days for a perturbed orbit:
//! [`next_apsis_kepler`] (two-body, from mean elements) and [`next_apsis_search`] (the extremum
//! of the distance that the caller's ephemeris gives). Times are TT Julian days.

use core::f64::consts::PI;

use crate::constants::ASTRONOMICAL_UNIT_KM;
use crate::error::{Error, check_finite, check_jd, check_latitude, invalid};
use crate::frames::angular_separation;
use crate::math::wrap_tau;

/// Samples of the transit window.
const SAMPLES: u32 = 400;
/// Largest number of steps of the apsis search.
const MAX_STEPS: u32 = 100_000;
/// Halvings or golden-section steps: enough to shrink any bracket below the `f64` spacing.
const REFINE: u32 = 80;

/// Which apsis of a heliocentric orbit.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Apsis {
    /// The least distance from the Sun.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    Perihelion,
    /// The greatest distance from the Sun.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    Aphelion,
}

/// Mean elements of an elliptic orbit, as far as the apsides need them.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Orbit {
    /// The epoch of `mean_anomaly`, TT Julian day.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub epoch_jd_tt: f64,
    /// The mean anomaly at the epoch, radians.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub mean_anomaly: f64,
    /// The mean motion, radians per day, above 0.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub mean_motion: f64,
    /// The semi-major axis, au, above 0.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub semi_major_axis: f64,
    /// The eccentricity, in `[0, 1)`.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub eccentricity: f64,
}

/// One apsis passage.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ApsisEvent {
    /// The time, TT Julian day.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub jd_tt: f64,
    /// The distance from the Sun at that time, au.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub distance: f64,
}

/// A geocentric place of the Sun or of a planet.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkyPosition {
    /// Right ascension, radians.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub right_ascension: f64,
    /// Declination, radians in `[-pi/2, pi/2]`.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub declination: f64,
    /// Distance from the centre of the Earth, au.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub distance: f64,
}

/// The window and the sizes of the bodies of a transit search.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransitQuery {
    /// Start of the window, TT Julian day.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub jd_tt_start: f64,
    /// End of the window, TT Julian day, after the start and at most 30 days later.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub jd_tt_end: f64,
    /// Radius of the Sun, km, above 0.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub sun_radius_km: f64,
    /// Radius of the planet, km, above 0.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub planet_radius_km: f64,
}

/// A geocentric transit. All times are TT Julian days.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transit {
    /// First contact: the discs touch from outside.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub exterior_ingress: f64,
    /// Second and third contact; `None` for a grazing transit.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub interior: Option<(f64, f64)>,
    /// The time of the least separation of the centres.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub greatest: f64,
    /// Last contact: the discs touch from outside.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub exterior_egress: f64,
    /// The least separation of the centres, radians.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub min_separation: f64,
}

fn check_positive(name: &'static str, v: f64) -> Result<(), Error> {
    if v.is_finite() && v > 0.0 {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and above 0"))
    }
}

/// The first apsis at or after `jd_tt` of a two-body (Kepler) orbit.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
///
/// The perihelion is where the mean anomaly `M0 + n (t - t0)` is 0 and the aphelion where it
/// is `pi`; the distance is `a (1 - e)` or `a (1 + e)`.
///
/// # Usage
///
/// Use this with mean or osculating elements. It ignores perturbations: for the Earth the
/// true passage can differ by more than a day. Use [`next_apsis_search`] with an ephemeris
/// for the true extremum. Angles are radians, distances au, times TT Julian days within
/// 365250 days of J2000.0.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `"jd_tt"`, `"epoch_jd_tt"`, `"mean_anomaly"`,
/// `"mean_motion"`, `"semi_major_axis"` or `"eccentricity"`, checked in that order;
/// `"jd_tt"` also when the result would leave the date range.
///
/// # Examples
///
/// ```
/// use ricemath_sky::planet_events::{Apsis, Orbit, next_apsis_kepler};
/// let orbit = Orbit {
///     epoch_jd_tt: 2_451_545.0,
///     mean_anomaly: 0.0,
///     mean_motion: core::f64::consts::TAU / 100.0,
///     semi_major_axis: 2.0,
///     eccentricity: 0.5,
/// };
/// let far = next_apsis_kepler(2_451_545.0, Apsis::Aphelion, &orbit)?;
/// assert!((far.jd_tt - 2_451_595.0).abs() < 1e-8);
/// assert_eq!(far.distance, 3.0);
/// # Ok::<(), ricemath_sky::Error>(())
/// ```
///
/// # See also
///
/// [`next_apsis_search`] finds the extremum of a given distance function.
pub fn next_apsis_kepler(jd_tt: f64, apsis: Apsis, orbit: &Orbit) -> Result<ApsisEvent, Error> {
    check_jd("jd_tt", jd_tt)?;
    check_jd("epoch_jd_tt", orbit.epoch_jd_tt)?;
    check_finite("mean_anomaly", orbit.mean_anomaly)?;
    check_positive("mean_motion", orbit.mean_motion)?;
    check_positive("semi_major_axis", orbit.semi_major_axis)?;
    let e = orbit.eccentricity;
    if !(0.0..1.0).contains(&e) {
        return Err(invalid("eccentricity", "must be in [0, 1)"));
    }
    let (target, factor) = match apsis {
        Apsis::Perihelion => (0.0, 1.0 - e),
        Apsis::Aphelion => (PI, 1.0 + e),
    };
    let now = orbit.mean_anomaly + orbit.mean_motion * (jd_tt - orbit.epoch_jd_tt);
    let time = jd_tt + wrap_tau(target - wrap_tau(now)) / orbit.mean_motion;
    check_jd("jd_tt", time)?;
    Ok(ApsisEvent {
        jd_tt: time,
        distance: orbit.semi_major_axis * factor,
    })
}

/// The minimum of `f` in `[lo, hi]` by golden-section search.
fn golden_min<F: FnMut(f64) -> Result<f64, Error>>(
    mut lo: f64,
    mut hi: f64,
    f: &mut F,
) -> Result<f64, Error> {
    const G: f64 = 0.618_033_988_749_894_9;
    let mut x1 = hi - G * (hi - lo);
    let mut x2 = lo + G * (hi - lo);
    let (mut f1, mut f2) = (f(x1)?, f(x2)?);
    for _ in 0..REFINE {
        if f1 < f2 {
            (hi, x2, f2) = (x2, x1, f1);
            x1 = hi - G * (hi - lo);
            f1 = f(x1)?;
        } else {
            (lo, x1, f1) = (x1, x2, f2);
            x2 = lo + G * (hi - lo);
            f2 = f(x2)?;
        }
    }
    Ok(f64::midpoint(lo, hi))
}

/// The first apsis at or after `jd_tt` as the extremum of a heliocentric distance function.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
///
/// `distance_au` gives the distance from the Sun (au) at a TT Julian day. It is sampled every
/// `step_days` until three samples bracket an extremum, which golden-section search refines.
///
/// # Usage
///
/// Use this with an ephemeris. `step_days` is in `(0, 10000]`; take about 1/20 of the period,
/// and less than the time between two extrema of the same kind, or an extremum is missed.
/// Near an extremum the distance is flat, so the time is good to about `1e-7` of the period.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `"jd_tt"` (also when a sample leaves the date range) or
/// `"step_days"`; [`Error::NoValue`] for a distance that is not finite;
/// [`Error::NoConvergence`] after 100000 samples without an extremum; errors of
/// `distance_au` pass unchanged.
///
/// # Examples
///
/// ```
/// use ricemath_sky::planet_events::{Apsis, next_apsis_search};
/// let near = next_apsis_search(2_451_545.0, Apsis::Perihelion, 5.0, |t| {
///     Ok(1.0 + 0.001 * (t - 2_451_575.0) * (t - 2_451_575.0))
/// })?;
/// assert!((near.jd_tt - 2_451_575.0).abs() < 1e-4);
/// # Ok::<(), ricemath_sky::Error>(())
/// ```
///
/// # See also
///
/// [`next_apsis_kepler`] needs only mean elements.
pub fn next_apsis_search<F>(
    jd_tt: f64,
    apsis: Apsis,
    step_days: f64,
    mut distance_au: F,
) -> Result<ApsisEvent, Error>
where
    F: FnMut(f64) -> Result<f64, Error>,
{
    check_jd("jd_tt", jd_tt)?;
    if !(step_days > 0.0 && step_days <= 10_000.0) {
        return Err(invalid("step_days", "must be in (0, 10000]"));
    }
    let sign = match apsis {
        Apsis::Perihelion => 1.0,
        Apsis::Aphelion => -1.0,
    };
    // The minimum of `signed` is the wanted apsis.
    let mut signed = |t: f64| {
        check_jd("jd_tt", t)?;
        let d = distance_au(t)?;
        if d.is_finite() {
            Ok(sign * d)
        } else {
            Err(Error::NoValue {
                reason: "the distance is not finite",
            })
        }
    };
    let mut t = jd_tt;
    let mut before = signed(t - step_days)?;
    let mut here = signed(t)?;
    for _ in 0..MAX_STEPS {
        let after = signed(t + step_days)?;
        if here < before && here <= after {
            let time = golden_min(t - step_days, t + step_days, &mut signed)?;
            // An extremum just before the start is not the answer.
            if time >= jd_tt {
                return Ok(ApsisEvent {
                    jd_tt: time,
                    distance: sign * signed(time)?,
                });
            }
        }
        (before, here) = (here, after);
        t += step_days;
    }
    Err(Error::NoConvergence {
        reason: "no apsis within the step limit",
    })
}

/// Separation of the centres, the two semi-diameters and the two distances at one time.
struct Discs {
    separation: f64,
    sun: f64,
    planet: f64,
    in_front: bool,
}

fn semi_diameter(radius_km: f64, distance_au: f64) -> Result<f64, Error> {
    let ratio = radius_km / (distance_au * ASTRONOMICAL_UNIT_KM);
    if ratio > 0.0 && ratio < 1.0 {
        Ok(libm::asin(ratio))
    } else {
        Err(Error::NoValue {
            reason: "a distance is not valid",
        })
    }
}

/// The time between `inside` (`f <= 0`) and `outside` (`f > 0`) where `f` changes sign.
fn bisect<F: FnMut(f64) -> Result<f64, Error>>(
    mut inside: f64,
    mut outside: f64,
    f: &mut F,
) -> Result<f64, Error> {
    for _ in 0..REFINE {
        let mid = f64::midpoint(inside, outside);
        if f(mid)? <= 0.0 {
            inside = mid;
        } else {
            outside = mid;
        }
    }
    Ok(f64::midpoint(inside, outside))
}

/// Steps from `from` (`f <= 0`) toward `limit` until `f > 0`, then bisects.
fn find_contact<F: FnMut(f64) -> Result<f64, Error>>(
    from: f64,
    limit: f64,
    step: f64,
    f: &mut F,
) -> Result<f64, Error> {
    let mut inside = from;
    for _ in 0..=SAMPLES {
        let next = inside + step;
        let next = if (next - limit) * step > 0.0 {
            limit
        } else {
            next
        };
        if f(next)? > 0.0 {
            return bisect(inside, next, f);
        }
        inside = next;
    }
    Err(Error::NoValue {
        reason: "a contact is outside the window",
    })
}

/// The geocentric transit of a planet across the Sun in a time window.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
///
/// `sun` and `planet` give the geocentric places at a TT Julian day, in the same frame and with
/// the same corrections. The window is sampled 400 times; the least separation is refined by
/// golden-section search and the contacts by bisection, where the separation equals the sum
/// (exterior) or the difference (interior) of the semi-diameters `asin(radius / distance)`.
///
/// # Usage
///
/// Give a window of about one or two days around an inferior conjunction of Mercury or Venus.
/// The result is geocentric: a place on the Earth sees contacts that differ by minutes.
///
/// `Ok(None)` when there is no transit: the closest approach is not inside the window, the
/// discs do not touch, or the planet is farther than the Sun.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `"jd_tt_start"`, `"jd_tt_end"`, `"sun_radius_km"`,
/// `"planet_radius_km"`, `"ra1"`, `"dec1"`, `"ra2"` or `"dec2"` (a place of a body);
/// [`Error::NoValue`] for a distance that is not valid, or when a contact is outside the
/// window; errors of the callbacks pass unchanged.
///
/// # Examples
///
/// ```
/// use ricemath_sky::planet_events::{SkyPosition, TransitQuery, planet_transit_search};
/// let query = TransitQuery {
///     jd_tt_start: 2_451_545.0,
///     jd_tt_end: 2_451_546.0,
///     sun_radius_km: 700_000.0,
///     planet_radius_km: 6_000.0,
/// };
/// let place = |ra, distance| SkyPosition { right_ascension: ra, declination: 0.0, distance };
/// let transit = planet_transit_search(
///     &query,
///     |_| Ok(place(1.0, 1.0)),
///     |t| Ok(place(1.0 + 0.02 * (t - 2_451_545.5), 0.3)),
/// )?;
/// assert!((transit.unwrap().greatest - 2_451_545.5).abs() < 1e-4);
/// # Ok::<(), ricemath_sky::Error>(())
/// ```
///
/// # See also
///
/// [`crate::angular_separation`] gives the separation of two places.
pub fn planet_transit_search<S, P>(
    query: &TransitQuery,
    mut sun: S,
    mut planet: P,
) -> Result<Option<Transit>, Error>
where
    S: FnMut(f64) -> Result<SkyPosition, Error>,
    P: FnMut(f64) -> Result<SkyPosition, Error>,
{
    let (start, end) = (query.jd_tt_start, query.jd_tt_end);
    check_jd("jd_tt_start", start)?;
    check_jd("jd_tt_end", end)?;
    if !(end > start && end - start <= 30.0) {
        return Err(invalid("jd_tt_end", "must be 0 to 30 days after the start"));
    }
    check_positive("sun_radius_km", query.sun_radius_km)?;
    check_positive("planet_radius_km", query.planet_radius_km)?;

    let mut discs = |t: f64| -> Result<Discs, Error> {
        let (s, p) = (sun(t)?, planet(t)?);
        check_latitude("dec1", s.declination)?;
        check_latitude("dec2", p.declination)?;
        Ok(Discs {
            separation: angular_separation(
                s.right_ascension,
                s.declination,
                p.right_ascension,
                p.declination,
            )?,
            sun: semi_diameter(query.sun_radius_km, s.distance)?,
            planet: semi_diameter(query.planet_radius_km, p.distance)?,
            in_front: p.distance < s.distance,
        })
    };

    let step = (end - start) / f64::from(SAMPLES);
    let at = |i: u32| start + step * f64::from(i);
    let mut best = (0, f64::INFINITY);
    for i in 0..=SAMPLES {
        let separation = discs(at(i))?.separation;
        if separation < best.1 {
            best = (i, separation);
        }
    }
    if best.0 == 0 || best.0 == SAMPLES {
        return Ok(None);
    }
    let greatest = golden_min(at(best.0 - 1), at(best.0 + 1), &mut |t| {
        Ok(discs(t)?.separation)
    })?;
    let middle = discs(greatest)?;
    if !middle.in_front || middle.separation > middle.sun + middle.planet {
        return Ok(None);
    }

    // `inner` is +1 for the exterior contacts and -1 for the interior ones.
    let mut contact = |inner: f64, limit: f64| {
        let toward = if limit > greatest { step } else { -step };
        find_contact(greatest, limit, toward, &mut |t| {
            let d = discs(t)?;
            Ok(d.separation - (d.sun + inner * d.planet))
        })
    };
    let exterior_ingress = contact(1.0, start)?;
    let exterior_egress = contact(1.0, end)?;
    let interior = if middle.separation < middle.sun - middle.planet {
        Some((contact(-1.0, start)?, contact(-1.0, end)?))
    } else {
        None
    };
    Ok(Some(Transit {
        exterior_ingress,
        interior,
        greatest,
        exterior_egress,
        min_separation: middle.separation,
    }))
}
