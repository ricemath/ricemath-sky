//! Tests that pin boundary behaviour of the phase and eclipse searches.

use ricemath_sky::phases::{
    SolarEclipseKind, next_lunar_eclipse, next_solar_eclipse,
};

const J2000: f64 = 2_451_545.0;

#[test]
fn lunar_eclipse_search_is_strictly_after_the_start() {
    // Given the first lunar eclipse after J2000.0, when the search starts at its exact time,
    // then the answer is a later eclipse.
    let mut start = J2000;
    for _ in 0..40 {
        let e = next_lunar_eclipse(start).unwrap();
        assert!(e.jd_tt > start);
        assert!(e.penumbral_magnitude > 0.0);
        let again = next_lunar_eclipse(e.jd_tt).unwrap();
        assert!(again.jd_tt > e.jd_tt);
        assert!(again.penumbral_magnitude > 0.0);
        // Also start just before the eclipse: the same eclipse must be found again.
        let before = next_lunar_eclipse(e.jd_tt - 1.0e-6).unwrap();
        assert!((before.jd_tt - e.jd_tt).abs() < 1.0e-5);
        start = e.jd_tt;
    }
}

#[test]
fn solar_eclipse_search_is_strictly_after_the_start() {
    // Given a solar eclipse, when the search starts at its exact time, then a later one is found.
    let mut start = J2000;
    for _ in 0..4 {
        let e = next_solar_eclipse(start).unwrap();
        assert!(e.jd_tt > start);
        let again = next_solar_eclipse(e.jd_tt).unwrap();
        assert!(again.jd_tt > e.jd_tt);
        start = e.jd_tt;
    }
}

#[test]
fn solar_axis_distance_is_in_earth_radii() {
    // Given solar eclipses over several years, when the axis distance is read, then it is a
    // number of Earth radii (below 2), and it is below 1 exactly for a central eclipse.
    let mut start = J2000;
    let mut central = 0;
    for _ in 0..12 {
        let e = next_solar_eclipse(start).unwrap();
        assert!(e.axis_distance >= 0.0 && e.axis_distance < 2.0, "{}", e.axis_distance);
        match e.kind {
            SolarEclipseKind::Partial => assert!(e.axis_distance >= 1.0 - 1e-12),
            _ => {
                central += 1;
                assert!(e.axis_distance < 1.0);
            }
        }
        start = e.jd_tt;
    }
    assert!(central > 0);
}
