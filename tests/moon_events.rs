//! Replay and property tests of moonrise, lunar transit and moonset.

mod common;

use core::f64::consts::PI;

use ricemath_sky::moon_events::moon_rise_set;
use ricemath_sky::riseset::DayEvents;
use ricemath_sky::time::{delta_t, julian_day};

/// The events at 51.48 N, longitude 0, in the UT1 day `offset` days after 2024 January 1.
fn greenwich_2024(offset: u32) -> DayEvents {
    let start = julian_day(2024, 1, 1.0).unwrap() + f64::from(offset);
    let dt = delta_t(2024.0).unwrap();
    moon_rise_set(start, dt, 51.48 * PI / 180.0, 0.0).unwrap()
}

#[test]
fn replay_moon_rise_set() {
    let r = common::replay_events("moon_rise_set", |v, a| {
        moon_rise_set(a[0], a[1], a[2], a[3]).map(|e| match v {
            "rise" => e.rise,
            "transit" => e.transit,
            _ => e.set,
        })
    });
    assert_eq!((r.rows, r.error_rows, r.absent_rows), (144, 12, 16));
}

/// Route P: on 10 consecutive days the transit comes 0.6 h to 1.2 h later each day.
#[test]
fn transit_comes_later_each_day() {
    let transits: Vec<f64> = (0..10)
        .map(|d| greenwich_2024(d).transit.expect("transit"))
        .collect();
    for pair in transits.windows(2) {
        let delay_hours = (pair[1] - pair[0] - 1.0) * 24.0;
        assert!((0.6..=1.2).contains(&delay_hours), "{delay_hours}");
    }
}

/// Route P: in 2024 January at 51.48 N some day has no moonrise.
#[test]
fn some_day_of_january_has_no_moonrise() {
    assert!((0..31).any(|d| greenwich_2024(d).rise.is_none()));
}

/// Route P: when the rise, the transit and the set are in the same pass (the rise is before
/// the set), the transit is between them.
#[test]
fn rise_transit_set_of_one_pass_are_ordered() {
    let mut passes = 0;
    for d in 0..31 {
        let e = greenwich_2024(d);
        let all = e.rise.zip(e.transit).zip(e.set);
        if let Some(((rise, transit), set)) = all.filter(|&((rise, _), set)| rise < set) {
            passes += 1;
            assert!(rise < transit && transit < set, "day {d}: {e:?}");
        }
    }
    assert!(passes > 0);
}
