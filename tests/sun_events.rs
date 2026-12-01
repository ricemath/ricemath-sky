//! Replay and property tests of sunrise, solar transit, sunset and twilight.

mod common;

use core::f64::consts::PI;

use ricemath_sky::sun_events::{Twilight, sun_rise_set, twilight};
use ricemath_sky::time::{delta_t, julian_day};

fn counts(r: common::Report) -> (usize, usize, usize) {
    (r.rows, r.error_rows, r.absent_rows)
}

/// A fraction of a day equal to `m` minutes.
fn minutes(m: f64) -> f64 {
    m / 1_440.0
}

/// The UT1 day start (0 h), the delta T of that calendar year, and the latitude in radians.
fn day(year: i32, month: u32, day_of_month: f64, latitude_deg: f64) -> (f64, f64, f64) {
    let start = julian_day(year, month, day_of_month).unwrap();
    let dt = delta_t(f64::from(year)).unwrap();
    (start, dt, latitude_deg * PI / 180.0)
}

#[test]
fn replay_sun_rise_set() {
    let r = common::replay_events("sun_rise_set", |v, a| {
        sun_rise_set(a[0], a[1], a[2], a[3]).map(|e| match v {
            "rise" => e.rise,
            "transit" => e.transit,
            _ => e.set,
        })
    });
    assert_eq!(counts(r), (117, 12, 28));
}

#[test]
fn replay_twilight() {
    let r = common::replay_events("twilight", |v, a| {
        let (kind_name, field) = v.split_once('/').expect("kind/field");
        let kind = match kind_name {
            "civil" => Twilight::Civil,
            "nautical" => Twilight::Nautical,
            "astronomical" => Twilight::Astronomical,
            _ => panic!("unknown twilight kind {kind_name}"),
        };
        twilight(a[0], a[1], a[2], a[3], kind).map(|e| match field {
            "rise" => e.rise,
            "transit" => e.transit,
            _ => e.set,
        })
    });
    assert_eq!(counts(r), (327, 12, 76));
}

/// Route P: at 51.48 N on 2024 June 21, dawn precedes sunrise, noon and sunset, then dusk.
#[test]
fn june_solstice_dawn_before_dusk() {
    let (start, dt, lat) = day(2024, 6, 21.0, 51.48);
    let astronomical = twilight(start, dt, lat, 0.0, Twilight::Astronomical).unwrap();
    let nautical = twilight(start, dt, lat, 0.0, Twilight::Nautical).unwrap();
    let civil = twilight(start, dt, lat, 0.0, Twilight::Civil).unwrap();
    let sun = sun_rise_set(start, dt, lat, 0.0).unwrap();
    let nautical_dawn = nautical.rise.expect("nautical dawn");
    let civil_dawn = civil.rise.expect("civil dawn");
    let rise = sun.rise.expect("sunrise");
    let transit = sun.transit.expect("transit");
    let set = sun.set.expect("sunset");
    let civil_dusk = civil.set.expect("civil dusk");
    if let Some(astronomical_dawn) = astronomical.rise {
        assert!(astronomical_dawn < nautical_dawn);
    }
    assert!(nautical_dawn < civil_dawn);
    assert!(civil_dawn < rise);
    assert!(rise < transit);
    assert!(transit < set);
    assert!(set < civil_dusk);
}

/// Route P: on the equator on 2024 March 20 the day length is 12 h 7 min, within 3 min.
#[test]
fn equator_equinox_day_length() {
    let (start, dt, lat) = day(2024, 3, 20.0, 0.0);
    let sun = sun_rise_set(start, dt, lat, 0.0).unwrap();
    let length = sun.set.expect("sunset") - sun.rise.expect("sunrise");
    let want = 12.0 / 24.0 + minutes(7.0);
    assert!((length - want).abs() < minutes(3.0), "{length}");
}

/// Route P: at 78.2 N on 2024 December 21 there is no sunrise and no sunset.
#[test]
fn polar_night_has_no_sunrise() {
    let (start, dt, lat) = day(2024, 12, 21.0, 78.2);
    let sun = sun_rise_set(start, dt, lat, 0.0).unwrap();
    assert!(sun.rise.is_none());
    assert!(sun.set.is_none());
}

/// Route P: at longitude 0 the solar transit is within 17 minutes of 12 h UT.
#[test]
fn transit_near_noon_at_greenwich() {
    let samples = [
        (2024, 6_u32, 21.0, 51.48),
        (2024, 3, 20.0, 0.0),
        (2024, 12, 21.0, 78.2),
    ];
    for (year, month, day_of_month, latitude_deg) in samples {
        let (start, dt, lat) = day(year, month, day_of_month, latitude_deg);
        let transit = sun_rise_set(start, dt, lat, 0.0)
            .unwrap()
            .transit
            .expect("transit");
        assert!(
            (transit - (start + 0.5)).abs() < minutes(17.0),
            "{year}-{month}-{day_of_month}"
        );
    }
}
