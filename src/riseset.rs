//! Rise, upper transit and set of any body within one UT1 day.
//!
//! Citation: source: none (no external source text was read); locator: missing; read: none.
//!
//! The day is `[jd_ut1_start, jd_ut1_start + 1]`. Twenty-five hourly samples bracket the
//! events, and bisection halves each bracket to `2^-30` day. Two crossings inside one hour
//! are not found: that is the definition the fixture rows use.

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use crate::constants::{J2000, SECONDS_PER_DAY};
use crate::error::{Error, check_delta_t, check_jd, check_latitude, invalid};
use crate::frames::{equatorial_to_horizontal, greenwich_apparent_sidereal_time};
use crate::math::wrap_tau;

/// The apparent place of a body at one time, and the altitude that defines its rise and set.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyState {
    /// The apparent right ascension, radians.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub right_ascension: f64,
    /// The apparent declination, radians.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub declination: f64,
    /// The geometric altitude of the centre at the rise and the set, radians (for example
    /// `crate::constants::SUN_RISE_SET_ALTITUDE`).
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub standard_altitude: f64,
}

/// The events of one day: each is a UT1 Julian day, or `None` when it does not happen.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DayEvents {
    /// The first rise in the day.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub rise: Option<f64>,
    /// The first upper transit (hour angle 0) in the day.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub transit: Option<f64>,
    /// The first set in the day.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub set: Option<f64>,
}

/// Bisection stops when the bracket is at most this wide: `2^-30` day.
const MAX_BRACKET: f64 = 1.0 / 1_073_741_824.0;

/// An angle in radians reduced to `(-pi, pi]`.
fn wrap_pi(angle: f64) -> f64 {
    let reduced = wrap_tau(angle);
    if reduced > PI { reduced - TAU } else { reduced }
}

/// Altitude minus the standard altitude, and the hour angle in `(-pi, pi]`, at one UT1 time.
///
/// `H = longitude + gast(t, t + delta_t / 86400) - right ascension`, and `g` is the
/// altitude from [`equatorial_to_horizontal`] minus the standard altitude. The body function
/// is called with the TT Julian day.
fn place<F>(
    t_ut1: f64,
    delta_t: f64,
    latitude: f64,
    longitude: f64,
    body: &F,
) -> Result<(f64, f64), Error>
where
    F: Fn(f64) -> Result<BodyState, Error>,
{
    let jd_tt = t_ut1 + delta_t / SECONDS_PER_DAY;
    let state = body(jd_tt)?;
    if !(state.right_ascension.is_finite()
        && state.declination.is_finite()
        && state.standard_altitude.is_finite()
        && state.declination.abs() <= FRAC_PI_2)
    {
        return Err(Error::NoValue {
            reason: "the body state must be finite and the declination at most pi/2 in magnitude",
        });
    }
    let sidereal = greenwich_apparent_sidereal_time(t_ut1, jd_tt)?;
    let hour_angle = wrap_pi(longitude + sidereal - state.right_ascension);
    let horizontal = equatorial_to_horizontal(hour_angle, state.declination, latitude)?;
    Ok((horizontal.altitude - state.standard_altitude, hour_angle))
}

/// The middle of a sign-change bracket. `rising` keeps a negative value on the left (rise
/// and transit); a set keeps a non-negative value on the left.
fn bisect<F>(mut a: f64, mut b: f64, rising: bool, mut f: F) -> Result<f64, Error>
where
    F: FnMut(f64) -> Result<f64, Error>,
{
    while b - a > MAX_BRACKET {
        let mid = f64::midpoint(a, b);
        if (f(mid)? < 0.0) == rising {
            a = mid;
        } else {
            b = mid;
        }
    }
    Ok(f64::midpoint(a, b))
}

