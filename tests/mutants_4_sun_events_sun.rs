//! Given the mutants of `src/sun_events.rs` and `src/sun.rs` that no test kills, these tests
//! check the code facts that make them equivalent (see `docs/mutants/4-sun-events-sun.md`).

use core::f64::consts::{PI, TAU};
use ricemath_sky::constants::{J2000, JD_SPAN};
use ricemath_sky::sun::{equation_of_time, sun_position};
use ricemath_sky::sun_events::next_solar_longitude;

/// Given epochs across the whole model range, the apparent solar longitude moves forward
/// by less than 0.02 rad in one day, so a bracket with `ra < 0 <= rb` has `rb - ra < 1`.
#[test]
fn daily_longitude_step_is_small_over_model_range() {
    let mut jd = J2000 - JD_SPAN;
    while jd + 1.0 < J2000 + JD_SPAN {
        let a = sun_position(jd).unwrap().apparent_longitude;
        let b = sun_position(jd + 1.0).unwrap().apparent_longitude;
        let step = (b - a).rem_euclid(TAU);
        assert!(step > 0.0 && step < 0.02, "jd {jd}: step {step}");
        jd += 487.3;
    }
}

/// Given epochs across the whole model range, the equation of time stays far from `+-pi`,
/// so the branch `e > PI` never meets `e == PI`.
#[test]
fn equation_of_time_is_far_from_pi_over_model_range() {
    let mut jd = J2000 - JD_SPAN;
    while jd < J2000 + JD_SPAN {
        let e = equation_of_time(jd).unwrap();
        assert!(e.abs() < 0.1, "jd {jd}: e {e}");
        assert!(e.abs() < PI);
        jd += 97.13;
    }
}

/// Given starts across the model range and four targets, each crossing is later than the
/// start by at most one year, and its residual is below the bisection resolution.
#[test]
fn next_crossing_over_model_range() {
    for i in -9..=9 {
        let start = J2000 + f64::from(i) * 39_000.0;
        for target in [0.0, PI / 2.0, PI, 3.0 * PI / 2.0] {
            let next = next_solar_longitude(start, target).unwrap();
            assert!(next > start && next - start < 367.0);
            let angle = sun_position(next).unwrap().apparent_longitude;
            let residual = (angle - target + PI).rem_euclid(TAU) - PI;
            assert!(
                residual.abs() < 1e-9,
                "start {start} target {target}: {residual}"
            );
        }
    }
}
