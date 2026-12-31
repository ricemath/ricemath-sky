//! The whole sun-times task in one call: sunrise, solar noon, sunset, the three twilights and
//! the length of the day, as one record.
//!
//! Citation: source: none (no external source text was read); locator: missing; read: none.
//!
//! The function calls [`crate::sun_events::sun_rise_set`] and [`crate::sun_events::twilight`]
//! and writes no formula a second time. Angles here are in degrees (north and east positive);
//! the functions it calls use radians. UTC is used as UT1: the difference is less than 1 second.
//! The horizon is flat and the refraction is normal; mountains and weather change the real
//! times by minutes. The caller gives the UTC offset with summer time in it.

use core::f64::consts::{FRAC_PI_2, PI};

use crate::constants::SUN_RISE_SET_ALTITUDE;
use crate::error::{Error, invalid};
use crate::sun::sun_position;
use crate::sun_events::{
    Twilight, sun_rise_set, sun_rise_set_propagate, twilight, twilight_propagate,
};
use crate::time::{delta_t, julian_day};
use crate::uncertain::{
    Field, Measured, PropagatedField, Unavailable, Uncertain, UncertainError, Warning,
};

/// The kind of day at a place: the Sun rises and sets, or stays up or down all day.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DayKind {
    /// The Sun has a sunrise or a sunset in the clock day.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    Normal,
    /// No sunrise and no sunset, and the Sun is up at noon.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    PolarDay,
    /// No sunrise and no sunset, and the Sun is down at noon.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    PolarNight,
}

/// The sun times of one clock day. Each time is in local clock hours from 0 to 24, or `None`
/// when it does not happen on that day.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct SunTimes {
    /// Sunrise, hours.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub sunrise: Option<f64>,
    /// Solar noon (upper transit), hours.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub noon: Option<f64>,
    /// Sunset, hours.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub sunset: Option<f64>,
    /// Civil dawn (Sun 6 degrees below the horizon), hours.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub civil_dawn: Option<f64>,
    /// Civil dusk, hours.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub civil_dusk: Option<f64>,
    /// Nautical dawn (12 degrees), hours.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub nautical_dawn: Option<f64>,
    /// Nautical dusk, hours.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub nautical_dusk: Option<f64>,
    /// Astronomical dawn (18 degrees), hours.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub astronomical_dawn: Option<f64>,
    /// Astronomical dusk, hours.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub astronomical_dusk: Option<f64>,
    /// The time with the Sun up in the clock day, hours.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub day_length: f64,
    /// The kind of day.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub kind: DayKind,
    /// The delta T that was used, seconds.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub delta_t: f64,
}

/// The sun times with an uncertainty for the latitude and the longitude.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct SunTimesU {
    /// Sunrise, hours.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub sunrise: Option<Field<f64>>,
    /// Solar noon, hours.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub noon: Option<Field<f64>>,
    /// Sunset, hours.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub sunset: Option<Field<f64>>,
    /// Civil dawn, hours.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub civil_dawn: Option<Field<f64>>,
    /// Civil dusk, hours.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub civil_dusk: Option<Field<f64>>,
    /// Nautical dawn, hours.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub nautical_dawn: Option<Field<f64>>,
    /// Nautical dusk, hours.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub nautical_dusk: Option<Field<f64>>,
    /// Astronomical dawn, hours.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub astronomical_dawn: Option<Field<f64>>,
    /// Astronomical dusk, hours.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub astronomical_dusk: Option<Field<f64>>,
    /// The time with the Sun up, hours; its standard deviation uses the gradients of sunrise
    /// and sunset together.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub day_length: Field<f64>,
    /// The kind of day.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub kind: DayKind,
    /// The delta T that was used, seconds.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub delta_t: f64,
}

/// The checked inputs of a day: the UT1 start, delta T, and the latitude and longitude in radians.
struct Day {
    start: f64,
    delta_t: f64,
    latitude: f64,
    longitude: f64,
}

