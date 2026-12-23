//! The `_u` and `_propagate` forms of the `sun` module: bits of the value, zero `std_dev` for
//! exact inputs, and the gradient against a central difference of the plain function.

use ricemath_sky::sun::{
    equation_of_time, equation_of_time_propagate, equation_of_time_u, sun_horizontal,
    sun_horizontal_propagate, sun_horizontal_u, sun_hour_angle, sun_hour_angle_propagate,
    sun_hour_angle_u, sun_position, sun_position_propagate, sun_position_u,
};
use ricemath_sky::uncertain::Measured;

const JD: f64 = 2_459_000.25;

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * (1.0 + b.abs())
}

#[test]
fn sun_position_value_bits_and_zero_std() {
    let p = sun_position(JD).unwrap();
    let u = sun_position_u(Measured::exact(JD)).unwrap();
    assert_eq!(
        u.true_longitude.unwrap().value.to_bits(),
        p.true_longitude.to_bits()
    );
    assert_eq!(
        u.apparent_longitude.unwrap().value.to_bits(),
        p.apparent_longitude.to_bits()
    );
    assert_eq!(u.distance.unwrap().value.to_bits(), p.distance.to_bits());
    assert_eq!(
        u.right_ascension.unwrap().value.to_bits(),
        p.right_ascension.to_bits()
    );
    assert_eq!(
        u.declination.unwrap().value.to_bits(),
        p.declination.to_bits()
    );
    assert_eq!(u.distance.unwrap().std_dev, 0.0);
}

#[test]
fn sun_position_gradient_matches_difference() {
    let h = 1e-3;
    let lo = sun_position(JD - h).unwrap();
    let hi = sun_position(JD + h).unwrap();
    let r = sun_position_propagate([JD], [0.0], None).unwrap();
    let g = |i: usize| r[i].as_ref().unwrap().gradient[0];
    assert!(close(
        g(0),
        (hi.true_longitude - lo.true_longitude) / (2.0 * h),
        1e-5
    ));
    assert!(close(
        g(1),
        (hi.apparent_longitude - lo.apparent_longitude) / (2.0 * h),
        1e-5
    ));
    assert!(close(g(2), (hi.distance - lo.distance) / (2.0 * h), 1e-4));
    assert!(close(
        g(3),
        (hi.right_ascension - lo.right_ascension) / (2.0 * h),
        1e-5
    ));
    assert!(close(
        g(4),
        (hi.declination - lo.declination) / (2.0 * h),
        1e-4
    ));
}

#[test]
fn equation_of_time_bits_gradient_and_std() {
    let v = equation_of_time(JD).unwrap();
    let u = equation_of_time_u(Measured::new(JD, 0.01).unwrap()).unwrap();
    assert_eq!(u.value.to_bits(), v.to_bits());
    let h = 1e-3;
    let d = (equation_of_time(JD + h).unwrap() - equation_of_time(JD - h).unwrap()) / (2.0 * h);
    let p = equation_of_time_propagate([JD], [0.01], None).unwrap();
    assert!(close(p.gradient[0], d, 1e-4));
    assert!(close(u.std_dev, d.abs() * 0.01, 1e-4));
    assert_eq!(
        equation_of_time_u(Measured::exact(JD)).unwrap().std_dev,
        0.0
    );
}

#[test]
fn hour_angle_bits_and_gradient() {
    let (dt, lon) = (69.0, 0.7);
    let v = sun_hour_angle(JD, dt, lon).unwrap();
    let m = |x| Measured::new(x, 1e-3).unwrap();
    let u = sun_hour_angle_u(m(JD), m(dt), m(lon)).unwrap();
    assert_eq!(u.value.to_bits(), v.to_bits());
    let p = sun_hour_angle_propagate([JD, dt, lon], [0.0; 3], None).unwrap();
    let h = 1e-4;
    let dj = (sun_hour_angle(JD + h, dt, lon).unwrap() - sun_hour_angle(JD - h, dt, lon).unwrap())
        / (2.0 * h);
    let dd = (sun_hour_angle(JD, dt + 1.0, lon).unwrap()
        - sun_hour_angle(JD, dt - 1.0, lon).unwrap())
        / 2.0;
    assert!(close(p.gradient[0], dj, 1e-4));
    assert!(close(p.gradient[1], dd, 1e-4));
    assert!(close(p.gradient[2], 1.0, 1e-12));
}

#[test]
fn horizontal_bits_gradient_and_correlation() {
    let (dt, lat, lon) = (69.0, 0.8, 0.7);
    let v = sun_horizontal(JD, dt, lat, lon).unwrap();
    let m = |x| Measured::new(x, 1e-4).unwrap();
    let u = sun_horizontal_u(m(JD), m(dt), m(lat), m(lon)).unwrap();
    assert_eq!(u.azimuth.unwrap().value.to_bits(), v.azimuth.to_bits());
    assert_eq!(u.altitude.unwrap().value.to_bits(), v.altitude.to_bits());
    let p = sun_horizontal_propagate([JD, dt, lat, lon], [0.0; 4], None).unwrap();
    let h = 1e-6;
    let d = (sun_horizontal(JD, dt, lat + h, lon).unwrap().altitude
        - sun_horizontal(JD, dt, lat - h, lon).unwrap().altitude)
        / (2.0 * h);
    assert!(close(p[1].as_ref().unwrap().gradient[2], d, 1e-5));
    // Fully correlated latitude and longitude: the variance is that of the summed term.
    let mut r = [[0.0; 4]; 4];
    for (i, row) in r.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    r[2][3] = 1.0;
    r[3][2] = 1.0;
    let c = sun_horizontal_propagate([JD, dt, lat, lon], [0.0, 0.0, 1e-4, 1e-4], Some(&r)).unwrap();
    let g = &c[1].as_ref().unwrap().gradient;
    let want = (g[2] + g[3]).abs() * 1e-4;
    assert!(close(c[1].as_ref().unwrap().output.std_dev, want, 1e-9));
    // A bad standard deviation names the input.
    assert!(sun_horizontal_u(m(JD), m(dt), m(lat), Measured::exact(lon)).is_ok());
    assert!(Measured::new(1.0, -1.0).is_err());
}

#[test]
fn near_limit_warning_on_latitude() {
    let m = |x, s| Measured::new(x, s).unwrap();
    let u = sun_horizontal_u(
        m(JD, 0.0),
        m(69.0, 0.0),
        m(core::f64::consts::FRAC_PI_2 - 0.005, 0.01),
        m(0.7, 0.0),
    )
    .unwrap();
    assert!(u.altitude.unwrap().warning.is_some());
}
