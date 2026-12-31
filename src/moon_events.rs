//! Moonrise, lunar transit and moonset.
//!
//! Citation: source: none (no external source text was read); locator: missing; read: none.
//!
//! The search is [`crate::riseset::rise_transit_set`] with the apparent right ascension and
//! declination of [`crate::moon::moon_position`]. The standard altitude is
//! `0.7275 parallax - 0.5667 degree`, with the parallax of the same position, so it changes
//! with the distance of the Moon. The Moon rises about 50 minutes later each day: some days
//! have no moonrise or no moonset ([`None`]).

use core::f64::consts::PI;

use crate::error::Error;
use crate::moon::{moon_position, moon_position_d};
use crate::riseset::{BodyD, events_pair};
use crate::riseset::{BodyState, DayEvents, rise_transit_set};
use crate::uncertain::{Correlation, Dual, Measured, PropagatedField, UncertainError};

/// The apparent right ascension and declination of the Moon, and the altitude of the event.
fn moon_body(jd_tt: f64) -> Result<BodyState, Error> {
    let moon = moon_position(jd_tt)?;
    Ok(BodyState {
        right_ascension: moon.right_ascension,
        declination: moon.declination,
        standard_altitude: 0.7275 * moon.parallax - 0.5667 * (PI / 180.0),
    })
}

/// Finds when the Moon rises, crosses the meridian and sets on a day at a place. Some days have
/// no moonrise or no moonset.
///
/// Moonrise, lunar upper transit and moonset in the UT1 day that starts at `jd_ut1_start`.
///
/// Citation: source: none read (see `spec/moon_events.yaml`); locator: missing; read: none.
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
/// # Usage
///
/// Use this for the first lunar rise, upper transit and set in one UT1 day;
/// use [`crate::rise_transit_set`] for a custom body or event altitude.
/// `jd_ut1_start` is finite UT1 within 365250 days of J2000.0; sampled UT1 and TT
/// must also stay in range. `delta_t` is finite `TT - UT1` seconds, `|delta_t| <= 1e6`.
/// Geodetic `latitude` is finite radians in `[-pi/2, pi/2]`; east-positive
/// `longitude` is finite radians with magnitude at most `2 pi`.
/// Keep Julian days in `f64`. A missing event is `None`; two crossings within
/// an hour can be missed, and set may precede rise in the selected day.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `"jd_ut1_start"` not finite or more than 365250
/// days from J2000.0; `"delta_t"` not finite or above `1e6` seconds in magnitude;
/// `"latitude"` not finite or outside `[-pi/2, pi/2]`; `"longitude"` not finite or above
/// `2 pi` in magnitude.
///
/// [`Error::NoValue`] when the Moon state is not finite or its declination is above `pi/2` in
/// magnitude. A sampled time outside the model range returns [`Error::InvalidInput`]
/// with `"jd_tt"` (TT position) or `"jd_ut1"` (UT1 sidereal time).
/// Errors from [`crate::moon::moon_position`] propagate unchanged.
///
/// # Examples
///
/// ```
/// use ricemath_sky::moon_rise_set;
/// use ricemath_sky::julian_day;
/// let start = julian_day(2024, 1, 1.0).unwrap();
/// let latitude = 51.48 * core::f64::consts::PI / 180.0;
/// let events = moon_rise_set(start, 69.0, latitude, 0.0).unwrap();
/// // Greenwich, 2024 January 1: the upper transit is between 2 h and 6 h UT1.
/// let hours = (events.transit.unwrap() - start) * 24.0;
/// assert!(hours > 2.0 && hours < 6.0);
/// ```
///
/// # See also
///
/// [`crate::moon_position`] gives the instantaneous geocentric lunar position;
/// [`crate::rise_transit_set`] accepts a custom body and horizon definition;
/// [`crate::sun_rise_set`] searches for solar events.
///
/// Background: [Moonrise and moonset](https://en.wikipedia.org/wiki/Moonrise_and_moonset).
///
/// # References
///
/// Method: `docs/methods/moon_events.md#moon_rise_set`. Status: gap: the only named source (Meeus) was not read.
///
/// - Meeus, J. (edition not given in the spec), Astronomical Algorithms; not read: no one has read this work yet; locator: missing; read: none.
pub fn moon_rise_set(
    jd_ut1_start: f64,
    delta_t: f64,
    latitude: f64,
    longitude: f64,
) -> Result<DayEvents, Error> {
    rise_transit_set(jd_ut1_start, delta_t, latitude, longitude, moon_body)
}

/// The Moon with derivatives, for the uncertain forms.
struct MoonBody;

impl BodyD for MoonBody {
    fn state<const N: usize>(&self, jd_tt: Dual<N>) -> [Dual<N>; 3] {
        let m = moon_position_d(jd_tt);
        [m[5], m[6], m[3] * 0.7275 + -(0.5667 * (PI / 180.0))]
    }
}

events_pair!(
    "moon_events",
    "moon_rise_set",
    moon_rise_set_u,
    moon_rise_set_propagate,
    MoonBody,
    |x: [f64; 4]| moon_rise_set(x[0], x[1], x[2], x[3])
);

#[rustfmt::skip]
#[path = "generated/moon_events.rs"]
mod forms;
pub use forms::*;
