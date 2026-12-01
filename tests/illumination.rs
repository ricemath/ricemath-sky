//! Replay of the illumination rows and the route P properties of the phase angle, the
//! illuminated fraction and the position angle of the bright limb.

mod common;

use core::f64::consts::{PI, TAU};

use ricemath_sky::illumination::{bright_limb_angle, illuminated_fraction, phase_angle};

fn counts(r: common::Report) -> (usize, usize, usize) {
    (r.rows, r.error_rows, r.absent_rows)
}

#[test]
fn replay_phase_angle() {
    let r = common::replay("phase_angle", |_, a| phase_angle(a[0], a[1], a[2]));
    assert_eq!(counts(r), (35, 5, 0));
}

#[test]
fn replay_illuminated_fraction() {
    let r = common::replay("illuminated_fraction", |_, a| illuminated_fraction(a[0]));
    assert_eq!(counts(r), (14, 3, 0));
}

#[test]
fn replay_bright_limb_angle() {
    let r = common::replay("bright_limb_angle", |_, a| {
        bright_limb_angle(a[0], a[1], a[2], a[3])
    });
    assert_eq!(counts(r), (24, 4, 0));
}

/// Route P: the fraction is 1 at phase angle 0, below 1e-30 at pi and 1/2 at pi/2 (2 eps).
#[test]
fn illuminated_fraction_at_ends_and_quadrature() {
    let full = illuminated_fraction(0.0).unwrap();
    assert!((full - 1.0).abs() < 1e-15);
    let dark = illuminated_fraction(PI).unwrap();
    assert!(dark < 1e-30);
    let half = illuminated_fraction(PI / 2.0).unwrap();
    assert!((half - 0.5).abs() <= 2.0 * f64::EPSILON);
}

/// Route P: the illuminated fraction falls as the phase angle rises, including near pi.
#[test]
fn illuminated_fraction_falls() {
    let angles = [
        0.0,
        PI / 8.0,
        PI / 2.0,
        2.5,
        PI - 1e-3,
        PI - 1e-6,
        PI - 1e-9,
        PI,
    ];
    let mut prev = illuminated_fraction(angles[0]).unwrap();
    for &angle in &angles[1..] {
        let k = illuminated_fraction(angle).unwrap();
        assert!(k < prev, "{angle}: {k} >= {prev}");
        prev = k;
    }
}

/// Route P: with the Sun at 1.5e8 km the phase angle is within 0.003 rad of pi minus the
/// elongation, from a near Moon to a far Moon.
#[test]
fn phase_angle_near_supplement_of_elongation() {
    let sun_km = 150_000_000.0;
    for moon_km in [356_500.0, 384_400.0, 406_700.0] {
        for &elong in &[0.0, 0.1, 0.5, PI / 2.0, 2.0, 3.0, PI] {
            let i = phase_angle(elong, sun_km, moon_km).unwrap();
            let gap = (i - (PI - elong)).abs();
            assert!(gap < 0.003, "elong {elong} moon {moon_km}: gap {gap}");
        }
    }
}

/// Route P: the Sun at the mirror point turns the bright limb by pi (modulo 2 pi).
#[test]
fn bright_limb_turns_by_pi() {
    for &moon_ra in &[0.0, 1.2, 2.5, 4.0, 5.8] {
        let east = bright_limb_angle(moon_ra + 0.3, 0.1, moon_ra, 0.0).unwrap();
        let west = bright_limb_angle(moon_ra - 0.3, -0.1, moon_ra, 0.0).unwrap();
        let d = (west - east - PI).rem_euclid(TAU);
        assert!(d.min(TAU - d) < 1e-12, "ra {moon_ra}: {east} {west}");
    }
}
