//! Time: the Julian day of a calendar date and back, the difference `TT - UT1` (delta T) of
//! the crate's rule, and the change between the time scales UT1 and TT.
//!
//! Citation: source: none (no external source text was read); locator: missing; read: none.
//!
//! The calendar is the proleptic Gregorian calendar for every date (also before 1582 October
//! 15) with astronomical year numbers (the year 0 is 1 BC, the year -1 is 2 BC). A Julian day
//! counts days from -4713 November 24, 12 h (proleptic Gregorian). The time scale of a Julian
//! day is the one of its argument name: `jd_ut1` is UT1 (Universal Time, the rotation of the
//! Earth), `jd_tt` is TT (Terrestrial Time, the uniform time of the models).

use crate::constants::{JD_CALENDAR_END, JD_CALENDAR_MIN, SECONDS_PER_DAY};
use crate::error::{Error, check_delta_t, check_finite, invalid};

/// A date of the proleptic Gregorian calendar with the time of day as the fraction of the
/// day.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CalendarDate {
    /// The astronomical year number (`-9999 ..= 9999`; 0 is 1 BC).
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub year: i32,
    /// The month, `1 ..= 12`.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub month: u32,
    /// The day of the month with its fraction: `1.5` is the first day of the month at 12 h.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub day: f64,
}

