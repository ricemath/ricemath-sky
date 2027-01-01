//! Sunrise, solar transit and sunset, and civil, nautical and astronomical twilight.
//!
//! Citation: source: none (no external source text was read); locator: missing; read: none.
//!
//! Both searches call [`crate::riseset::rise_transit_set`] with the apparent place of the Sun
//! from [`crate::sun::sun_position`]. Sunrise uses [`crate::constants::SUN_RISE_SET_ALTITUDE`]
//! (`-50` arcminutes). Twilight uses a depression of 6, 12 or 18 degrees. For twilight,
//! `rise` is dawn and `set` is dusk.

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use crate::constants::SUN_RISE_SET_ALTITUDE;
use crate::constants::{J2000, JD_SPAN};
use crate::error::{Error, check_finite, check_jd, invalid};
use crate::math::wrap_tau;
use crate::riseset::{BodyD, events_pair};
use crate::riseset::{BodyState, DayEvents, rise_transit_set};
use crate::sun::{sun_position, sun_position_d};
use crate::time::julian_day;
use crate::uncertain::{
    Correlation, Dual, Input, Measured, Propagated, PropagatedField, Unavailable, Uncertain,
    UncertainError, check_corr, check_std, input, join, near_limit, output, sigma, split,
};

/// The kind of twilight: the depression of the centre of the Sun below the horizon.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Twilight {
    /// 6 degrees.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    Civil,
    /// 12 degrees.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    Nautical,
    /// 18 degrees.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    Astronomical,
}

/// The Sun with derivatives and a fixed standard altitude, for the uncertain forms.
struct SunBody(f64);

impl BodyD for SunBody {
    fn state<const N: usize>(&self, jd_tt: Dual<N>) -> [Dual<N>; 3] {
        let m = sun_position_d(jd_tt);
        [m[3], m[4], Dual::c(self.0)]
    }
}

/// The standard altitude of a kind of twilight, radians.
fn twilight_altitude(kind: Twilight) -> f64 {
    let degrees = match kind {
        Twilight::Civil => -6.0,
        Twilight::Nautical => -12.0,
        Twilight::Astronomical => -18.0,
    };
    degrees * (PI / 180.0)
}

events_pair!(
    "sun_events",
    "sun_rise_set",
    sun_rise_set_u,
    sun_rise_set_propagate,
    SunBody(SUN_RISE_SET_ALTITUDE),
    |x: [f64; 4]| sun_rise_set(x[0], x[1], x[2], x[3])
);

events_pair!(
    "sun_events",
    "twilight",
    twilight_u,
    twilight_propagate,
    SunBody(twilight_altitude(kind)),
    |x: [f64; 4]| twilight(x[0], x[1], x[2], x[3], kind),
    kind: Twilight = "ricemath_sky::sun_events::Twilight::Civil"
);

/// The apparent right ascension and declination of the Sun, and the altitude of the event.
fn sun_body(jd_tt: f64, standard_altitude: f64) -> Result<BodyState, Error> {
    let sun = sun_position(jd_tt)?;
    Ok(BodyState {
        right_ascension: sun.right_ascension,
        declination: sun.declination,
        standard_altitude,
    })
}