fn check_range(name: &'static str, v: f64, limit: f64) -> Result<(), Error> {
    if v.is_finite() && (-limit..=limit).contains(&v) {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and within its range"))
    }
}

fn prepare(
    year: i32,
    month: u32,
    day: u32,
    utc_offset_hours: f64,
    latitude_deg: f64,
    longitude_deg: f64,
) -> Result<Day, Error> {
    let jd = julian_day(year, month, f64::from(day))?;
    check_range("utc_offset_hours", utc_offset_hours, 14.0)?;
    check_range("latitude_deg", latitude_deg, 90.0)?;
    check_range("longitude_deg", longitude_deg, 180.0)?;
    let dt = delta_t(f64::from(year) + (f64::from(month) - 0.5) / 12.0)?;
    Ok(Day {
        start: jd - utc_offset_hours / 24.0,
        delta_t: dt,
        latitude: latitude_deg * (PI / 180.0),
        longitude: longitude_deg * (PI / 180.0),
    })
}

/// The kind of day and the hours with the Sun up, from the clock hours of rise and set.
fn day_part(
    rise: Option<f64>,
    set: Option<f64>,
    noon: Option<f64>,
    d: &Day,
) -> Result<(f64, DayKind), Error> {
    Ok(match (rise, set) {
        (Some(r), Some(s)) if s > r => (s - r, DayKind::Normal),
        (Some(r), Some(s)) => (s + (24.0 - r), DayKind::Normal),
        (Some(r), None) => (24.0 - r, DayKind::Normal),
        (None, Some(s)) => (s, DayKind::Normal),
        (None, None) => {
            let jd_noon = d.start + noon.unwrap_or(12.0) / 24.0;
            let dec = sun_position(jd_noon + d.delta_t / 86_400.0)?.declination;
            // Altitude of the centre at the upper transit: pi/2 - |latitude - declination|.
            let altitude = FRAC_PI_2 - libm::fabs(d.latitude - dec);
            if altitude > SUN_RISE_SET_ALTITUDE {
                (24.0, DayKind::PolarDay)
            } else {
                (0.0, DayKind::PolarNight)
            }
        }
    })
}

fn hour(start: f64, event: Option<f64>) -> Option<f64> {
    event.map(|e| (e - start) * 24.0)
}

