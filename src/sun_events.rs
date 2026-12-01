//! Sunrise, solar transit and sunset, and civil, nautical and astronomical twilight.
//!
//! Both searches call [`crate::riseset::rise_transit_set`] with the apparent place of the Sun
//! from [`crate::sun::sun_position`]. Sunrise uses [`crate::constants::SUN_RISE_SET_ALTITUDE`]
//! (`-50` arcminutes). Twilight uses a depression of 6, 12 or 18 degrees. For twilight,
//! `rise` is dawn and `set` is dusk.

use core::f64::consts::PI;

use crate::constants::SUN_RISE_SET_ALTITUDE;
use crate::error::Error;
use crate::riseset::{BodyState, DayEvents, rise_transit_set};
use crate::sun::sun_position;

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
