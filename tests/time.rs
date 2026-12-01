//! Tests of the time functions (seed): the replay of every fixture row with the routes O and X,
//! and route P properties (round trips, leap years, the joins of the delta-T rule).

mod common;

use ricemath_sky::Error;
use ricemath_sky::time::{calendar_date, delta_t, julian_day, tt_from_ut1, ut1_from_tt};

fn counts(r: common::Report) -> (usize, usize) {
    (r.rows, r.error_rows)
}

#[test]
fn replay_julian_day() {
    let r = common::replay("julian_day", |_, a| {
        julian_day(common::int(a[0]), common::uint(a[1]), a[2])
    });
    assert_eq!(counts(r), (68, 10));
}

#[test]
fn replay_calendar_date() {
    let r = common::replay("calendar_date", |v, a| {
        calendar_date(a[0]).map(|d| {
            common::pick(
                v,
                &[
                    ("year", f64::from(d.year)),
                    ("month", f64::from(d.month)),
                    ("day", d.day),
                ],
            )
        })
    });
    assert_eq!(counts(r), (303, 12));
}

#[test]
fn replay_delta_t_and_scales() {
    assert_eq!(
        counts(common::replay("delta_t", |_, a| delta_t(a[0]))),
        (32, 4)
    );
    assert_eq!(
        counts(common::replay("tt_from_ut1", |_, a| tt_from_ut1(
            a[0], a[1]
        ))),
        (10, 4)
    );
    assert_eq!(
        counts(common::replay("ut1_from_tt", |_, a| ut1_from_tt(
            a[0], a[1]
        ))),
        (10, 4)
    );
}

/// Route P: every day of some whole years goes to the next Julian day and back.
#[test]
fn consecutive_days_round_trip() {
    for year in [-4713, -1, 0, 1582, 1900, 2000, 2023, 2024, 9999] {
        let mut last = julian_day(year, 1, 1.0).unwrap() - 1.0;
        for month in 1..=12_u32 {
            for day in 1..=31_u32 {
                let Ok(jd) = julian_day(year, month, f64::from(day) + 0.25) else {
                    assert!(day >= 28, "{year}-{month}-{day}");
                    continue;
                };
                assert!(
                    (jd - 0.25 - last - 1.0).abs() < 1e-9,
                    "{year}-{month}-{day}"
                );
                last = jd - 0.25;
                let c = calendar_date(jd).unwrap();
                assert_eq!((c.year, c.month), (year, month));
                assert!((c.day - (f64::from(day) + 0.25)).abs() < 1e-9);
            }
        }
    }
}

/// Route P: leap years of the Gregorian rule.
#[test]
fn leap_years() {
    assert!(julian_day(2000, 2, 29.0).is_ok());
    assert!(julian_day(2024, 2, 29.5).is_ok());
    assert!(matches!(
        julian_day(1900, 2, 29.0),
        Err(Error::InvalidInput { name: "day", .. })
    ));
    assert!(julian_day(2100, 2, 29.0).is_err());
    assert!(julian_day(0, 2, 29.0).is_ok());
}

/// Route P: the delta-T rule is continuous to 0.06 s at its joins after 1900, and steps by
/// 3.27 s at 1900 (design point C5).
#[test]
fn delta_t_joins() {
    for join in [1920.0, 1941.0, 1961.0, 1986.0, 2005.0, 2050.0, 2150.0] {
        let below = delta_t(join - 1e-9).unwrap();
        let at = delta_t(join).unwrap();
        assert!((below - at).abs() < 0.06, "{join}: {below} {at}");
    }
    let step = delta_t(1900.0).unwrap() - delta_t(1900.0 - 1e-9).unwrap();
    assert!((step + 3.27).abs() < 1e-6, "{step}");
}

/// Route P: TT and UT1 are inverse to each other.
#[test]
fn scales_are_inverse() {
    for (jd, dt) in [
        (2_451_545.0, 63.86),
        (2_460_000.5, 69.2),
        (2_300_000.25, -5.0),
    ] {
        let tt = tt_from_ut1(jd, dt).unwrap();
        assert!((ut1_from_tt(tt, dt).unwrap() - jd).abs() <= 2.0 * f64::EPSILON * jd);
    }
}
