//! The `_u` and `_propagate` forms of `moon_illumination`, `lunar_shadow_radii` and
//! `next_moon_quarter`: bits of the value, zero `std_dev` for exact inputs, the gradient
//! against a central difference of the plain function, and the jump near the start day.

use ricemath_sky::phases::{
    lunar_shadow_radii, lunar_shadow_radii_propagate, lunar_shadow_radii_u, moon_illumination,
    moon_illumination_propagate, moon_illumination_u, next_moon_quarter,
    next_moon_quarter_propagate, next_moon_quarter_u,
};
use ricemath_sky::uncertain::Measured;

const JD: f64 = 2_459_000.25;
const H: f64 = 1e-4;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6 * (1.0 + b.abs())
}

#[test]
fn moon_illumination_bits_and_gradient() {
    let p = moon_illumination(JD).unwrap();
    let u = moon_illumination_u(Measured::exact(JD)).unwrap();
    assert_eq!(
        u.elongation.unwrap().value.to_bits(),
        p.elongation.to_bits()
    );
    assert_eq!(
        u.phase_angle.unwrap().value.to_bits(),
        p.phase_angle.to_bits()
    );
    assert_eq!(
        u.illuminated_fraction.unwrap().value.to_bits(),
        p.illuminated_fraction.to_bits()
    );
    assert_eq!(u.elongation.unwrap().std_dev, 0.0);
    let g = moon_illumination_propagate([JD], [1e-4], None).unwrap();
    let (a, b) = (
        moon_illumination(JD - H).unwrap(),
        moon_illumination(JD + H).unwrap(),
    );
    assert!(close(
        g[0].unwrap().gradient[0],
        (b.elongation - a.elongation) / (2.0 * H)
    ));
    assert!(close(
        g[1].unwrap().gradient[0],
        (b.phase_angle - a.phase_angle) / (2.0 * H)
    ));
    assert!(close(
        g[2].unwrap().gradient[0],
        (b.illuminated_fraction - a.illuminated_fraction) / (2.0 * H)
    ));
    assert!(g[2].unwrap().output.std_dev > 0.0);
}

#[test]
fn shadow_radii_bits_and_gradient() {
    let (um, pe) = lunar_shadow_radii(JD).unwrap();
    let u = lunar_shadow_radii_u(Measured::exact(JD)).unwrap();
    assert_eq!(u.umbra.unwrap().value.to_bits(), um.to_bits());
    assert_eq!(u.penumbra.unwrap().value.to_bits(), pe.to_bits());
    let g = lunar_shadow_radii_propagate([JD], [1e-4], None).unwrap();
    let (a, b) = (
        lunar_shadow_radii(JD - 1e-2).unwrap(),
        lunar_shadow_radii(JD + 1e-2).unwrap(),
    );
    assert!(close(g[0].unwrap().gradient[0], (b.0 - a.0) / 2e-2));
    assert!(close(g[1].unwrap().gradient[0], (b.1 - a.1) / 2e-2));
}

#[test]
fn next_moon_quarter_bits_zero_slope_and_jump() {
    let p = next_moon_quarter(JD).unwrap();
    let u = next_moon_quarter_u(Measured::new(JD, 1e-3).unwrap()).unwrap();
    assert_eq!(u.jd_tt.value.to_bits(), p.jd_tt.to_bits());
    assert_eq!(u.quarter, p.quarter);
    assert_eq!(u.jd_tt.std_dev, 0.0);
    let g = next_moon_quarter_propagate([JD], [1e-3], None).unwrap();
    assert_eq!(g.gradient[0], 0.0);
    let near = Measured::new(p.jd_tt - 1e-3, 1e-2).unwrap();
    assert!(next_moon_quarter_u(near).is_err());
}

#[test]
fn searched_events_bits_zero_slope_and_jump() {
    use ricemath_sky::phases::{
        next_lunar_eclipse, next_lunar_eclipse_propagate, next_lunar_eclipse_u, next_moon_apsis,
        next_moon_apsis_propagate, next_moon_apsis_u, next_moon_node, next_moon_node_propagate,
        next_moon_node_u, next_solar_eclipse, next_solar_eclipse_propagate, next_solar_eclipse_u,
    };
    // Given a start day, when each _u runs, then the value has the plain bits and std_dev is 0.
    let m = Measured::new(JD, 1e-3).unwrap();
    let a = next_moon_apsis(JD).unwrap();
    let au = next_moon_apsis_u(m).unwrap();
    assert_eq!(au.jd_tt.value.to_bits(), a.jd_tt.to_bits());
    assert_eq!(au.distance.value.to_bits(), a.distance.to_bits());
    assert_eq!((au.jd_tt.std_dev, au.distance.std_dev), (0.0, 0.0));
    let n = next_moon_node(JD).unwrap();
    let nu = next_moon_node_u(m).unwrap();
    assert_eq!(nu.jd_tt.value.to_bits(), n.jd_tt.to_bits());
    assert_eq!(nu.ascending, n.ascending);
    let l = next_lunar_eclipse(JD).unwrap();
    let lu = next_lunar_eclipse_u(m).unwrap();
    assert_eq!(lu.jd_tt.value.to_bits(), l.jd_tt.to_bits());
    assert_eq!(
        lu.umbral_magnitude.value.to_bits(),
        l.umbral_magnitude.to_bits()
    );
    assert_eq!(lu.penumbral_magnitude.std_dev, 0.0);
    let s = next_solar_eclipse(JD).unwrap();
    let su = next_solar_eclipse_u(m).unwrap();
    assert_eq!(su.jd_tt.value.to_bits(), s.jd_tt.to_bits());
    assert_eq!(su.axis_distance.std_dev, 0.0);
    // The gradient of the start day is 0.
    assert_eq!(
        next_moon_apsis_propagate([JD], [1e-3], None)
            .unwrap()
            .gradient[0],
        0.0
    );
    assert_eq!(
        next_moon_node_propagate([JD], [1e-3], None)
            .unwrap()
            .gradient[0],
        0.0
    );
    assert_eq!(
        next_lunar_eclipse_propagate([JD], [1e-3], None)
            .unwrap()
            .gradient[0],
        0.0
    );
    assert_eq!(
        next_solar_eclipse_propagate([JD], [1e-3], None)
            .unwrap()
            .gradient[0],
        0.0
    );
    // Given an event within 2 standard deviations of the start, then the result is an error.
    assert!(next_moon_apsis_u(Measured::new(a.jd_tt - 1e-3, 1e-2).unwrap()).is_err());
    assert!(next_moon_node_u(Measured::new(n.jd_tt - 1e-3, 1e-2).unwrap()).is_err());
    assert!(next_lunar_eclipse_u(Measured::new(l.jd_tt - 1e-3, 1e-2).unwrap()).is_err());
    assert!(next_solar_eclipse_u(Measured::new(s.jd_tt - 1e-3, 1e-2).unwrap()).is_err());
    // A bad standard deviation is refused.
    assert!(next_moon_apsis_propagate([JD], [f64::NAN], None).is_err());
}