/// Sunrise, noon, sunset, three twilights and the day length for one day and place.
///
/// Citation: source: none read (see `spec/whole_task.yaml`); locator: missing; read: none.
///
/// The start of the clock day in UT is `julian_day(year, month, day) - utc_offset_hours / 24`.
/// Delta T is `delta_t(year + (month - 0.5) / 12)`. The events come from
/// [`sun_rise_set`] and [`twilight`] with the angles changed to radians; a time in hours is
/// `(event - start) * 24`. UTC is used as UT1: the difference is less than 1 second.
/// The horizon is flat and the refraction is normal; mountains and weather change the real
/// time by minutes. The caller gives the UTC offset with summer time in it (London in June:
/// 1).
///
/// `day_length` is `sunset - sunrise` when both exist and sunset is later. With no sunrise and
/// no sunset it is 24 (kind `PolarDay`) or 0 (`PolarNight`), from the altitude of the Sun at
/// noon against [`SUN_RISE_SET_ALTITUDE`]. When one event only is in the clock day, or the
/// sunset is before the sunrise, it is the time with the Sun up in the clock day, from the
/// events, 0 h and 24 h.
///
/// # Usage
///
/// `year` is in -9999 ..= 9999 and the date must exist; `utc_offset_hours` is in `[-14, 14]`;
/// `latitude_deg` is in `[-90, 90]`, north positive; `longitude_deg` is in `[-180, 180]`, east
/// positive. Results are local clock hours from 0 to 24.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name `"year"`, `"month"` or `"day"` for a date that does
/// not exist, then `"utc_offset_hours"`, `"latitude_deg"` or `"longitude_deg"` for a value that
/// is NaN, infinite or outside its range. Other errors are those of the called functions.
///
/// # Examples
///
/// ```
/// use ricemath_sky::whole_task::{DayKind, sun_times};
/// let t = sun_times(2026, 6, 21, 1.0, 51.5, -0.1).unwrap();
/// assert_eq!(t.kind, DayKind::Normal);
/// assert!((t.sunrise.unwrap() - 4.717027).abs() < 1e-4);
/// assert!((t.day_length - 16.640268).abs() < 1e-4);
/// ```
///
/// # See also
///
/// [`sun_rise_set`], [`twilight`], [`sun_times_u`].
///
/// # References
///
/// Method: `docs/methods/whole_task.md#sun_times`. Status: complete.
///
/// - This repository (definition).
pub fn sun_times(
    year: i32,
    month: u32,
    day: u32,
    utc_offset_hours: f64,
    latitude_deg: f64,
    longitude_deg: f64,
) -> Result<SunTimes, Error> {
    let d = prepare(
        year,
        month,
        day,
        utc_offset_hours,
        latitude_deg,
        longitude_deg,
    )?;
    let main = sun_rise_set(d.start, d.delta_t, d.latitude, d.longitude)?;
    let tw = |kind| twilight(d.start, d.delta_t, d.latitude, d.longitude, kind);
    let civil = tw(Twilight::Civil)?;
    let nautical = tw(Twilight::Nautical)?;
    let astro = tw(Twilight::Astronomical)?;
    let sunrise = hour(d.start, main.rise);
    let sunset = hour(d.start, main.set);
    let noon = hour(d.start, main.transit);
    let (day_length, kind) = day_part(sunrise, sunset, noon, &d)?;
    Ok(SunTimes {
        sunrise,
        noon,
        sunset,
        civil_dawn: hour(d.start, civil.rise),
        civil_dusk: hour(d.start, civil.set),
        nautical_dawn: hour(d.start, nautical.rise),
        nautical_dusk: hour(d.start, nautical.set),
        astronomical_dawn: hour(d.start, astro.rise),
        astronomical_dusk: hour(d.start, astro.set),
        day_length,
        kind,
        delta_t: d.delta_t,
    })
}

/// One event as hours with its gradient for `(latitude, longitude)` in radians.
type Event = Option<PropagatedField<4>>;

fn to_field(e: &Event, start: f64) -> Option<Field<f64>> {
    e.as_ref().map(|p| {
        p.as_ref().map_err(|u| *u).map(|p| Uncertain {
            value: (p.output.value - start) * 24.0,
            std_dev: p.output.std_dev * 24.0,
            warning: p.output.warning,
        })
    })
}

/// The gradients and the warning of one bounding event, or `None` for a clock edge.
type Bound = Option<([f64; 2], Option<Warning>)>;

/// The uncertain day length from the gradients of the rise and the set together.
///
/// `lo` and `hi` are the events that bound the Sun-up time; a missing bound is the clock edge
/// (0 or 24 h) with no gradient. `wrap` adds the part before the sunset and after the sunrise.
fn day_length_u(rise: &Event, set: &Event, std_rad: [f64; 2], value: f64) -> Field<f64> {
    let unavailable = Unavailable {
        reason: "a bounding event of the day length is unavailable",
    };
    let grads = |e: &Event| -> Result<Bound, Unavailable> {
        match e {
            None => Ok(None),
            Some(Err(_)) => Err(unavailable),
            Some(Ok(p)) => Ok(Some(([p.gradient[2], p.gradient[3]], p.output.warning))),
        }
    };
    let (r, s) = (grads(rise)?, grads(set)?);
    // Sun-up time = sign_s * set_hours - sign_r * rise_hours + constant; the constants have no gradient.
    let zero = [0.0, 0.0];
    let (gr, wr) = r.unwrap_or((zero, None));
    let (gs, ws) = s.unwrap_or((zero, None));
    let g = [24.0 * (gs[0] - gr[0]), 24.0 * (gs[1] - gr[1])];
    let term = |g: f64, u: f64| if u > 0.0 { g * u } else { 0.0 };
    let a = term(g[0], std_rad[0]);
    let b = term(g[1], std_rad[1]);
    let std_dev = libm::sqrt(a * a + b * b);
    if !std_dev.is_finite() {
        return Err(unavailable);
    }
    Ok(Uncertain {
        value,
        std_dev,
        warning: wr.or(ws),
    })
}

