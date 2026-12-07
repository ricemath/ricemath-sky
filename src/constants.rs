//! The constants of the models of the crate (design point C2 of `PLAN.md`).

/// The Julian day of the epoch J2000.0 (2000 January 1, 12 h TT).
///
/// Source: the standard definition of the epoch. Locator: none given. Read: none, no text was read for this value.
pub const J2000: f64 = 2_451_545.0;

/// The days of one Julian century.
pub const DAYS_PER_JULIAN_CENTURY: f64 = 36_525.0;

/// The seconds of one day.
pub const SECONDS_PER_DAY: f64 = 86_400.0;

/// The accepted range of the date of a model function: at most this many days (ten Julian
/// centuries) from [`J2000`], that is the years 1000 to 3000 approximately.
pub const JD_SPAN: f64 = 365_250.0;

/// The Julian day of the first instant that [`crate::time::calendar_date`] accepts:
/// -9999 January 1, 0 h (proleptic Gregorian calendar, astronomical year numbers).
pub const JD_CALENDAR_MIN: f64 = -1_930_999.5;

/// The Julian day of 10000 January 1, 0 h: [`crate::time::calendar_date`] accepts dates before
/// it.
pub const JD_CALENDAR_END: f64 = 5_373_484.5;

/// The equatorial radius of the Earth in kilometres (the value of the parallax formulas of
/// the crate).
pub const EARTH_EQUATORIAL_RADIUS_KM: f64 = 6_378.14;

/// The flattening of the Earth ellipsoid of the parallax formulas, `1 / 298.257`.
pub const EARTH_FLATTENING: f64 = 1.0 / 298.257;

/// The astronomical unit in kilometres.
pub const ASTRONOMICAL_UNIT_KM: f64 = 149_597_870.7;

/// The standard altitude of the upper limb of the Sun at its rise and set in radians:
/// `-50` arcminutes (refraction 34 arcminutes and the semi-diameter 16 arcminutes).
pub const SUN_RISE_SET_ALTITUDE: f64 = -50.0 / 60.0 * (core::f64::consts::PI / 180.0);
