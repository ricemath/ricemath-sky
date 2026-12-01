//! Moonrise, lunar transit and moonset.
//!
//! The search is [`crate::riseset::rise_transit_set`] with the apparent right ascension and
//! declination of [`crate::moon::moon_position`]. The standard altitude is
//! `0.7275 parallax - 0.5667 degree`, with the parallax of the same position, so it changes
//! with the distance of the Moon. The Moon rises about 50 minutes later each day: some days
//! have no moonrise or no moonset ([`None`]).

use core::f64::consts::PI;

use crate::error::Error;
use crate::moon::moon_position;
use crate::riseset::{BodyState, DayEvents, rise_transit_set};

/// The apparent right ascension and declination of the Moon, and the altitude of the event.
fn moon_body(jd_tt: f64) -> Result<BodyState, Error> {
    let moon = moon_position(jd_tt)?;
    Ok(BodyState {
        right_ascension: moon.right_ascension,
        declination: moon.declination,
        standard_altitude: 0.7275 * moon.parallax - 0.5667 * (PI / 180.0),
    })
}

/// Moonrise, lunar upper transit and moonset in the UT1 day that starts at `jd_ut1_start`.
///
/// [`crate::riseset::rise_transit_set`] is called with the apparent Moon:
///
/// ```text
/// moon = moon_position(t + delta_t / 86400)
/// (right ascension, declination) = (moon.right_ascension, moon.declination)
/// standard altitude = 0.7275 moon.parallax - 0.5667 pi / 180
/// ```
///
/// `rise` is the moonrise, `transit` the upper transit and `set` the moonset, each the first
/// one in the day and each a UT1 Julian day. An event that does not happen in the day is
/// [`None`]. The three events are not always of one pass above the horizon: `set` is before
/// `rise` when the Moon is already up at the start of the day. The day is 25 hourly samples,
/// and each bracket is halved to `2^-30` day; the result is the middle of the last bracket.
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
/// [`Error::NoValue`] when the Moon state is not finite or its declination is above `pi/2` in
/// magnitude. An error from [`crate::moon::moon_position`] is returned unchanged: a start
/// near the end of the date range can give `"jd_tt"`.
///
/// # Example
///
/// ```
/// use ricemath_sky::moon_events::moon_rise_set;
/// use ricemath_sky::time::julian_day;
/// let start = julian_day(2024, 1, 1.0).unwrap();
/// let latitude = 51.48 * core::f64::consts::PI / 180.0;
/// let events = moon_rise_set(start, 69.0, latitude, 0.0).unwrap();
/// // Greenwich, 2024 January 1: the upper transit is between 2 h and 6 h UT1.
/// let hours = (events.transit.unwrap() - start) * 24.0;
/// assert!(hours > 2.0 && hours < 6.0);
/// ```
pub fn moon_rise_set(
    jd_ut1_start: f64,
    delta_t: f64,
    latitude: f64,
    longitude: f64,
) -> Result<DayEvents, Error> {
    rise_transit_set(jd_ut1_start, delta_t, latitude, longitude, moon_body)
}