/// Finds when any body rises, crosses the meridian and sets within one day at one place. Use it
/// for a body that has no ready function.
///
/// The first rise, upper transit and set of a body in the UT1 day that starts at
/// `jd_ut1_start`.
///
/// Citation: source: none read (see `spec/riseset.yaml`); locator: missing; read: none.
///
/// Samples `t_i = jd_ut1_start + i / 24` for `i = 0 ..= 24`. At a UT1 time `t` the body
/// function is called with `t + delta_t / 86400` (TT) and must give a [`BodyState`]. The
/// hour angle is
///
/// ```text
/// H = longitude + gast(t, t + delta_t / 86400) - right_ascension
/// ```
///
/// reduced to `(-pi, pi]`, with `gast` the Greenwich apparent sidereal time. `g` is the
/// altitude of that hour angle minus `standard_altitude`. The first sample pair with
/// `g(t_i) < 0 <= g(t_i+1)` is the rise, the first with `g(t_i) >= 0 > g(t_i+1)` is the set,
/// and the first with `H(t_i) < 0 <= H(t_i+1)` and `H(t_i+1) - H(t_i) < pi` is the upper
/// transit. Each bracket `[a, b]` is halved while `b - a > 2^-30` day; the result is the
/// middle `(a + b) / 2`. A missing event is [`None`].
///
/// # Usage
///
/// Use for a body supplied by a callback; use [`crate::sun_rise_set`] for the Sun.
/// `jd_ut1_start` is a finite UT1 Julian day within 365250 days of J2000.0;
/// `delta_t` is finite `TT - UT1` in seconds, with magnitude at most `1e6`.
/// Finite geodetic `latitude` is in `[-pi/2, pi/2]` radians; finite east-positive
/// `longitude` has magnitude at most `2 pi` radians. The callback receives TT,
/// not UT1, and returns finite angles in radians with declination in `[-pi/2, pi/2]`.
/// Keep the full day and its TT conversions inside the model range. Missing events
/// are `None`; two crossings within one hour can be missed.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `"jd_ut1_start"` not finite or more than 365250
/// days from J2000.0; `"delta_t"` not finite or above `1e6` seconds in magnitude;
/// `"latitude"` not finite or outside `[-pi/2, pi/2]`; `"longitude"` not finite or above
/// `2 pi` in magnitude.
///
/// [`Error::NoValue`] when a body state is not finite or its declination is above `pi/2` in
/// magnitude. An error returned by `body` is returned unchanged.
/// The search also propagates [`Error::InvalidInput`] if a sampled UT1 or TT
/// Julian day leaves the model range.
///
/// # Examples
///
/// ```
/// use ricemath_sky::{BodyState, rise_transit_set};
/// let events = rise_transit_set(2_451_545.0, 0.0, 1.0, 0.0, |_| {
///     Ok(BodyState {
///         right_ascension: 0.0,
///         declination: core::f64::consts::FRAC_PI_2,
///         standard_altitude: 0.0,
///     })
/// }).unwrap();
/// // This circumpolar body never crosses the horizon.
/// assert_eq!((events.rise, events.set), (None, None));
/// ```
///
/// # See also
///
/// [`crate::sun_rise_set`] supplies the solar model; [`crate::moon_rise_set`] supplies
/// the lunar model; [`crate::twilight`] searches solar depression crossings.
///
/// Background: [Bisection method](https://en.wikipedia.org/wiki/Bisection_method).
///
/// # References
///
/// Method: `docs/methods/riseset.md#rise_transit_set`. Status: gap: no source named; no derivation yet.
///
/// - This repository (algorithm).
pub fn rise_transit_set<F>(
    jd_ut1_start: f64,
    delta_t: f64,
    latitude: f64,
    longitude: f64,
    body: F,
) -> Result<DayEvents, Error>
where
    F: Fn(f64) -> Result<BodyState, Error>,
{
    check_jd("jd_ut1_start", jd_ut1_start)?;
    check_delta_t("delta_t", delta_t)?;
    check_latitude("latitude", latitude)?;
    if !(longitude.is_finite() && longitude.abs() <= TAU) {
        return Err(invalid(
            "longitude",
            "must be finite and at most 2 pi in magnitude",
        ));
    }
    let mut t0 = jd_ut1_start;
    let (mut g0, mut h0) = place(t0, delta_t, latitude, longitude, &body)?;
    let mut rise = None;
    let mut transit = None;
    let mut set = None;
    for i in 1_u32..=24 {
        let t1 = jd_ut1_start + f64::from(i) / 24.0;
        let (g1, h1) = place(t1, delta_t, latitude, longitude, &body)?;
        if rise.is_none() && g0 < 0.0 && g1 >= 0.0 {
            rise = Some(bisect(t0, t1, true, |t| {
                place(t, delta_t, latitude, longitude, &body).map(|p| p.0)
            })?);
        }
        if set.is_none() && g0 >= 0.0 && g1 < 0.0 {
            set = Some(bisect(t0, t1, false, |t| {
                place(t, delta_t, latitude, longitude, &body).map(|p| p.0)
            })?);
        }
        if transit.is_none() && h0 < 0.0 && h1 >= 0.0 && (h1 - h0) < PI {
            transit = Some(bisect(t0, t1, true, |t| {
                place(t, delta_t, latitude, longitude, &body).map(|p| p.1)
            })?);
        }
        t0 = t1;
        g0 = g1;
        h0 = h1;
    }
    Ok(DayEvents { rise, transit, set })
}

