//! Replay of `sun_position` (routes O and X) and the route P properties of the Sun.

mod common;

use core::f64::consts::{PI, TAU};

use ricemath_sky::frames::mean_obliquity;
use ricemath_sky::sun::{SunPosition, sun_position};
use ricemath_sky::{Error, julian_day};

#[test]
fn replay_sun_position() {
    let r = common::replay("sun_position", |v, a| {
        sun_position(a[0]).map(|s| {
            common::pick(
                v,
                &[
                    ("true_longitude", s.true_longitude),
                    ("apparent_longitude", s.apparent_longitude),
                    ("distance", s.distance),
                    ("right_ascension", s.right_ascension),
                    ("declination", s.declination),
                ],
            )
        })
    });
    assert_eq!((r.rows, r.error_rows, r.absent_rows), (220, 20, 0));
}

/// Route P: over 20 dates of 2024 the distance is in [0.983, 1.017] au.
#[test]
fn distance_over_2024() {
    for month in 1_u32..=10 {
        for day in [1.0_f64, 16.0] {
            let jd = julian_day(2024, month, day).unwrap();
            let s: SunPosition = sun_position(jd).unwrap();
            assert!(
                (0.983..=1.017).contains(&s.distance),
                "month {month} day {day}: {}",
                s.distance
            );
        }
    }
}

/// Route P: the apparent longitude rises by 0.95 to 1.02 degree over one day.
#[test]
fn apparent_longitude_rises_about_one_degree_per_day() {
    for month in 1_u32..=10 {
        for day in [1.0_f64, 16.0] {
            let a = sun_position(julian_day(2024, month, day).unwrap()).unwrap();
            let b = sun_position(julian_day(2024, month, day + 1.0).unwrap()).unwrap();
            let step = (b.apparent_longitude - a.apparent_longitude).rem_euclid(TAU);
            let deg = step * 180.0 / PI;
            assert!(
                (0.95..=1.02).contains(&deg),
                "month {month} day {day}: {deg}"
            );
        }
    }
}

/// Route P: `|declination|` is at most the mean obliquity plus 1e-4 rad.
#[test]
fn declination_within_obliquity() {
    for month in 1_u32..=10 {
        for day in [1.0_f64, 16.0] {
            let jd = julian_day(2024, month, day).unwrap();
            let s = sun_position(jd).unwrap();
            let eps = mean_obliquity(jd).unwrap();
            assert!(
                s.declination.abs() <= eps + 1e-4,
                "month {month} day {day}: {} {}",
                s.declination,
                eps
            );
        }
    }
}

/// Route P: on 2024 March 20 at 3 h UT the apparent longitude is within 0.02 rad of 0.
#[test]
fn march_2024_equinox() {
    let jd = julian_day(2024, 3, 20.0 + 3.0 / 24.0).unwrap();
    let s = sun_position(jd).unwrap();
    let wrapped = s.apparent_longitude.rem_euclid(TAU);
    let from_zero = wrapped.min(TAU - wrapped);
    assert!(from_zero < 0.02, "{from_zero}");
}

/// Route P: `sun_position(NaN)` is `InvalidInput` named `jd_tt`.
#[test]
fn rejects_non_finite_jd() {
    assert!(matches!(
        sun_position(f64::NAN),
        Err(Error::InvalidInput { name: "jd_tt", .. })
    ));
}