/// Finds when the Sun rises, crosses the meridian and sets on a day at a place. Use it for
/// sunrise and sunset times.
///
/// Sunrise, upper transit and sunset in the UT1 day that starts at `jd_ut1_start`.
///
/// Citation: source: none read (see `spec/sun_events.yaml`); locator: missing; read: none.
///
/// [`crate::riseset::rise_transit_set`] is called with the apparent Sun:
///
/// ```text
/// (right ascension, declination) = sun_position(t + delta_t / 86400)
/// standard altitude = -50 arcminutes
/// ```
///
/// `rise` is the sunrise, `transit` the solar noon and `set` the sunset. A polar day or a
/// polar night leaves the missing event as [`None`]. The day is 25 hourly samples, and each
/// bracket is halved to `2^-30` day; the result is the middle of the last bracket.
///
/// `jd_ut1_start` is a UT1 Julian day within 365250 days of J2000.0. `delta_t` is `TT - UT1`
/// in seconds and at most `1e6` in magnitude. `latitude` is geodetic and in `[-pi/2, pi/2]`.
/// `longitude` is east-positive and at most `2 pi` in magnitude.
///
/// # Usage
///
/// Use for sunrise, solar noon and sunset at the standard altitude of -50 arcminutes;
/// use [`twilight`] for the Sun's crossings of twilight depressions.
/// `jd_ut1_start` is a finite UT1 Julian day within 365250 days of J2000.0;
/// finite `delta_t` is `TT - UT1` in seconds, with magnitude at most `1e6`.
/// Finite geodetic `latitude` is in `[-pi/2, pi/2]` radians; finite east-positive
/// `longitude` has magnitude at most `2 pi` radians. Do not pass degrees.
/// Keep the full day and its TT conversions inside the model range.
/// Polar day or night can give `None` for rise and set; this is not an error.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `"jd_ut1_start"` not finite or more than 365250
/// days from J2000.0; `"delta_t"` not finite or above `1e6` seconds in magnitude;
/// `"latitude"` not finite or outside `[-pi/2, pi/2]`; `"longitude"` not finite or above
/// `2 pi` in magnitude.
///
/// [`Error::NoValue`] when the Sun state is not finite or its declination is above `pi/2` in
/// magnitude. An error from [`crate::sun::sun_position`] is returned unchanged.
///
/// The search also propagates [`Error::InvalidInput`] if a sampled UT1 or TT
/// Julian day leaves the model range, including TT passed to the body model.
///
/// # Examples
///
/// ```
/// use ricemath_sky::sun_rise_set;
/// use ricemath_sky::julian_day;
/// let start = julian_day(2024, 12, 21.0).unwrap();
/// let latitude = 78.2 * core::f64::consts::PI / 180.0;
/// let events = sun_rise_set(start, 0.0, latitude, 0.0).unwrap();
/// // Polar night at 78.2 N: no sunrise and no sunset (both exactly `None`).
/// assert!(events.rise.is_none() && events.set.is_none());
/// ```
///
/// # See also
///
/// [`twilight`] finds dawn and dusk; [`crate::sun_position`] gives instantaneous
/// coordinates; [`crate::rise_transit_set`] accepts a custom body callback.
///
/// Background: [Sunrise](https://en.wikipedia.org/wiki/Sunrise).
///
/// # References
///
/// Method: `docs/methods/sun_events.md#sun_rise_set`. Status: gap: the only named source (Meeus) was not read.
///
/// - Meeus, J. (edition not given in the spec), Astronomical Algorithms; not read: no one has read this work yet; locator: missing; read: none.
pub fn sun_rise_set(
    jd_ut1_start: f64,
    delta_t: f64,
    latitude: f64,
    longitude: f64,
) -> Result<DayEvents, Error> {
    rise_transit_set(jd_ut1_start, delta_t, latitude, longitude, |jd_tt| {
        sun_body(jd_tt, SUN_RISE_SET_ALTITUDE)
    })
}

