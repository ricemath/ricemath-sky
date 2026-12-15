//! Crate-internal angle helpers. All transcendental math of the crate goes through `libm`.
//!
//! Citation: source: none (no external source text was read); locator: missing; read: none.

use core::f64::consts::{PI, TAU};

/// Degrees to radians, with the whole turns removed first: `fmod(x, 360) * pi / 180` (the
/// remainder is exact, so a large argument of a series keeps its accuracy).
pub(crate) fn deg_to_rad(x: f64) -> f64 {
    libm::fmod(x, 360.0) * (PI / 180.0)
}

/// An angle in radians reduced to `[0, 2 pi)`.
pub(crate) fn wrap_tau(x: f64) -> f64 {
    let mut r = libm::fmod(x, TAU);
    if r < 0.0 {
        r += TAU;
    }
    if r >= TAU { r - TAU } else { r }
}

#[cfg(test)]
mod tests {
    use super::{deg_to_rad, wrap_tau};
    use core::f64::consts::{PI, TAU};

    #[test]
    fn helpers() {
        assert!(libm::fabs(deg_to_rad(540.0) - PI) <= 4.0 * f64::EPSILON);
        assert!(libm::fabs(deg_to_rad(-90.0) + PI / 2.0) <= 4.0 * f64::EPSILON);
        assert!(libm::fabs(wrap_tau(-PI / 2.0) - 1.5 * PI) <= 8.0 * f64::EPSILON);
        assert!(wrap_tau(-1e-300) < TAU);
        assert!(wrap_tau(TAU) < 1e-15);
    }
}

#[cfg(test)]
mod mutation_tests {
    #[test]
    fn wrapping_preserves_negative_zero_bits() {
        // Given -0 and negative full turns, wrapping preserves the remainder's sign.
        for angle in [-0.0, -core::f64::consts::TAU] {
            assert_eq!(super::wrap_tau(angle).to_bits(), (-0.0_f64).to_bits());
        }
    }
}
