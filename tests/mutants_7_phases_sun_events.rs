//! Tests for sequence and boundary behaviour of `phases`, `sun_events`, `illumination` and `sun`.
use core::f64::consts::{FRAC_PI_6, PI, TAU};
use ricemath_sky::phases::next_solar_eclipse;
use ricemath_sky::sun_events::next_solar_longitude;
use ricemath_sky::{Quarter, next_moon_quarter, phase_angle, sun_position};

const START: f64 = 2_451_545.0;

#[test]
fn quarters_follow_in_cycle_order() {
    // Given J2000.0, when quarters are chained, then each follows the previous in order.
    let order = [
        Quarter::New,
        Quarter::FirstQuarter,
        Quarter::Full,
        Quarter::LastQuarter,
    ];
    let first = next_moon_quarter(START).unwrap();
    let start = order.iter().position(|q| *q == first.quarter).unwrap();
    let mut prev = first.jd_tt;
    for i in 1..9 {
        let q = next_moon_quarter(prev + 1e-3).unwrap();
        assert_eq!(q.quarter, order[(start + i) % 4]);
        let gap = q.jd_tt - prev;
        assert!(gap > 6.0 && gap < 9.0, "gap {gap}");
        prev = q.jd_tt;
    }
}

#[test]
fn solar_longitude_search_hits_the_target() {
    // Given twelve targets, when the next crossing is found, then it is within a year and the
    // Sun is at the target within 1e-6 rad.
    for k in 0..12 {
        let target = f64::from(k) * FRAC_PI_6;
        let t = next_solar_longitude(START, target).unwrap();
        assert!(t > START && t - START <= 366.0);
        let l = sun_position(t).unwrap().apparent_longitude;
        let mut d = (l - target).rem_euclid(TAU);
        if d > PI {
            d -= TAU;
        }
        assert!(d.abs() < 1e-6, "k {k} d {d}");
    }
}

#[test]
fn phase_angle_at_equal_distances_is_finite_and_in_range() {
    // Given equal Sun and Moon distances, when the phase angle is found, then it is in (0, pi).
    for e in [0.3, 1.0, 2.0, 3.0] {
        let a = phase_angle(e, 1.0e8, 1.0e8).unwrap();
        assert!(a > 0.0 && a < PI);
    }
}

#[test]
fn solar_eclipse_axis_distance_is_in_earth_radii() {
    // Given successive starts, when the next solar eclipse is found, then the axis distance is
    // below 1.6 Earth radii and not negative.
    let mut t = START;
    for _ in 0..6 {
        let e = next_solar_eclipse(t).unwrap();
        assert!(e.axis_distance >= 0.0 && e.axis_distance < 1.6);
        assert!(e.jd_tt > t);
        t = e.jd_tt + 1.0;
    }
}