/// Finds when the sky gets light (dawn) and dark (dusk) on a day at a place, for civil, nautical
/// or astronomical twilight.
///
/// Dawn, solar noon and dusk of one twilight in the UT1 day that starts at `jd_ut1_start`.
///
/// Citation: source: none read (see `spec/sun_events.yaml`); locator: missing; read: none.
///
/// [`crate::riseset::rise_transit_set`] is called with the apparent Sun. The standard
/// altitude is the depression of [`Twilight`], in degrees times `pi / 180`: `-6` (civil),
/// `-12` (nautical) or `-18` (astronomical). `rise` is the morning crossing (dawn), `set`
/// the evening crossing (dusk) and `transit` the solar noon. When the Sun stays above or
/// below that depression, the missing event is [`None`].
///
/// `jd_ut1_start` is a UT1 Julian day within 365250 days of J2000.0. `delta_t` is `TT - UT1`
/// in seconds and at most `1e6` in magnitude. `latitude` is geodetic and in `[-pi/2, pi/2]`.
/// `longitude` is east-positive and at most `2 pi` in magnitude. `kind` selects the
/// depression.
///
/// # Usage
///
/// Use for dawn, solar noon and dusk at the depression selected by `kind`:
/// civil (-6 degrees), nautical (-12 degrees) or astronomical (-18 degrees).
/// Use [`sun_rise_set`] for sunrise and sunset instead.
/// `jd_ut1_start` is a finite UT1 Julian day within 365250 days of J2000.0;
/// finite `delta_t` is `TT - UT1` in seconds, with magnitude at most `1e6`.
/// Finite geodetic `latitude` is in `[-pi/2, pi/2]` radians; finite east-positive
/// `longitude` has magnitude at most `2 pi` radians. Do not pass degrees.
/// Keep all samples in range; absent crossings give `None`, not an error.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `"jd_ut1_start"` not finite or more than 365250
/// days from J2000.0; `"delta_t"` not finite or above `1e6` seconds in magnitude;
/// `"latitude"` not finite or outside `[-pi/2, pi/2]`; `"longitude"` not finite or above
/// `2 pi` in magnitude.
///
/// [`Error::NoValue`] when the Sun state is not finite or its declination is above `pi/2` in
/// magnitude. An error from [`crate::sun::sun_position`] is returned unchanged.
///
/// The search also propagates [`Error::InvalidInput`] if a sampled UT1 or TT
/// Julian day leaves the model range, including TT passed to the body model.
///
/// # Examples
///
/// ```
/// use ricemath_sky::{Twilight, julian_day, twilight};
/// let start = julian_day(2024, 3, 20.0).unwrap();
/// let events = twilight(start, 0.0, 0.0, 0.0, Twilight::Civil).unwrap();
/// assert!(events.rise.unwrap() < events.transit.unwrap());
/// assert!(events.transit.unwrap() < events.set.unwrap());
/// ```
///
/// # See also
///
/// [`sun_rise_set`] uses the sunrise altitude; [`crate::sun_position`] gives
/// instantaneous coordinates; [`crate::rise_transit_set`] accepts a custom body.
///
/// Background: [Twilight](https://en.wikipedia.org/wiki/Twilight).
///
/// # References
///
/// Method: `docs/methods/sun_events.md#twilight`. Status: gap: no source named; no derivation yet.
///
/// - This repository (algorithm).
pub fn twilight(
    jd_ut1_start: f64,
    delta_t: f64,
    latitude: f64,
    longitude: f64,
    kind: Twilight,
) -> Result<DayEvents, Error> {
    let degrees = match kind {
        Twilight::Civil => -6.0,
        Twilight::Nautical => -12.0,
        Twilight::Astronomical => -18.0,
    };
    let standard_altitude = degrees * (PI / 180.0);
    rise_transit_set(jd_ut1_start, delta_t, latitude, longitude, move |jd_tt| {
        sun_body(jd_tt, standard_altitude)
    })
}

/// The apparent solar longitude residual, reduced to `(-pi, pi]`.
fn solar_residual(jd_tt: f64, target: f64) -> Result<f64, Error> {
    let r = wrap_tau(sun_position(jd_tt)?.apparent_longitude - target);
    Ok(if r > PI { r - TAU } else { r })
}

