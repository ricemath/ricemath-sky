//! Observable boundary behavior of the rise/set and solar longitude searches.

use core::f64::consts::{FRAC_PI_2, PI};
use ricemath_sky::frames::greenwich_apparent_sidereal_time;
use ricemath_sky::{BodyState, Error, rise_transit_set};

const START: f64 = 2_451_545.0;

fn tracking_body(t: f64, h: f64, altitude: f64) -> Result<BodyState, Error> {
    Ok(BodyState {
        right_ascension: greenwich_apparent_sidereal_time(t, t)? - h,
        declination: 0.0,
        standard_altitude: altitude,
    })
}

#[test]
fn zero_altitude_at_left_endpoint_is_not_a_rise() -> Result<(), Error> {
    // Given a body on the threshold then above it, no negative-to-positive crossing exists.
    let events = rise_transit_set(START, 0.0, 0.0, 0.0, |t| {
        tracking_body(t, 0.0, if t == START { FRAC_PI_2 } else { 0.0 })
    })?;
    assert_eq!(events.rise, None);
    Ok(())
}

#[test]
fn constant_threshold_has_no_set_or_transit() -> Result<(), Error> {
    // Given altitude residual and hour angle exactly zero, neither event crosses a sign.
    let events = rise_transit_set(START, 0.0, 0.0, 0.0, |t| tracking_body(t, 0.0, FRAC_PI_2))?;
    assert_eq!(events.set, None);
    assert_eq!(events.transit, None);
    Ok(())
}

#[test]
fn large_hour_angle_jump_is_not_upper_transit() -> Result<(), Error> {
    // Given a jump exceeding pi, changing signs does not bracket the upper transit.
    let events = rise_transit_set(START, 0.0, 0.0, 0.0, |t| {
        tracking_body(t, if t == START { -2.0 } else { 2.0 }, PI)
    })?;
    assert_eq!(events.transit, None);
    Ok(())
}

#[test]
fn exactly_half_turn_jump_is_not_upper_transit() -> Result<(), Error> {
    // Given a jump of exactly pi, the strict anti-discontinuity bound excludes it.
    let longitude = -greenwich_apparent_sidereal_time(START, START)?;
    let events = rise_transit_set(START, 0.0, 0.0, longitude, |t| {
        let sidereal = greenwich_apparent_sidereal_time(t, t)?;
        Ok(BodyState {
            right_ascension: longitude + sidereal - if t == START { -FRAC_PI_2 } else { FRAC_PI_2 },
            declination: 0.0,
            standard_altitude: PI,
        })
    })?;
    assert_eq!(events.transit, None);
    Ok(())
}
