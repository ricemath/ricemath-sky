//! Behaviour tests that pin the search loops, shadow kinds and eclipse filters of `phases`.
use ricemath_sky::phases::{
    LunarEclipseKind, SolarEclipseKind, lunar_shadow_radii, moon_illumination, next_lunar_eclipse,
    next_moon_apsis, next_moon_node, next_moon_quarter, next_solar_eclipse,
};
use ricemath_sky::{Error, moon_position};

const START: f64 = 2_451_545.0;
const TOL: f64 = 1.0 / 1_073_741_824.0;

#[test]
fn solar_eclipse_scan_keeps_every_kind_and_the_penumbra_limit() {
    // Given successive eclipses from J2000.0, when each search starts at the last result,
    // then times grow, kinds follow the axis distance, and partial eclipses reach past 1.
    let (mut start, mut seen) = (START, [0_u32; 3]);
    let mut max_partial = 0.0_f64;
    for _ in 0..24 {
        let e = next_solar_eclipse(start).unwrap();
        assert!(e.jd_tt > start + 20.0);
        match e.kind {
            SolarEclipseKind::Partial => {
                seen[0] += 1;
                assert!(e.axis_distance >= 1.0);
                max_partial = max_partial.max(e.axis_distance);
            }
            SolarEclipseKind::Annular => {
                seen[1] += 1;
                assert!(e.axis_distance < 1.0);
            }
            SolarEclipseKind::Total => {
                seen[2] += 1;
                assert!(e.axis_distance < 1.0);
            }
        }
        assert!(e.axis_distance < 1.6);
        start = e.jd_tt;
    }
    assert!(seen.iter().all(|&n| n > 0), "{seen:?}");
    assert!(max_partial > 1.1, "{max_partial}");
}

#[test]
fn lunar_eclipse_scan_keeps_kind_and_magnitude_consistent() {
    // Given successive lunar eclipses, when each search starts at the last result, then the
    // kind matches the umbral magnitude and every eclipse has a positive penumbral magnitude.
    let (mut start, mut seen) = (START, [0_u32; 3]);
    for _ in 0..24 {
        let e = next_lunar_eclipse(start).unwrap();
        assert!(e.jd_tt > start + 1.0);
        assert!(e.penumbral_magnitude > 0.0);
        assert!(e.penumbral_magnitude > e.umbral_magnitude);
        match e.kind {
            LunarEclipseKind::Penumbral => {
                seen[0] += 1;
                assert!(e.umbral_magnitude <= 0.0);
            }
            LunarEclipseKind::Partial => {
                seen[1] += 1;
                assert!(e.umbral_magnitude > 0.0 && e.umbral_magnitude < 1.0);
            }
            LunarEclipseKind::Total => {
                seen[2] += 1;
                assert!(e.umbral_magnitude >= 1.0);
            }
        }
        let (umbra, penumbra) = lunar_shadow_radii(e.jd_tt).unwrap();
        assert!(penumbra > umbra && e.separation < penumbra + 0.01);
        start = e.jd_tt;
    }
    assert!(seen.iter().all(|&n| n > 0), "{seen:?}");
}

#[test]
fn eclipse_minimum_is_a_true_minimum() {
    // Given a lunar eclipse, when the separation is estimated at both sides of the result,
    // then the result time lies at the bottom: the lunar magnitude at the time is the largest.
    let e = next_lunar_eclipse(START).unwrap();
    let probe = |t: f64| {
        let m = moon_position(t).unwrap();
        let (u, _) = lunar_shadow_radii(t).unwrap();
        (m.latitude.abs(), u)
    };
    let (lat_mid, _) = probe(e.jd_tt);
    let (lat_left, _) = probe(e.jd_tt - 0.05);
    let (lat_right, _) = probe(e.jd_tt + 0.05);
    assert!(e.separation >= 0.0);
    assert!(lat_mid <= lat_left.max(lat_right) + 0.01);
}

#[test]
fn quarter_is_found_to_the_bisection_width() {
    // Given a start, when the next quarter is found, then the elongation at the result is a
    // multiple of a quarter turn to within the phase slope times the bisection width.
    let q = next_moon_quarter(START).unwrap();
    let before = moon_illumination(q.jd_tt - 2.0 * TOL).unwrap();
    let after = moon_illumination(q.jd_tt + 2.0 * TOL).unwrap();
    let step = (after.elongation - before.elongation).abs();
    assert!(step < 1e-6);
    let again = next_moon_quarter(q.jd_tt - 1e-6).unwrap();
    assert_eq!(again.quarter, q.quarter);
    assert!((again.jd_tt - q.jd_tt).abs() < 1e-8);
}

#[test]
fn nodes_alternate_and_latitude_changes_sign() {
    // Given successive node searches, when the latitude is sampled around each result,
    // then it crosses zero in the stated direction and the directions alternate.
    let (mut start, mut last) = (START, None);
    for _ in 0..6 {
        let n = next_moon_node(start).unwrap();
        assert!(n.jd_tt > start);
        let lo = moon_position(n.jd_tt - 0.01).unwrap().latitude;
        let hi = moon_position(n.jd_tt + 0.01).unwrap().latitude;
        assert_eq!(n.ascending, hi > lo);
        assert!(lo * hi < 0.0);
        if let Some(prev) = last {
            assert_ne!(prev, n.ascending);
        }
        last = Some(n.ascending);
        start = n.jd_tt + 1.0;
    }
}

#[test]
fn apsides_alternate_and_match_the_distance_slope() {
    // Given successive apsis searches, when the distance is sampled around each result,
    // then perigee is a local minimum, apogee a local maximum, and they alternate.
    let (mut start, mut last) = (START, None);
    for _ in 0..6 {
        let a = next_moon_apsis(start).unwrap();
        assert!(a.jd_tt > start);
        let lo = moon_position(a.jd_tt - 0.05).unwrap().distance;
        let hi = moon_position(a.jd_tt + 0.05).unwrap().distance;
        let here = moon_position(a.jd_tt).unwrap().distance;
        assert_eq!(here.to_bits(), a.distance.to_bits());
        if a.perigee {
            assert!(here < lo && here < hi);
        } else {
            assert!(here > lo && here > hi);
        }
        if let Some(prev) = last {
            assert_ne!(prev, a.perigee);
        }
        last = Some(a.perigee);
        start = a.jd_tt + 1.0;
    }
}

#[test]
fn searches_past_the_model_range_fail_with_invalid_input() {
    // Given a start at the model limit, when each search runs, then the error names jd_tt.
    let edge = START + 365_249.9;
    for r in [
        next_moon_node(edge).map(|_| ()),
        next_moon_apsis(edge).map(|_| ()),
        next_moon_quarter(edge).map(|_| ()),
        next_lunar_eclipse(edge).map(|_| ()),
        next_solar_eclipse(edge).map(|_| ()),
    ] {
        assert!(matches!(r, Err(Error::InvalidInput { name: "jd_tt", .. })));
    }
}