/// The days of a month of the proleptic Gregorian calendar.
fn days_in_month(year: i32, month: i32) -> i32 {
    match month {
        2 => {
            let leap =
                year.rem_euclid(4) == 0 && (year.rem_euclid(100) != 0 || year.rem_euclid(400) == 0);
            if leap { 29 } else { 28 }
        }
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// The Julian day number (the day that starts at 12 h) of a date, exact integer arithmetic
/// with floor division.
fn day_number(year: i32, month: i32, day: i32) -> i32 {
    let a = (14 - month).div_euclid(12);
    let y = year + 4800 - a;
    let m = month + 12 * a - 3;
    day + (153 * m + 2).div_euclid(5) + 365 * y + y.div_euclid(4) - y.div_euclid(100)
        + y.div_euclid(400)
        - 32_045
}

/// The integer `n` with `n <= x < n + 1`, for an `x` in `[-2^29, 2^29)`, by bisection on the
/// integers (no float-to-integer cast).
fn floor_to_i32(x: f64) -> i32 {
    let (mut lo, mut hi) = (-(1_i32 << 29), 1_i32 << 29);
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if f64::from(mid) <= x {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

/// Turns a calendar date into a Julian day, one number that counts days. Use it first, before
/// most other functions.
///
/// The Julian day of a calendar date: `JD = JDN(year, month, floor(day)) - 1/2 + (day -
/// floor(day))`, with the Julian day number `JDN` of the proleptic Gregorian calendar.
///
/// Citation: source: none read (see `spec/time.yaml`); locator: missing; read: none.
///
/// # Usage
///
/// Use to turn a proleptic Gregorian date into a Julian day; [`calendar_date`]
/// performs the inverse. `year` is in `-9999 ..= 9999`, `month` in `1 ..= 12`,
/// and finite `day` in `[1, days_in_month + 1)` includes the fraction of a day.
/// Astronomical year 0 is 1 BC; Gregorian leap rules also apply before 1582.
/// The result retains the input time scale; it does not convert UTC to UT1 or TT.
/// Use `f64`: near J2000.0 an `f32` Julian day resolves only 0.25 day.
///
/// # Errors
///
/// [`Error::InvalidInput`], checked in this order: `"year"` outside `-9999 ..= 9999`;
/// `"month"` outside `1 ..= 12`; `"day"` not finite, below 1, or at or above the number of
/// days of the month plus 1.
///
/// # Examples
///
/// ```
/// use ricemath_sky::julian_day;
/// assert_eq!(julian_day(2000, 1, 1.5), Ok(2_451_545.0));
/// assert_eq!(julian_day(-4713, 11, 24.5), Ok(0.0));
/// ```
///
/// # See also
///
/// [`calendar_date`] converts back to a date; [`tt_from_ut1`] changes UT1 to TT;
/// [`ut1_from_tt`] changes TT to UT1.
///
/// Background: [Julian day](https://en.wikipedia.org/wiki/Julian_day).
pub fn julian_day(year: i32, month: u32, day: f64) -> Result<f64, Error> {
    if !(-9999..=9999).contains(&year) {
        return Err(invalid("year", "must be in -9999 ..= 9999"));
    }
    let month = match i32::try_from(month) {
        Ok(m) if (1..=12).contains(&m) => m,
        _ => return Err(invalid("month", "must be in 1 ..= 12")),
    };
    let last = f64::from(days_in_month(year, month));
    if !(day.is_finite() && day >= 1.0 && day < last + 1.0) {
        return Err(invalid(
            "day",
            "must be finite, at least 1 and below the days of the month plus 1",
        ));
    }
    let whole = floor_to_i32(day);
    let fraction = day - f64::from(whole);
    Ok((f64::from(day_number(year, month, whole)) - 0.5) + fraction)
}

/// Turns a Julian day back into a calendar date with the fraction of the day. Use it to show a
/// result to a person.
///
/// The calendar date of a Julian day: `z = floor(jd + 1/2)`, the fraction `jd + 1/2 - z`, and
/// the inverse of the Julian day number by integer arithmetic with floor division.
///
/// Citation: source: none read (see `spec/time.yaml`); locator: missing; read: none.
///
/// # Usage
///
/// Use to recover a proleptic Gregorian date and fractional day; [`julian_day`]
/// performs the inverse. `jd` is a finite Julian day in the calendar years
/// `-9999 ..= 9999`, with the upper endpoint excluded
/// ([`crate::constants::JD_CALENDAR_MIN`] to [`crate::constants::JD_CALENDAR_END`]).
/// The time scale is retained; apply [`tt_from_ut1`] or [`ut1_from_tt`] separately.
/// Julian days start at noon, so an integer Julian day is not midnight.
/// Keep the Julian day in `f64`; `f32` resolves only 0.25 day near J2000.0.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"jd"`: not finite, or outside the years `-9999 ..= 9999`
/// (`JD_CALENDAR_MIN <= jd < JD_CALENDAR_END` of [`crate::constants`]).
///
/// # Examples
///
/// ```
/// use ricemath_sky::calendar_date;
/// let d = calendar_date(2_451_545.25).unwrap();
/// assert_eq!((d.year, d.month, d.day), (2000, 1, 1.75));
/// ```
///
/// # See also
///
/// [`julian_day`] converts a date to a Julian day; [`tt_from_ut1`] changes UT1 to TT;
/// [`ut1_from_tt`] changes TT to UT1.
///
/// Background: [Julian day](https://en.wikipedia.org/wiki/Julian_day).
pub fn calendar_date(jd: f64) -> Result<CalendarDate, Error> {
    if !(jd.is_finite() && (JD_CALENDAR_MIN..JD_CALENDAR_END).contains(&jd)) {
        return Err(invalid(
            "jd",
            "must be finite and in the years -9999 ..= 9999",
        ));
    }
    let shifted = jd + 0.5;
    let z = floor_to_i32(shifted);
    let fraction = shifted - f64::from(z);
    let a = z + 32_044;
    let b = (4 * a + 3).div_euclid(146_097);
    let c = a - (146_097 * b).div_euclid(4);
    let d = (4 * c + 3).div_euclid(1461);
    let e = c - (1461 * d).div_euclid(4);
    let m = (5 * e + 2).div_euclid(153);
    let day = e - (153 * m + 2).div_euclid(5) + 1;
    let month = m + 3 - 12 * m.div_euclid(10);
    let year = 100 * b + d - 4800 + m.div_euclid(10);
    Ok(CalendarDate {
        year,
        month: month.unsigned_abs(),
        day: f64::from(day) + fraction,
    })
}

/// The polynomial segments of the delta-T rule: first year, end year (excluded), the year of
/// `t = 0`, and the coefficients of `t^0, t^1, ...` in seconds.
const SEGMENTS: [(f64, f64, f64, &[f64]); 6] = [
    (
        1900.0,
        1920.0,
        1900.0,
        &[-2.79, 1.494_119, -0.059_893_9, 0.006_196_6, -0.000_197],
    ),
    (
        1920.0,
        1941.0,
        1920.0,
        &[21.20, 0.844_93, -0.076_100, 0.002_093_6],
    ),
    (
        1941.0,
        1961.0,
        1950.0,
        &[29.07, 0.407, -1.0 / 233.0, 1.0 / 2547.0],
    ),
    (
        1961.0,
        1986.0,
        1975.0,
        &[45.45, 1.067, -1.0 / 260.0, -1.0 / 718.0],
    ),
    (
        1986.0,
        2005.0,
        2000.0,
        &[
            63.86,
            0.3345,
            -0.060_374,
            0.001_727_5,
            0.000_651_814,
            0.000_023_735_99,
        ],
    ),
    (2005.0, 2050.0, 2000.0, &[62.92, 0.322_17, 0.005_589]),
];

/// Estimates how far the Earth's turning is from a smooth clock in a given year, in seconds. Use
/// it to link UT1 and TT.
///
/// The difference `TT - UT1` (delta T) in seconds at a decimal year, by the fixed rule of the
/// crate (design point C5 of `PLAN.md`): polynomial segments from 1900 to 2050, then
/// `-20 + 32 u^2 - 0.5628 (2150 - year)` to 2150, and the parabola `-20 + 32 u^2` with
/// `u = (year - 1820) / 100` before 1900 and from 2150 on. The rule is continuous to 0.05 s
/// at each join except at 1900 (a step of 3.27 s). It is an estimate: give your own delta T
/// where a measured value is known.
///
/// Citation: source: none read (see `spec/time.yaml`); locator: missing; read: none.
///
/// # Usage
///
/// Use for an estimated `TT - UT1` in seconds at a finite decimal `year` in
/// `[-9999, 9999]`. Supply a measured value instead when available.
/// Pass the result to [`tt_from_ut1`] or [`ut1_from_tt`] to convert a Julian day.
/// Do not pass a Julian day as the year, or treat the result as days or `TT - UTC`.
/// The calendar range is wider than the date range of the solar and lunar models.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"year"`: not finite or outside `[-9999, 9999]`.
///
/// # Examples
///
/// ```
/// use ricemath_sky::delta_t;
/// let dt = delta_t(2000.0).unwrap();
/// assert!((dt - 63.86).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`tt_from_ut1`] adds the offset; [`ut1_from_tt`] subtracts it;
/// [`julian_day`] converts a calendar date without changing its time scale.
///
/// Background: [Delta T](https://en.wikipedia.org/wiki/%CE%94T_(timekeeping)).
pub fn delta_t(year: f64) -> Result<f64, Error> {
    if !(year.is_finite() && (-9999.0..=9999.0).contains(&year)) {
        return Err(invalid("year", "must be finite and in [-9999, 9999]"));
    }
    for (first, end, origin, coefficients) in SEGMENTS {
        if (first..end).contains(&year) {
            let t = year - origin;
            return Ok(coefficients.iter().rev().fold(0.0, |acc, c| acc * t + c));
        }
    }
    let u = (year - 1820.0) / 100.0;
    let parabola = 32.0 * u * u - 20.0;
    if (2050.0..2150.0).contains(&year) {
        Ok(parabola + 0.5628 * (year - 2150.0))
    } else {
        Ok(parabola)
    }
}

/// Changes a UT1 time (the turning Earth) to TT (the smooth scale of the models). Use it before
/// you call a position function.
///
/// The TT Julian day of a UT1 Julian day: `jd_ut1 + delta_t / 86400`.
///
/// Citation: source: none read (see `spec/time.yaml`); locator: missing; read: none.
///
/// # Usage
///
/// Use to convert a UT1 Julian day to TT; [`ut1_from_tt`] reverses this operation.
/// `jd_ut1` may be any finite Julian day; no model date range is imposed here.
/// `delta_t` is finite `TT - UT1` in seconds, with magnitude at most `1e6`;
/// use [`crate::delta_t`] for the crate's estimate or supply a measured value.
/// Do not pass days for `delta_t` or UTC for UT1. Check the model's date range
/// before passing the result to a position function. Keep Julian days in `f64`:
/// `f32` resolves only 0.25 day near J2000.0.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"jd_ut1"` not finite; `"delta_t"` (seconds) not finite or above
/// `1e6` in magnitude.
///
/// # Examples
///
/// ```
/// use ricemath_sky::{tt_from_ut1, ut1_from_tt};
/// let ut1 = 2_451_545.0;
/// let tt = tt_from_ut1(ut1, 63.86).unwrap();
/// assert!(tt > ut1);
/// assert_eq!(ut1_from_tt(tt, 63.86).unwrap(), ut1);
/// ```
///
/// # See also
///
/// [`ut1_from_tt`] performs the inverse; [`crate::delta_t`] estimates the offset;
/// [`julian_day`] converts calendar fields to a Julian day.
///
/// Background: [Terrestrial Time](https://en.wikipedia.org/wiki/Terrestrial_Time).
pub fn tt_from_ut1(jd_ut1: f64, delta_t: f64) -> Result<f64, Error> {
    check_finite("jd_ut1", jd_ut1)?;
    check_delta_t("delta_t", delta_t)?;
    Ok(jd_ut1 + delta_t / SECONDS_PER_DAY)
}

/// Changes a TT time (the smooth scale of the models) to UT1 (the turning Earth). Use it to turn
/// a model time into a clock-like time.
///
/// The UT1 Julian day of a TT Julian day: `jd_tt - delta_t / 86400`.
///
/// Citation: source: none read (see `spec/time.yaml`); locator: missing; read: none.
///
/// # Usage
///
/// Use to convert a TT Julian day to UT1; [`tt_from_ut1`] reverses this operation.
/// `jd_tt` may be any finite Julian day; no model date range is imposed here.
/// `delta_t` is finite `TT - UT1` in seconds, with magnitude at most `1e6`;
/// use [`crate::delta_t`] for the crate's estimate or supply a measured value.
/// Use the same sign of `delta_t` in both conversions; this does not convert to UTC.
/// Keep Julian days in `f64`: `f32` resolves only 0.25 day near J2000.0.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"jd_tt"` not finite; `"delta_t"` (seconds) not finite or above
/// `1e6` in magnitude.
///
/// # Examples
///
/// ```
/// use ricemath_sky::{tt_from_ut1, ut1_from_tt};
/// let tt = 2_451_545.0;
/// let ut1 = ut1_from_tt(tt, 63.86).unwrap();
/// assert!(ut1 < tt);
/// assert_eq!(tt_from_ut1(ut1, 63.86).unwrap(), tt);
/// ```
///
/// # See also
///
/// [`tt_from_ut1`] performs the inverse; [`crate::delta_t`] estimates the offset;
/// [`calendar_date`] converts the resulting Julian day to calendar fields.
///
/// Background: [Universal Time](https://en.wikipedia.org/wiki/Universal_Time).
pub fn ut1_from_tt(jd_tt: f64, delta_t: f64) -> Result<f64, Error> {
    check_finite("jd_tt", jd_tt)?;
    check_delta_t("delta_t", delta_t)?;
    Ok(jd_tt - delta_t / SECONDS_PER_DAY)
}

/// The weekday, Sunday = 0 through Saturday = 6, from `floor(jd + 1.5)` modulo 7.
/// # Usage
/// Supply a Julian day in the calendar range, in the desired day's time scale.
/// # Errors
/// Returns [`Error::InvalidInput`] named `"jd"` for nonfinite or out-of-range input.
/// # Examples
/// ```
/// assert_eq!(ricemath_sky::time::day_of_week(2_440_587.5), Ok(4));
/// ```
/// # See also
/// [`julian_day`] supplies a Julian day; [`day_of_year`] gives the ordinal day.
///
/// Citation: source: none read (see `spec/calendar.yaml`); locator: missing; read: none.
pub fn day_of_week(jd: f64) -> Result<u32, Error> {
    calendar_date(jd)?;
    Ok(floor_to_i32(jd + 1.5).rem_euclid(7).unsigned_abs())
}

/// The ordinal day of a proleptic Gregorian date, in `1 ..= 366`.
/// # Usage
/// Use astronomical years in `-9999 ..= 9999` and integer month and day numbers.
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `"year"`, `"month"`, or `"day"`,
/// checked in argument order, as for [`julian_day`].
/// # Examples
/// ```
/// assert_eq!(ricemath_sky::time::day_of_year(2000, 12, 31), Ok(366));
/// ```
/// # See also
/// [`day_of_week`] gives the weekday; [`julian_day`] accepts fractional days.
///
/// Citation: source: none read (see `spec/calendar.yaml`); locator: missing; read: none.
pub fn day_of_year(year: i32, month: u32, day: u32) -> Result<u32, Error> {
    julian_day(year, month, f64::from(day))?;
    let mut total = day;
    for m in 1_i32..12 {
        if m.unsigned_abs() >= month {
            break;
        }
        total += days_in_month(year, m).unsigned_abs();
    }
    Ok(total)
}

/// The Gregorian Easter Sunday `(month, day)` by integer Gregorian computus.
/// # Usage
/// Supply a year in `1583 ..= 9999`. This is a calendar rule, not a lunar model.
/// The Meeus attribution has `read: none`; no source text was read.
/// # Errors
/// Returns [`Error::InvalidInput`] named `"year"` outside `1583 ..= 9999`.
/// # Examples
/// ```
/// assert_eq!(ricemath_sky::time::gregorian_easter(2024), Ok((3, 31)));
/// ```
/// # See also
/// [`julian_day`] and [`day_of_week`] convert and identify the resulting Sunday.
///
/// Citation: source: none read (see `spec/calendar.yaml`); locator: missing; read: none.
pub fn gregorian_easter(year: i32) -> Result<(u32, u32), Error> {
    if !(1583..=9999).contains(&year) {
        return Err(invalid("year", "must be in 1583 ..= 9999"));
    }
    let a = year % 19;
    let b = year / 100;
    let c = year % 100;
    let h = (19 * a + b - b / 4 - (b - (b + 8) / 25 + 1) / 3 + 15) % 30;
    let l = (32 + 2 * (b % 4) + 2 * (c / 4) - h - c % 4) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let n = h + l - 7 * m + 114;
    Ok(((n / 31).unsigned_abs(), (n % 31 + 1).unsigned_abs()))
}

/// Convert Unix seconds to a Julian day: `2440587.5 + seconds / 86400`.
/// # Usage
/// Seconds count from 1970-01-01 midnight, excluding leap seconds; this is not TT.
/// Floating point rounding limits precision near the calendar endpoints.
/// # Errors
/// Returns [`Error::InvalidInput`] named `"seconds"` for nonfinite input or seconds
/// outside the calendar years `-9999 ..= 9999` (upper endpoint excluded).
/// # Examples
/// ```
/// assert_eq!(ricemath_sky::time::jd_from_unix(0.0), Ok(2_440_587.5));
/// ```
/// # See also
/// [`unix_from_jd`] is the inverse; [`calendar_date`] gives the calendar date.
///
/// Citation: source: none read (see `spec/calendar.yaml`); locator: missing; read: none.
pub fn jd_from_unix(seconds: f64) -> Result<f64, Error> {
    let start = (JD_CALENDAR_MIN - 2_440_587.5) * SECONDS_PER_DAY;
    let end = (JD_CALENDAR_END - 2_440_587.5) * SECONDS_PER_DAY;
    if !(seconds.is_finite() && (start..end).contains(&seconds)) {
        return Err(invalid(
            "seconds",
            "must be finite and in the years -9999 ..= 9999",
        ));
    }
    Ok(2_440_587.5 + seconds / SECONDS_PER_DAY)
}

/// Convert a Julian day to Unix seconds: `(jd - 2440587.5) * 86400`.
/// # Usage
/// Supply a Julian day on the Unix calendar scale, excluding leap seconds, not TT.
/// # Errors
/// Returns [`Error::InvalidInput`] named `"jd"` for nonfinite or out-of-range input,
/// using the same calendar bounds as [`calendar_date`].
/// # Examples
/// ```
/// assert_eq!(ricemath_sky::time::unix_from_jd(2_440_587.5), Ok(0.0));
/// ```
/// # See also
/// [`jd_from_unix`] is the inverse; [`tt_from_ut1`] changes a physical time scale.
///
/// Citation: source: none read (see `spec/calendar.yaml`); locator: missing; read: none.
pub fn unix_from_jd(jd: f64) -> Result<f64, Error> {
    calendar_date(jd)?;
    Ok((jd - 2_440_587.5) * SECONDS_PER_DAY)
}

#[cfg(test)]
mod tests {
    use super::{calendar_date, day_number, floor_to_i32, julian_day};

    #[test]
    fn floor_and_day_numbers() {
        assert_eq!(floor_to_i32(-0.5), -1);
        assert_eq!(floor_to_i32(2.0), 2);
        assert_eq!(floor_to_i32(2_451_545.0), 2_451_545);
        assert_eq!(day_number(2000, 1, 1), 2_451_545);
        assert_eq!(day_number(-4713, 11, 24), 0);
    }

    #[test]
    fn round_trip_of_some_dates() {
        for (y, m, d) in [
            (1582, 10, 15.25),
            (-4713, 11, 24.0),
            (9999, 12, 31.5),
            (0, 2, 29.0),
        ] {
            let jd = julian_day(y, m, d).unwrap();
            let c = calendar_date(jd).unwrap();
            assert_eq!((c.year, c.month), (y, m));
            assert!(libm::fabs(c.day - d) <= 1e-9);
        }
    }
}
