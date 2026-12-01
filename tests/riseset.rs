//! Replay and property tests of the rise, transit and set search.

mod common;

use ricemath_sky::Error;
use ricemath_sky::frames::greenwich_apparent_sidereal_time;
use ricemath_sky::riseset::{BodyState, DayEvents, rise_transit_set};

fn counts(r: common::Report) -> (usize, usize, usize) {
    (r.rows, r.error_rows, r.absent_rows)
}

#[test]
fn replay_rise_transit_set() {
    let r = common::replay_events("rise_transit_set", |v, a| {
        rise_transit_set(a[0], a[1], a[2], a[3], |_| {
            Ok(BodyState {
                right_ascension: a[4],
                declination: a[5],
                standard_altitude: a[6],
            })
        })
        .map(|e| match v {
            "rise" => e.rise,
            "transit" => e.transit,
            _ => e.set,
        })
    });
    assert_eq!(counts(r), (96, 24, 20));
}

/// Events of one fixed equatorial body (declination 0, standard altitude 0).
fn equator_day(start: f64, right_ascension: f64) -> DayEvents {
    rise_transit_set(start, 0.0, 0.0, 0.0, move |_| {
        Ok(BodyState {
            right_ascension,
            declination: 0.0,
            standard_altitude: 0.0,
        })
    })
    .unwrap()
}

/// Right ascension that puts the hour angle at 2.5 rad at `start` (the body is down).
fn ra_down_at(start: f64) -> f64 {
    greenwich_apparent_sidereal_time(start, start).unwrap() - 2.5
}

/// Route P: on the equator, declination 0 and standard altitude 0, the body is up for half
/// of a sidereal day.
#[test]
fn equator_is_up_for_half_a_sidereal_day() {
    let start = 2_451_545.0;
    let events = equator_day(start, ra_down_at(start));
    let rise = events.rise.expect("rise");
    let set = events.set.expect("set");
    let half = 0.5 / 1.002_737_909_35;
    let up = set - rise;
    assert!((up - half).abs() < 1e-6, "{up}");
}

/// Route P: the upper transit of one pass falls between the rise and the set.
#[test]
fn transit_is_between_rise_and_set() {
    let start = 2_451_545.0;
    let events = equator_day(start, ra_down_at(start));
    let rise = events.rise.expect("rise");
    let transit = events.transit.expect("transit");
    let set = events.set.expect("set");
    assert!(rise < transit && transit < set);
}

/// Route P: declination 1.4 seen from latitude 1.0 never crosses the horizon.
#[test]
fn circumpolar_has_transit_only() {
    let events: DayEvents = rise_transit_set(2_451_545.0, 0.0, 1.0, 0.0, |_| {
        Ok(BodyState {
            right_ascension: 0.0,
            declination: 1.4,
            standard_altitude: 0.0,
        })
    })
    .unwrap();
    assert!(events.rise.is_none());
    assert!(events.set.is_none());
    assert!(events.transit.is_some());
}

/// Route P: the rise on the next day is one mean sidereal day after today's rise.
#[test]
fn next_day_comes_one_sidereal_day_later() {
    let start = 2_451_545.0;
    let right_ascension = ra_down_at(start);
    let today = equator_day(start, right_ascension);
    let tomorrow = equator_day(start + 1.0, right_ascension);
    let gap = tomorrow.rise.expect("rise") - today.rise.expect("rise");
    assert!((gap - 0.997_27).abs() < 1e-6, "{gap}");
}

/// Route P: an error from the body function is returned as it is.
#[test]
fn body_error_is_returned() {
    let got = rise_transit_set(2_451_545.0, 0.0, 0.0, 0.0, |_| {
        Err(Error::NoValue {
            reason: "body failed",
        })
    });
    assert!(matches!(
        got,
        Err(Error::NoValue {
            reason: "body failed",
        })
    ));
}