/// Finds the first subsequent TT crossing of `longitude`, reduced to `[0, 2 pi)`.
/// Daily samples (at most 370) bracket the wrapped residual; bisection stops at `2^-30` day.
///
/// Citation: source: none read (see `spec/seasons.yaml`); locator: missing; read: none.
///
/// # Usage
///
/// Pass a finite TT Julian day within 365250 days of J2000.0 and a finite longitude
/// in radians. Longitudes wrap by full turns. An exact starting crossing is skipped;
/// the returned crossing is strictly later. Keep the search within the model range.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `jd_tt`, then nonfinite `longitude`,
/// or a sample outside the model range. Returns [`Error::NoConvergence`] without a bracket.
///
/// # Examples
/// ```
/// assert!(ricemath_sky::sun_events::next_solar_longitude(2451545.0, 0.0).unwrap() > 2451545.0);
/// ```
///
/// # See also
///
/// [`equinox_solstice`] selects seasonal longitudes; [`crate::sun::sun_position`]
/// gives the apparent solar longitude at a TT instant.
///
/// # References
///
/// Method: `docs/methods/sun_events.md#next_solar_longitude`. Status: gap: no source named; no derivation yet.
///
/// - This repository (algorithm).
pub fn next_solar_longitude(jd_tt: f64, longitude: f64) -> Result<f64, Error> {
    check_jd("jd_tt", jd_tt)?;
    check_finite("longitude", longitude)?;
    let target = wrap_tau(longitude);
    let mut a = jd_tt;
    let mut ra = solar_residual(a, target)?;
    for _ in 0..370 {
        let mut b = a + 1.0;
        let rb = solar_residual(b, target)?;
        if ra < 0.0 && rb >= 0.0 && rb - ra < 1.0 {
            while b - a > 1.0 / 1_073_741_824.0 {
                let mid = a.midpoint(b);
                if solar_residual(mid, target)? < 0.0 {
                    a = mid;
                } else {
                    b = mid;
                }
            }
            return Ok(a.midpoint(b));
        }
        a = b;
        ra = rb;
    }
    Err(Error::NoConvergence {
        reason: "no solar longitude crossing bracketed in 370 days",
    })
}

/// Returns March, June, September or December's seasonal TT event (`k = 0..=3`).
/// Searches from day 1 of month `3 + 3 k` for apparent longitude `k pi / 2`.
///
/// Citation: source: none read (see `spec/seasons.yaml`); locator: missing; read: none.
///
/// # Usage
///
/// Use a proleptic Gregorian `year` and `k`: 0 for the March equinox, 1 for the June
/// solstice, 2 for the September equinox or 3 for the December solstice.
/// The calendar accepts years -9999 to 9999; the search must stay within the solar
/// model range of 365250 days from J2000.0. The result is a TT Julian day.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `year`, then `k > 3`.
/// Calendar and solar search errors propagate, including dates outside the model range.
///
/// # Examples
/// ```
/// assert!(ricemath_sky::sun_events::equinox_solstice(2024, 0).is_ok());
/// ```
///
/// # See also
///
/// [`next_solar_longitude`] accepts any target longitude; [`crate::time::julian_day`]
/// converts a proleptic Gregorian calendar date to a Julian day.
///
/// # References
///
/// Method: `docs/methods/sun_events.md#equinox_solstice`. Status: gap: no source named; no derivation yet.
///
/// - This repository (algorithm).
pub fn equinox_solstice(year: i32, k: u32) -> Result<f64, Error> {
    if !(-9999..=9999).contains(&year) {
        return Err(invalid("year", "must be in -9999 ..= 9999"));
    }
    if k > 3 {
        return Err(invalid("k", "must be in 0 ..= 3"));
    }
    next_solar_longitude(julian_day(year, 3 + 3 * k, 1.0)?, f64::from(k) * FRAC_PI_2)
}

const SOLAR_LONGITUDE_IN: [Input; 2] = [
    input!("jd_tt", J2000 - JD_SPAN, J2000 + JD_SPAN),
    input!("longitude", f64::NEG_INFINITY, f64::INFINITY),
];