use crate::frames::{eq_hor_d, gmst_d, mean_obliquity_d, nutation_d};
use crate::uncertain::{
    Correlation, Dual, Field, Input, Measured, PropagatedField, Unavailable, UncertainError,
    check_corr, check_std, field, near_limit, output, sigma, split,
};

/// The three events of one day with an uncertainty. An event that does not happen is [`None`];
/// an event that is too near the edge of the day to give a correct standard deviation is
/// unavailable with a reason.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct DayEventsU {
    /// The rise, a UT1 Julian day.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub rise: Option<Field<f64>>,
    /// The upper transit, a UT1 Julian day.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub transit: Option<Field<f64>>,
    /// The set, a UT1 Julian day.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub set: Option<Field<f64>>,
}

/// A body whose apparent state and standard altitude have derivatives.
pub(crate) trait BodyD {
    /// Right ascension, declination and standard altitude at a TT Julian day.
    fn state<const N: usize>(&self, jd_tt: Dual<N>) -> [Dual<N>; 3];
}

/// The residual whose root is the event: the altitude minus the standard altitude, or the
/// hour angle for the transit.
fn residual<const N: usize, B: BodyD>(
    body: &B,
    t: Dual<N>,
    dt: Dual<N>,
    lat: Dual<N>,
    lon: Dual<N>,
    transit: bool,
) -> Dual<N> {
    let tt = t + dt / SECONDS_PER_DAY;
    let [ra, dec, alt0] = body.state(tt);
    let (dpsi, deps) = nutation_d(tt);
    let eps = mean_obliquity_d(tt) + deps;
    let ha = gmst_d(t) + dpsi * eps.cos() + lon - ra;
    if transit {
        ha
    } else {
        eq_hor_d(ha, dec, lat)[1] + -alt0
    }
}

/// The implicit derivative `-f_p / f_t` of an event time with respect to
/// `(jd_ut1_start, delta_t, latitude, longitude)`.
fn event_gradient<B: BodyD>(body: &B, t: f64, p: [f64; 4], transit: bool) -> [f64; 4] {
    let fp = residual::<4, B>(
        body,
        Dual::c(t),
        Dual::var(p[1], 1),
        Dual::var(p[2], 2),
        Dual::var(p[3], 3),
        transit,
    );
    let ft = residual::<1, B>(
        body,
        Dual::var(t, 0),
        Dual::c(p[1]),
        Dual::c(p[2]),
        Dual::c(p[3]),
        transit,
    );
    let slope = ft.g[0];
    if slope == 0.0 || !slope.is_finite() {
        return [f64::NAN; 4];
    }
    [0.0, -fp.g[1] / slope, -fp.g[2] / slope, -fp.g[3] / slope]
}

