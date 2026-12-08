//! Tests that pin the distance scaling of `illumination::phase_angle`.
//!
//! The reference values come from exact mathematics. When `moon` is the rounded product
//! `sun * cos(e)`, the unscaled denominator `moon - sun * cos(e)` is exactly zero, so the phase
//! angle is `atan2(y, 0)` with `y > 0`, which is `pi / 2` exactly. A path that divides both
//! distances by the larger one rounds the quotient `moon / sun` and the denominator is then
//! not zero in general, so the result moves away from `pi / 2` by about `ulp / sin(e)`.
use core::f64::consts::{FRAC_PI_2, PI};
use ricemath_sky::illumination::phase_angle;

const ELONGATIONS: [f64; 6] = [1.0e-4, 2.0e-4, 3.0e-4, 5.0e-4, 7.0e-4, 1.1e-3];

/// Returns the phase angle for a Moon distance that makes the unscaled denominator zero.
fn zero_denominator(e: f64, sun: f64) -> f64 {
    let moon = sun * libm::cos(e);
    phase_angle(e, sun, moon).unwrap()
}

#[test]
fn ordinary_distances_keep_the_unscaled_arithmetic() {
    // Given distances between 1e-100 and 1e100, when the denominator is exactly zero,
    // then the phase angle is exactly pi / 2 (no scaling of the distances).
    for e in ELONGATIONS {
        for sun in [3.0, 7.0, 11.0, 13.0, 149_597_870.7, 384_400.0, 1.0e50] {
            assert_eq!(
                zero_denominator(e, sun).to_bits(),
                FRAC_PI_2.to_bits(),
                "e {e} sun {sun}"
            );
        }
    }
}

#[test]
fn scale_exactly_at_the_upper_limit_is_not_scaled() {
    // Given the larger distance exactly 1e100, when the denominator is exactly zero,
    // then the phase angle is exactly pi / 2: the limit itself is not scaled.
    for e in ELONGATIONS {
        assert_eq!(
            zero_denominator(e, 1.0e100).to_bits(),
            FRAC_PI_2.to_bits(),
            "e {e}"
        );
    }
}

#[test]
fn scale_exactly_at_the_lower_limit_is_not_scaled() {
    // Given the larger distance exactly 1e-100, when the denominator is exactly zero,
    // then the phase angle is exactly pi / 2: the limit itself is not scaled.
    for e in ELONGATIONS {
        assert_eq!(
            zero_denominator(e, 1.0e-100).to_bits(),
            FRAC_PI_2.to_bits(),
            "e {e}"
        );
    }
}

#[test]
fn far_sun_and_near_moon_scale_by_the_larger_distance() {
    // Given sun 1e300 and moon 1e-300, when the phase angle is computed, then it is
    // pi - e to rounding: the Moon is at the geocentre on this scale. Scaling by the smaller
    // distance would overflow the Sun distance to infinity.
    for e in [0.5, 1.0, 2.0] {
        let i = phase_angle(e, 1.0e300, 1.0e-300).unwrap();
        assert!((i - (PI - e)).abs() < 1.0e-15, "e {e}: {i}");
    }
}

#[test]
fn tiny_distances_are_scaled_up() {
    // Given sun 1e-300, moon 2e-300 and elongation 1e-20, when the phase angle is computed,
    // then it is 1e-20 to a relative 1e-12 (exact: atan2(sin e, 2 - cos e) = e to 1e-40).
    // Without scaling, sun * sin(e) is a subnormal number with about three digits.
    let i = phase_angle(1.0e-20, 1.0e-300, 2.0e-300).unwrap();
    assert!((i - 1.0e-20).abs() < 1.0e-32, "{i}");
}