fn run_next_solar_longitude(
    m: &[Measured<f64>; 2],
    corr: Option<&Correlation<2>>,
    strict: bool,
) -> Result<Propagated<f64, 2>, UncertainError> {
    let (x, u) = split(m);
    check_std(&u, &SOLAR_LONGITUDE_IN)?;
    if let Some(c) = corr {
        check_corr(c)?;
    }
    let t = next_solar_longitude(x[0], x[1])?;
    // The root of L(t) - target: dt/d(longitude) = 1 / L'(t). The start day only selects the
    // crossing, so its derivative is 0.
    let slope = sun_position_d(Dual::<1>::var(t, 0))[1].g[0];
    let g = if slope > 0.0 && slope.is_finite() {
        [0.0, 1.0 / slope]
    } else {
        [f64::NAN; 2]
    };
    let w = near_limit(&x, &u, &SOLAR_LONGITUDE_IN);
    let out = output(t, g, &u, corr, &SOLAR_LONGITUDE_IN, w, strict)
        .map_err(UncertainError::Unavailable)?;
    // The next crossing is the one a year later when the start passes the crossing.
    let d = [g[0] - 1.0, g[1]];
    if sigma(&d, &u, corr, &SOLAR_LONGITUDE_IN, false).is_ok_and(|s| s > 0.0 && t - x[0] < 2.0 * s)
    {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the crossing is within 2 standard deviations of the start day",
        }));
    }
    Ok(out)
}

/// Uncertain form of [`next_solar_longitude`]: one [`Measured`] TT Julian day and one
/// [`Measured`] longitude. The value has the bits of the plain result. The derivative with
/// respect to the longitude is the implicit derivative `1 / L'` of the equation that the
/// search solves; the derivative with respect to the start day is 0. When the crossing is
/// within 2 standard deviations of the start day, the next crossing is a year later and the
/// result is an error (unavailable).
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
///
/// # Usage
///
/// Give an exact input as `Measured::exact`. Longitude is in radians, time in days.
///
/// # Errors
///
/// The error of the plain call, a bad standard deviation, or `Unavailable` near the start.
///
/// # Examples
///
/// ```
/// use ricemath_sky::sun_events::next_solar_longitude_u;
/// use ricemath_sky::uncertain::Measured;
/// let r = next_solar_longitude_u(
///     Measured::exact(2_451_545.0),
///     Measured::new(1.0, 1e-6).unwrap(),
/// );
/// assert!(r.is_ok());
/// ```
///
/// # See also
///
/// [`next_solar_longitude`]
///
/// # References
///
/// Same as [`next_solar_longitude`]: see its references. Status: gap: same as `next_solar_longitude`, which is a gap.
pub fn next_solar_longitude_u(
    jd_tt: Measured<f64>,
    longitude: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    run_next_solar_longitude(&[jd_tt, longitude], None, false).map(|p| p.output)
}

/// The `_propagate` form of [`next_solar_longitude`]: arrays of value and standard deviation,
/// an optional correlation matrix, and the full gradient (with respect to `jd_tt` and
/// `longitude`).
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
///
/// # Usage
///
/// Pass the values, the standard deviations and, if inputs are linked, a matrix.
///
/// # Errors
///
/// The error of the plain call, a bad standard deviation or correlation matrix.
///
/// # Examples
///
/// ```
/// let r = ricemath_sky::sun_events::next_solar_longitude_propagate(
///     [2_451_545.0, 1.0],
///     [0.0, 1e-6],
///     None,
/// );
/// assert!(r.is_ok());
/// ```
///
/// # See also
///
/// [`next_solar_longitude`], [`next_solar_longitude_u`]
///
/// # References
///
/// Same as [`next_solar_longitude`]: see its references. Status: gap: same as `next_solar_longitude`, which is a gap.
pub fn next_solar_longitude_propagate(
    x: [f64; 2],
    u: [f64; 2],
    corr: Option<&Correlation<2>>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    let m = join(&x, &u, &SOLAR_LONGITUDE_IN)?;
    run_next_solar_longitude(&m, corr, true)
}

#[rustfmt::skip]
#[path = "generated/sun_events.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod mutation_tests {
    use core::f64::consts::PI;

    #[test]
    fn solar_antipode_has_positive_residual() -> Result<(), crate::Error> {
        let jd = 2_451_545.0;
        let longitude = crate::sun::sun_position(jd)?.apparent_longitude;
        let residual = super::solar_residual(jd, longitude - PI)?;
        assert_eq!(residual.to_bits(), PI.to_bits());
        Ok(())
    }
}
