//! Replay of `moon_position` (routes O and X) and the route P properties of the Moon.

mod common;

use core::f64::consts::{PI, TAU};

use ricemath_sky::constants::EARTH_EQUATORIAL_RADIUS_KM;
use ricemath_sky::moon::{MoonPosition, moon_position};
use ricemath_sky::{Error, julian_day};

#[test]
fn replay_moon_position() {
    let r = common::replay("moon_position", |v, a| {
        moon_position(a[0]).map(|m| {
            common::pick(
                v,
                &[
                    ("longitude", m.longitude),
                    ("latitude", m.latitude),
                    ("distance", m.distance),
                    ("parallax", m.parallax),
                    ("apparent_longitude", m.apparent_longitude),
                    ("right_ascension", m.right_ascension),
                    ("declination", m.declination),
                ],
            )
        })
    });
    assert_eq!((r.rows, r.error_rows, r.absent_rows), (308, 28, 0));
}

/// Route P: over 30 dates of 2024 the distance is in [356000, 407000] km.
#[test]
fn distance_over_2024() {
    for month in 1_u32..=10 {
        for day in [1.0_f64, 11.0, 21.0] {
            let jd = julian_day(2024, month, day).unwrap();
            let m: MoonPosition = moon_position(jd).unwrap();
            assert!(
                (356_000.0..=407_000.0).contains(&m.distance),
                "month {month} day {day}: {}",
                m.distance
            );
        }
    }
}

/// Route P: `parallax` equals `asin(6378.14 / distance)` within `1e-15`.
#[test]
fn parallax_matches_asin_of_radius_over_distance() {
    for month in 1_u32..=10 {
        for day in [1.0_f64, 11.0, 21.0] {
            let jd = julian_day(2024, month, day).unwrap();
            let m = moon_position(jd).unwrap();
            let expected = (EARTH_EQUATORIAL_RADIUS_KM / m.distance).asin();
            let err = (m.parallax - expected).abs();
            assert!(
                err < 1e-15,
                "month {month} day {day}: err {err} parallax {} expected {expected}",
                m.parallax
            );
        }
    }
}

/// Route P: the longitude rises by 10 to 16 degrees over one day.
#[test]
fn longitude_rises_ten_to_sixteen_degrees_per_day() {
    for month in 1_u32..=10 {
        for day in [1.0_f64, 11.0, 21.0] {
            let a = moon_position(julian_day(2024, month, day).unwrap()).unwrap();
            let b = moon_position(julian_day(2024, month, day + 1.0).unwrap()).unwrap();
            let step = (b.longitude - a.longitude).rem_euclid(TAU);
            let deg = step * 180.0 / PI;
            assert!(
                (10.0..=16.0).contains(&deg),
                "month {month} day {day}: {deg}"
            );
        }
    }
}

/// Route P: `|latitude|` is at most 5.4 degrees.
#[test]
fn latitude_within_five_point_four_degrees() {
    let limit = 5.4 * PI / 180.0;
    for month in 1_u32..=10 {
        for day in [1.0_f64, 11.0, 21.0] {
            let jd = julian_day(2024, month, day).unwrap();
            let m = moon_position(jd).unwrap();
            assert!(
                m.latitude.abs() <= limit,
                "month {month} day {day}: {}",
                m.latitude
            );
        }
    }
}

/// Route P: a Julian day 400000 days after J2000.0 is `InvalidInput` named `jd_tt`.
#[test]
fn rejects_jd_outside_the_model_span() {
    assert!(matches!(
        moon_position(2_451_545.0 + 400_000.0),
        Err(Error::InvalidInput { name: "jd_tt", .. })
    ));
}
