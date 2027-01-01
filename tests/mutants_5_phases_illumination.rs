//! Tests that pin the distance scaling of `illumination::phase_angle`.
//!
//! Near conjunction the unscaled denominator uses the half-angle identity.
//! A distance made with a rounded cosine does not make the mathematical denominator
//! exactly zero. Compare exact result bits with the stable unscaled arithmetic to
//! pin the scaling thresholds; independent high-precision correctness is checked in
//! `sverif::conjunction_oracle_points`.
use core::f64::consts::PI;
use ricemath_sky::illumination::phase_angle;

const ELONGATIONS: [f64; 6] = [1.0e-4, 2.0e-4, 3.0e-4, 5.0e-4, 7.0e-4, 1.1e-3];

/// Returns the phase angle for a near-conjunction rounded-cosine distance.
fn zero_denominator(e: f64, sun: f64) -> f64 {
    let moon = sun * libm::cos(e);
    phase_angle(e, sun, moon).unwrap()
}

/// Stable unscaled triangle arithmetic, without the production scaling branches.
fn unscaled_reference(e: f64, sun: f64) -> f64 {
    let moon = sun * libm::cos(e);
    let half = libm::sin(e / 2.0);
    libm::atan2(sun * libm::sin(e), (moon - sun) + sun * (2.0 * half * half))
}

#[test]
fn ordinary_distances_keep_the_unscaled_arithmetic() {
    // Given ordinary distances, when conjunction needs stable subtraction,
    // then the stable unscaled result is retained bit for bit.
    for e in ELONGATIONS {
        for sun in [3.0, 7.0, 11.0, 13.0, 149_597_870.7, 384_400.0, 1.0e50] {
            assert_eq!(
                zero_denominator(e, sun).to_bits(),
                unscaled_reference(e, sun).to_bits(),
                "e {e} sun {sun}"
            );
        }
    }
}

#[test]
fn scale_exactly_at_the_upper_limit_is_not_scaled() {
    // Given the larger distance exactly 1e100, then the stable result is unscaled.
    for e in ELONGATIONS {
        assert_eq!(
            zero_denominator(e, 1.0e100).to_bits(),
            unscaled_reference(e, 1.0e100).to_bits(),
            "e {e}"
        );
    }
}

#[test]
fn scale_exactly_at_the_lower_limit_is_not_scaled() {
    // Given the larger distance exactly 1e-100, then the stable result is unscaled.
    for e in ELONGATIONS {
        assert_eq!(
            zero_denominator(e, 1.0e-100).to_bits(),
            unscaled_reference(e, 1.0e-100).to_bits(),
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