/// [`sun_times`] with a measured latitude and longitude (degrees).
///
/// Citation: source: none read (see `spec/whole_task.yaml`); locator: missing; read: none.
///
/// Each time is from [`sun_rise_set_propagate`] or [`twilight_propagate`], with the factor
/// `pi / 180` for the two inputs and 24 for the output. The values have the bits of
/// [`sun_times`]. `day_length` uses the gradients of sunrise and sunset together, not two
/// independent numbers; its standard deviation is 0 for a polar day or night.
///
/// # Usage
///
/// Give an exact input as `Measured::exact`. The standard deviation of a time is in hours,
/// of an input in degrees. The date and the offset stay plain numbers.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`sun_times`].
///
/// # Examples
///
/// ```
/// use ricemath_sky::uncertain::Measured;
/// use ricemath_sky::whole_task::sun_times_u;
/// let lat = Measured::new(51.5, 0.01).unwrap();
/// let lon = Measured::new(-0.1, 0.01).unwrap();
/// let t = sun_times_u(2026, 6, 21, 1.0, lat, lon).unwrap();
/// assert!(t.day_length.unwrap().std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`sun_times`].
///
/// # References
///
/// Same as [`sun_times`]: see its references. Status: complete.
pub fn sun_times_u(
    year: i32,
    month: u32,
    day: u32,
    utc_offset_hours: f64,
    latitude_deg: Measured<f64>,
    longitude_deg: Measured<f64>,
) -> Result<SunTimesU, UncertainError> {
    let plain = sun_times(
        year,
        month,
        day,
        utc_offset_hours,
        latitude_deg.value(),
        longitude_deg.value(),
    )?;
    let d = prepare(
        year,
        month,
        day,
        utc_offset_hours,
        latitude_deg.value(),
        longitude_deg.value(),
    )?;
    let k = PI / 180.0;
    let std_rad = [latitude_deg.std_dev() * k, longitude_deg.std_dev() * k];
    let x = [d.start, d.delta_t, d.latitude, d.longitude];
    let u = [0.0, 0.0, std_rad[0], std_rad[1]];
    let [rise, noon, set] = sun_rise_set_propagate(x, u, None)?;
    let tw = |kind| twilight_propagate(x, u, None, kind);
    let [civil_dawn, _, civil_dusk] = tw(Twilight::Civil)?;
    let [nautical_dawn, _, nautical_dusk] = tw(Twilight::Nautical)?;
    let [astro_dawn, _, astro_dusk] = tw(Twilight::Astronomical)?;
    let f = |e: &Event| to_field(e, d.start);
    let day_length = if plain.kind == DayKind::Normal {
        day_length_u(&rise, &set, std_rad, plain.day_length)
    } else {
        Ok(Uncertain {
            value: plain.day_length,
            std_dev: 0.0,
            warning: None,
        })
    };
    Ok(SunTimesU {
        sunrise: f(&rise),
        noon: f(&noon),
        sunset: f(&set),
        civil_dawn: f(&civil_dawn),
        civil_dusk: f(&civil_dusk),
        nautical_dawn: f(&nautical_dawn),
        nautical_dusk: f(&nautical_dusk),
        astronomical_dawn: f(&astro_dawn),
        astronomical_dusk: f(&astro_dusk),
        day_length,
        kind: plain.kind,
        delta_t: plain.delta_t,
    })
}

#[rustfmt::skip]
#[path = "generated/whole_task.rs"]
mod forms;
pub use forms::*;