/// One event: the value, the gradient, and the jump test against the edge of the day.
fn one_event<B: BodyD>(
    body: &B,
    t: f64,
    x: &[f64; 4],
    u: &[f64; 4],
    corr: Option<&Correlation<4>>,
    inputs: &[Input; 4],
    strict: bool,
    transit: bool,
) -> PropagatedField<4> {
    let g = event_gradient(body, t, *x, transit);
    let w = near_limit(x, u, inputs);
    let out = output(t, g, u, corr, inputs, w, strict)?;
    // The first event of the day changes at the edges of the day: each distance to an edge
    // has its own gradient.
    let mut a = g;
    a[0] -= 1.0;
    let mut b = g;
    for v in &mut b {
        *v = -*v;
    }
    b[0] += 1.0;
    let near = |grad: [f64; 4], d: f64| {
        sigma(&grad, u, corr, inputs, false).is_ok_and(|s| s > 0.0 && d < 2.0 * s)
    };
    if near(a, t - x[0]) || near(b, x[0] + 1.0 - t) {
        return Err(Unavailable {
            reason: "the event is within 2 standard deviations of the edge of the day",
        });
    }
    Ok(out)
}

/// The three events with gradients. `plain` runs the plain function after the checks.
pub(crate) fn run_events<B: BodyD>(
    inputs: &[Input; 4],
    m: &[Measured<f64>; 4],
    corr: Option<&Correlation<4>>,
    strict: bool,
    body: &B,
    plain: impl FnOnce([f64; 4]) -> Result<DayEvents, Error>,
) -> Result<[Option<PropagatedField<4>>; 3], UncertainError> {
    let (x, u) = split(m);
    check_std(&u, inputs)?;
    if let Some(c) = corr {
        check_corr(c)?;
    }
    let e = plain(x)?;
    let f = |t: Option<f64>, transit: bool| {
        t.map(|t| one_event(body, t, &x, &u, corr, inputs, strict, transit))
    };
    Ok([f(e.rise, false), f(e.transit, true), f(e.set, false)])
}

/// The `_u` outputs of [`run_events`].
pub(crate) fn events_u(r: [Option<PropagatedField<4>>; 3]) -> DayEventsU {
    let [a, b, c] = r;
    DayEventsU {
        rise: a.map(field),
        transit: b.map(field),
        set: c.map(field),
    }
}

/// The input ranges of the four inputs of a rise and set function.
pub(crate) const EVENT_JD_SPAN: f64 = 365_250.0;

/// The `_u` and `_propagate` forms of a function of the rise and set family.
macro_rules! events_pair {
    ($module:literal, $plain:literal, $u:ident, $p:ident, $body:expr, $plainf:expr
     $(, $ea:ident : $ety:ty = $ex:literal)*) => {
        #[doc = concat!("Uncertain form of [`", $plain, "`]: one [`Measured`] for each real input, in\n",
            "the same order. An event that does not happen is `None`. An event within 2 standard\n",
            "deviations of the edge of the day is unavailable with a reason, because the first\n",
            "event of the day changes there. The values have the bits of the plain result.\n\n")]
        #[doc = concat!("# Usage\n\nGive an exact input as `Measured::exact`. The event times are UT1 Julian days; their standard deviation is in days. The derivative is the implicit derivative of the equation that the event solves.\n\n# Errors\n\nThe error of the plain call, or a bad standard deviation.\n\n")]
        #[doc = concat!("# Examples\n\n```\nuse ricemath_sky::uncertain::Measured;\nlet m = |v| Measured::new(v, 1e-6).unwrap();\nlet r = ricemath_sky::", $module, "::", stringify!($u), "(m(2460310.5), m(69.0), m(0.9), m(0.1)", $(", ", $ex,)* ");\nassert!(r.is_ok());\n```\n\n# See also\n\n[`", $plain, "`]")]
        ///
        /// Citation: source: none (no external source text was read); locator: missing; read: none.
        pub fn $u(
            jd_ut1_start: Measured<f64>,
            delta_t: Measured<f64>,
            latitude: Measured<f64>,
            longitude: Measured<f64>
            $(, $ea: $ety)*
        ) -> Result<$crate::riseset::DayEventsU, UncertainError> {
            let m = [jd_ut1_start, delta_t, latitude, longitude];
            let r = $crate::riseset::run_events(&$crate::riseset::EVENT_IN, &m, None, false, &$body, $plainf)?;
            Ok($crate::riseset::events_u(r))
        }

        #[doc = concat!("The `_propagate` form of [`", $plain, "`]: arrays of values and standard\n",
            "deviations, an optional correlation matrix, and the full gradient of each event time with\n",
            "respect to `jd_ut1_start`, `delta_t`, `latitude` and `longitude`. The gradient with respect\n",
            "to `jd_ut1_start` is 0 (it only selects the day).\n\n")]
        #[doc = concat!("# Usage\n\nPass the values, the standard deviations and, if inputs are linked, a matrix.\n\n# Errors\n\nThe error of the plain call, a bad standard deviation or correlation matrix.\n\n")]
        #[doc = concat!("# Examples\n\n```\nlet r = ricemath_sky::", $module, "::", stringify!($p), "([2460310.5, 69.0, 0.9, 0.1], [1e-6; 4], None", $(", ", $ex,)* ");\nassert!(r.is_ok());\n```\n\n# See also\n\n[`", $plain, "`], [`", stringify!($u), "`]")]
        ///
        /// Citation: source: none (no external source text was read); locator: missing; read: none.
        pub fn $p(
            x: [f64; 4],
            u: [f64; 4],
            corr: Option<&Correlation<4>>
            $(, $ea: $ety)*
        ) -> Result<[Option<PropagatedField<4>>; 3], UncertainError> {
            let m = $crate::uncertain::join(&x, &u, &$crate::riseset::EVENT_IN)?;
            $crate::riseset::run_events(&$crate::riseset::EVENT_IN, &m, corr, true, &$body, $plainf)
        }
    };
}
pub(crate) use events_pair;

