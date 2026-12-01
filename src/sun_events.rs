//! Sunrise, solar transit and sunset, and civil, nautical and astronomical twilight.
//!
//! Both searches call [`crate::riseset::rise_transit_set`] with the apparent place of the Sun
//! from [`crate::sun::sun_position`]. Sunrise uses [`crate::constants::SUN_RISE_SET_ALTITUDE`]
//! (`-50` arcminutes). Twilight uses a depression of 6, 12 or 18 degrees. For twilight,
//! `rise` is dawn and `set` is dusk.

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use crate::constants::SUN_RISE_SET_ALTITUDE;
use crate::error::{Error, check_finite, check_jd, invalid};
use crate::math::wrap_tau;
use crate::riseset::{BodyState, DayEvents, rise_transit_set};
use crate::sun::sun_position;
use crate::time::julian_day;

/// The kind of twilight: the depression of the centre of the Sun below the horizon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Twilight {
    /// 6 degrees.
    Civil,
    /// 12 degrees.
    Nautical,
    /// 18 degrees.
    Astronomical,
}

/// The apparent right ascension and declination of the Sun, and the altitude of the event.
fn sun_body(jd_tt: f64, standard_altitude: f64) -> Result<BodyState, Error> {
    let sun = sun_position(jd_tt)?;
    Ok(BodyState {
        right_ascension: sun.right_ascension,
        declination: sun.declination,
        standard_altitude,
    })
}

/// Sunrise, upper transit and sunset in the UT1 day that starts at `jd_ut1_start`.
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
/// # Example
///
/// ```
/// use ricemath_sky::sun_events::sun_rise_set;
/// use ricemath_sky::time::julian_day;
/// let start = julian_day(2024, 12, 21.0).unwrap();
/// let latitude = 78.2 * core::f64::consts::PI / 180.0;
/// let events = sun_rise_set(start, 0.0, latitude, 0.0).unwrap();
/// // Polar night at 78.2 N: no sunrise and no sunset (both exactly `None`).
/// assert!(events.rise.is_none() && events.set.is_none());
/// ```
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

/// Dawn, solar noon and dusk of one twilight in the UT1 day that starts at `jd_ut1_start`.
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
/// # Example
///
/// ```
/// use ricemath_sky::sun_events::{Twilight, twilight};
/// use ricemath_sky::time::julian_day;
/// let start = julian_day(2024, 3, 20.0).unwrap();
/// let events = twilight(start, 0.0, 0.0, 0.0, Twilight::Civil).unwrap();
/// let dawn = events.rise.unwrap();
/// let dusk = events.set.unwrap();
/// // Equator, 2024 March 20: civil dawn and dusk are between 12 h and 14 h apart.
/// let hours = (dusk - dawn) * 24.0;
/// assert!(hours > 12.0 && hours < 14.0);
/// ```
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

/// Finds the first TT instant after `jd_tt` at the given apparent solar longitude.
///
/// Finite `longitude` is reduced to `[0, 2 pi)`. Samples one day apart, at most
/// 370 times, bracket a negative to nonnegative residual crossing with a jump
/// below one radian. Bisection reduces the bracket to `2^-30` day and returns
/// its midpoint. The start and every sample must lie within the model range.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for `"jd_tt"` unless finite and within
/// 365250 days of J2000.0, then for `"longitude"` unless finite. A sampled
/// date outside that range also returns `InvalidInput` for `"jd_tt"`.
/// Returns [`Error::NoConvergence`] if no crossing is bracketed in 370 steps.
/// Errors from [`sun_position`] propagate unchanged.
///
/// # Examples
///
/// ```
/// use ricemath_sky::sun_events::next_solar_longitude;
/// let start = 2_451_545.0;
/// let march = next_solar_longitude(start, 0.0).unwrap();
/// assert!(march > start && march < start + 370.0);
/// ```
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

/// Returns a seasonal event as a TT Julian day in a proleptic Gregorian year.
///
/// `k` selects March equinox (0), June solstice (1), September equinox (2),
/// or December solstice (3). Searches from day 1 of month `3 + 3 k`, treating
/// that calendar Julian day as TT, for apparent solar longitude `k pi / 2`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for `"year"` outside `-9999..=9999`, then
/// `"k"` above 3. Calendar and search errors propagate unchanged, including
/// `InvalidInput` for `"jd_tt"` when the search leaves the model range.
///
/// # Examples
///
/// ```
/// use ricemath_sky::sun_events::equinox_solstice;
/// let march = equinox_solstice(2024, 0).unwrap();
/// let june = equinox_solstice(2024, 1).unwrap();
/// assert!(june > march);
/// ```
pub fn equinox_solstice(year: i32, k: u32) -> Result<f64, Error> {
    if !(-9999..=9999).contains(&year) {
        return Err(invalid("year", "must be in -9999 ..= 9999"));
    }
    if k > 3 {
        return Err(invalid("k", "must be in 0 ..= 3"));
    }
    next_solar_longitude(julian_day(year, 3 + 3 * k, 1.0)?, f64::from(k) * FRAC_PI_2)
}