/// The four inputs of a rise and set function.
pub(crate) const EVENT_IN: [Input; 4] = [
    crate::uncertain::input!("jd_ut1_start", J2000 - EVENT_JD_SPAN, J2000 + EVENT_JD_SPAN),
    crate::uncertain::input!("delta_t", -1e6, 1e6),
    crate::uncertain::input!("latitude", -FRAC_PI_2, FRAC_PI_2),
    crate::uncertain::input!("longitude", -TAU, TAU),
];

#[rustfmt::skip]
#[path = "generated/riseset.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod mutation_tests {
    use super::{BodyState, MAX_BRACKET, bisect, place, wrap_pi};
    use crate::Error;
    use core::f64::consts::{FRAC_PI_2, PI};

    #[test]
    fn antipode_is_positive_pi() {
        // Given either antipode, reduction chooses the documented positive endpoint.
        for angle in [PI, -PI] {
            assert_eq!(wrap_pi(angle).to_bits(), PI.to_bits());
        }
    }

    #[test]
    fn exact_bracket_tolerance_needs_no_evaluation() {
        let mut calls = 0;
        let result = bisect(0.0, MAX_BRACKET, true, |_| {
            calls += 1;
            Ok(0.0)
        });
        assert_eq!(result, Ok(MAX_BRACKET / 2.0));
        assert_eq!(calls, 0);
    }

    #[test]
    fn exact_root_stays_on_nonnegative_side() {
        for rising in [true, false] {
            let mut calls = 0;
            let result = bisect(0.0, 2.0 * MAX_BRACKET, rising, |_| {
                calls += 1;
                assert_eq!(calls, 1, "this bracket needs exactly one evaluation");
                Ok(0.0)
            });
            let expected = if rising { 0.5 } else { 1.5 } * MAX_BRACKET;
            assert_eq!(result, Ok(expected));
            assert_eq!(calls, 1);
        }
    }

    #[test]
    fn each_invalid_body_field_is_rejected() {
        let valid = BodyState {
            right_ascension: 0.0,
            declination: 0.0,
            standard_altitude: 0.0,
        };
        let states = [
            BodyState {
                right_ascension: f64::NAN,
                ..valid
            },
            BodyState {
                declination: f64::NAN,
                ..valid
            },
            BodyState {
                standard_altitude: f64::NAN,
                ..valid
            },
            BodyState {
                declination: FRAC_PI_2 + 0.1,
                ..valid
            },
        ];
        for state in states {
            assert!(matches!(
                place(2_451_545.0, 0.0, 0.0, 0.0, &|_| Ok(state)),
                Err(Error::NoValue { .. })
            ));
        }
    }
}
