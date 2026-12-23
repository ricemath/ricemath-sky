//! Numbers with an uncertainty for the functions of `frames` and `illumination`: gradients
//! against central differences of the plain call, value bits, exact inputs, errors, warnings,
//! unavailable outputs and a fixed-seed Monte Carlo run.

use core::f64::consts::{PI, TAU};
use ricemath_sky::frames as f;
use ricemath_sky::illumination as il;
use ricemath_sky::uncertain::{Measured, Propagated, PropagatedField, UncertainError};

fn wrap_diff(d: f64) -> f64 {
    let mut r = d % TAU;
    if r > PI {
        r -= TAU;
    }
    if r < -PI {
        r += TAU;
    }
    r
}

/// Central difference of output `k` of `plain` in input `i`.
fn fd<const N: usize>(
    plain: &dyn Fn([f64; N]) -> Vec<f64>,
    x: [f64; N],
    i: usize,
    k: usize,
) -> f64 {
    let h = if x[i].abs() > 1e3 { 1e-3 } else { 1e-6 };
    let (mut a, mut b) = (x, x);
    a[i] += h;
    b[i] -= h;
    wrap_diff(plain(a)[k] - plain(b)[k]) / (2.0 * h)
}

fn check_grad<const N: usize>(
    plain: &dyn Fn([f64; N]) -> Vec<f64>,
    x: [f64; N],
    outs: &[PropagatedField<N>],
) {
    for (k, o) in outs.iter().enumerate() {
        let o = o.as_ref().expect("available");
        for (i, got) in o.gradient.iter().enumerate() {
            let want = fd(plain, x, i, k);
            let tol = 1e-5 * (1.0 + want.abs());
            assert!(
                (got - want).abs() <= tol,
                "output {k} input {i}: {got} vs {want}"
            );
        }
    }
}

fn one<const N: usize>(p: Result<Propagated<f64, N>, UncertainError>) -> Vec<PropagatedField<N>> {
    vec![Ok(p.expect("propagate"))]
}

fn two<const N: usize>(
    p: Result<[PropagatedField<N>; 2], UncertainError>,
) -> Vec<PropagatedField<N>> {
    p.expect("propagate").into_iter().collect()
}

#[test]
fn gradients_match_central_differences() {
    let (u1, u2) = ([1e-3], [1e-3; 2]);

    let x = [2_458_000.5];
    check_grad(
        &|a| vec![f::mean_obliquity(a[0]).unwrap()],
        x,
        &one(f::mean_obliquity_propagate(x, u1, None)),
    );
    check_grad(
        &|a| {
            let n = f::nutation(a[0]).unwrap();
            vec![n.longitude, n.obliquity]
        },
        x,
        &two(f::nutation_propagate(x, u1, None)),
    );
    check_grad(
        &|a| vec![f::greenwich_mean_sidereal_time(a[0]).unwrap()],
        x,
        &one(f::greenwich_mean_sidereal_time_propagate(x, u1, None)),
    );
    let x = [2_458_000.3, 2_458_000.5];
    check_grad(
        &|a| vec![f::greenwich_apparent_sidereal_time(a[0], a[1]).unwrap()],
        x,
        &one(f::greenwich_apparent_sidereal_time_propagate(x, u2, None)),
    );
}

#[test]
fn gradients_match_central_differences_angles() {
    let u3 = [1e-3; 3];
    let x = [1.0, 0.2, 0.409];
    check_grad(
        &|a| {
            let r = f::ecliptic_to_equatorial(a[0], a[1], a[2]).unwrap();
            vec![r.right_ascension, r.declination]
        },
        x,
        &two(f::ecliptic_to_equatorial_propagate(x, u3, None)),
    );
    check_grad(
        &|a| {
            let r = f::equatorial_to_ecliptic(a[0], a[1], a[2]).unwrap();
            vec![r.longitude, r.latitude]
        },
        x,
        &two(f::equatorial_to_ecliptic_propagate(x, u3, None)),
    );
    let x = [1.0, 0.2, 0.8];
    check_grad(
        &|a| {
            let r = f::equatorial_to_horizontal(a[0], a[1], a[2]).unwrap();
            vec![r.azimuth, r.altitude]
        },
        x,
        &two(f::equatorial_to_horizontal_propagate(x, u3, None)),
    );
    check_grad(
        &|a| {
            let r = f::horizontal_to_equatorial(a[0], a[1], a[2]).unwrap();
            vec![r.hour_angle, r.declination]
        },
        [1.0, 0.5, 0.8],
        &two(f::horizontal_to_equatorial_propagate(
            [1.0, 0.5, 0.8],
            u3,
            None,
        )),
    );
    check_grad(
        &|a| vec![f::parallactic_angle(a[0], a[1], a[2]).unwrap()],
        x,
        &one(f::parallactic_angle_propagate(x, u3, None)),
    );
}

#[test]
fn gradients_match_central_differences_rest() {
    let (u1, u2, u4) = ([1e-3], [1e-3; 2], [1e-3; 4]);
    let x = [1.0, 0.2, 1.3, 0.4];
    check_grad(
        &|a| vec![f::angular_separation(a[0], a[1], a[2], a[3]).unwrap()],
        x,
        &one(f::angular_separation_propagate(x, u4, None)),
    );
    let x = [1.0, 0.2, 2_451_545.0, 2_460_000.0];
    check_grad(
        &|a| {
            let r = f::precess_equatorial(a[0], a[1], a[2], a[3]).unwrap();
            vec![r.right_ascension, r.declination]
        },
        x,
        &two(f::precess_equatorial_propagate(x, u4, None)),
    );
    let x = [1.0, 0.2];
    check_grad(
        &|a| {
            let r = f::equatorial_to_galactic(a[0], a[1]).unwrap();
            vec![r.longitude, r.latitude]
        },
        x,
        &two(f::equatorial_to_galactic_propagate(x, u2, None)),
    );
    check_grad(
        &|a| {
            let r = f::galactic_to_equatorial(a[0], a[1]).unwrap();
            vec![r.right_ascension, r.declination]
        },
        x,
        &two(f::galactic_to_equatorial_propagate(x, u2, None)),
    );
    let x = [1.0, 149_597_870.7, 384_400.0];
    check_grad(
        &|a| vec![il::phase_angle(a[0], a[1], a[2]).unwrap()],
        x,
        &one(il::phase_angle_propagate(x, [1e-3, 1e3, 1e2], None)),
    );
    check_grad(
        &|a| vec![il::illuminated_fraction(a[0]).unwrap()],
        [1.0],
        &one(il::illuminated_fraction_propagate([1.0], u1, None)),
    );
    let x = [1.0, 0.2, 1.3, 0.1];
    check_grad(
        &|a| vec![il::bright_limb_angle(a[0], a[1], a[2], a[3]).unwrap()],
        x,
        &one(il::bright_limb_angle_propagate(x, u4, None)),
    );
}

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

#[test]
fn value_bits_equal_plain_and_exact_gives_zero() {
    for s in [0.0, 1e-4] {
        let r = f::equatorial_to_horizontal_u(m(1.0, s), m(0.2, s), m(0.8, s)).unwrap();
        let p = f::equatorial_to_horizontal(1.0, 0.2, 0.8).unwrap();
        let (az, alt) = (r.azimuth.unwrap(), r.altitude.unwrap());
        assert_eq!(az.value.to_bits(), p.azimuth.to_bits());
        assert_eq!(alt.value.to_bits(), p.altitude.to_bits());
        assert_eq!(s == 0.0, az.std_dev == 0.0 && alt.std_dev == 0.0);
        let g =
            f::greenwich_apparent_sidereal_time_u(m(2_458_000.3, s), m(2_458_000.5, s)).unwrap();
        let p = f::greenwich_apparent_sidereal_time(2_458_000.3, 2_458_000.5).unwrap();
        assert_eq!(g.value.to_bits(), p.to_bits());
        let q = il::illuminated_fraction_u(m(1.0, s)).unwrap();
        assert_eq!(
            q.value.to_bits(),
            il::illuminated_fraction(1.0).unwrap().to_bits()
        );
        assert_eq!(s == 0.0, q.std_dev == 0.0);
    }
}

#[test]
fn errors_name_the_input_and_the_plain_error() {
    let e =
        f::equatorial_to_horizontal_propagate([1.0, 0.2, 0.8], [0.0, -1.0, 0.0], None).unwrap_err();
    assert_eq!(
        e,
        UncertainError::BadStdDev {
            input: "declination"
        }
    );
    assert!(e.to_string().contains("declination"));
    assert!(Measured::new(1.0, f64::NAN).is_err());
    let e = f::mean_obliquity_u(m(f64::NAN, 0.1)).unwrap_err();
    assert!(matches!(e, UncertainError::Plain(_)));
    // Correlation: not symmetric, diagonal, not positive semidefinite.
    let x = [1.0, 0.2];
    let u = [1e-3; 2];
    for c in [
        [[1.0, 0.5], [0.4, 1.0]],
        [[2.0, 0.0], [0.0, 1.0]],
        [[1.0, 2.0], [2.0, 1.0]],
    ] {
        let e = f::equatorial_to_galactic_propagate(x, u, Some(&c)).unwrap_err();
        assert!(matches!(e, UncertainError::BadCorrelation { .. }));
    }
}

#[test]
fn near_limit_names_the_input() {
    let lim = core::f64::consts::FRAC_PI_2;
    let r = f::equatorial_to_galactic_u(m(1.0, 1e-3), m(lim - 1e-3, 1e-3)).unwrap();
    let w = r.longitude.unwrap().warning.expect("warning");
    assert_eq!(w.input, "declination");
    assert_eq!(w.to_string(), "near_limit: declination");
    let r = f::equatorial_to_galactic_u(m(1.0, 1e-3), m(0.2, 1e-3)).unwrap();
    assert!(r.longitude.unwrap().warning.is_none());
    // A nominal value outside the range is an error, as in the plain call.
    assert!(f::equatorial_to_galactic_u(m(1.0, 0.0), m(lim + 0.1, 1e-3)).is_err());
    let p = il::illuminated_fraction_u(m(0.001, 0.01)).unwrap();
    assert_eq!(p.warning.unwrap().input, "phase_angle");
    let p = il::phase_angle_u(m(1.0, 0.0), m(1.0, 0.0), m(1.0, 0.8)).unwrap();
    assert_eq!(p.warning.unwrap().input, "moon_distance_km");
}

#[test]
fn no_slope_points_are_unavailable() {
    // The zenith: the azimuth has no single value, the altitude is fine.
    let r = f::equatorial_to_horizontal_u(m(0.0, 1e-3), m(0.5, 1e-3), m(0.5, 1e-3)).unwrap();
    assert!(r.azimuth.is_err());
    assert!(r.azimuth.unwrap_err().reason.contains("hour_angle"));
    // The altitude has a cone point there too: no single slope.
    assert!(r.altitude.is_err());
    // All inputs exact: the plain value with std_dev 0.
    let r = f::equatorial_to_horizontal_u(m(0.0, 0.0), m(0.5, 0.0), m(0.5, 0.0)).unwrap();
    assert_eq!(r.azimuth.unwrap().std_dev, 0.0);
    // The `_propagate` form promises the gradient: unavailable also for exact inputs.
    let p = f::equatorial_to_horizontal_propagate([0.0, 0.5, 0.5], [0.0; 3], None).unwrap();
    assert!(p[0].is_err() && p[1].is_err());
    // One output: an error.
    let e = f::angular_separation_u(m(1.0, 1e-3), m(0.2, 1e-3), m(1.0, 1e-3), m(0.2, 1e-3))
        .unwrap_err();
    assert!(matches!(e, UncertainError::Unavailable(_)));
    let g = f::angular_separation_u(m(1.0, 0.0), m(0.2, 0.0), m(1.0, 0.0), m(0.2, 0.0)).unwrap();
    assert_eq!((g.value, g.std_dev), (0.0, 0.0));
}

struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (f64::from(u32::try_from(self.0 >> 32).unwrap_or(0)) + 0.5) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (self.unit(), self.unit());
        (-2.0 * a.ln()).sqrt() * (TAU * b).cos()
    }
}

fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(0))
}

fn mc_std(samples: &[f64], nominal: f64) -> f64 {
    let d: Vec<f64> = samples.iter().map(|s| wrap_diff(s - nominal)).collect();
    let mean = d.iter().sum::<f64>() / count(d.len());
    (d.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (count(d.len()) - 1.0)).sqrt()
}

#[test]
fn monte_carlo_agrees_with_first_order_std() {
    let mut rng = Rng(12345);
    let n = 40_000;
    let u = 2e-3;
    // equatorial_to_horizontal, independent inputs.
    let r = f::equatorial_to_horizontal_u(m(1.0, u), m(0.2, u), m(0.8, u)).unwrap();
    let (mut az, mut alt) = (vec![], vec![]);
    for _ in 0..n {
        let p = f::equatorial_to_horizontal(
            1.0 + u * rng.normal(),
            0.2 + u * rng.normal(),
            0.8 + u * rng.normal(),
        )
        .unwrap();
        az.push(p.azimuth);
        alt.push(p.altitude);
    }
    let (a, b) = (r.azimuth.unwrap(), r.altitude.unwrap());
    assert!((mc_std(&az, a.value) / a.std_dev - 1.0).abs() < 0.03);
    assert!((mc_std(&alt, b.value) / b.std_dev - 1.0).abs() < 0.03);
    // angular_separation with fully correlated right ascensions (the same noise).
    let c = [
        [1.0, 0.0, 1.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [1.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    let x = [1.0, 0.2, 1.3, 0.4];
    let p = f::angular_separation_propagate(x, [u; 4], Some(&c)).unwrap();
    let s: Vec<f64> = (0..n)
        .map(|_| {
            let (z, w, v) = (rng.normal(), rng.normal(), rng.normal());
            f::angular_separation(1.0 + u * z, 0.2 + u * w, 1.3 + u * z, 0.4 + u * v).unwrap()
        })
        .collect();
    assert!((mc_std(&s, p.output.value) / p.output.std_dev - 1.0).abs() < 0.03);
    // The correlation changes the result.
    let q = f::angular_separation_propagate(x, [u; 4], None).unwrap();
    assert!((q.output.std_dev - p.output.std_dev).abs() > 1e-6);
    // nutation, galactic.
    let r = f::equatorial_to_galactic_u(m(1.0, u), m(0.2, u)).unwrap();
    let s: Vec<f64> = (0..n)
        .map(|_| {
            f::equatorial_to_galactic(1.0 + u * rng.normal(), 0.2 + u * rng.normal())
                .unwrap()
                .longitude
        })
        .collect();
    let l = r.longitude.unwrap();
    assert!((mc_std(&s, l.value) / l.std_dev - 1.0).abs() < 0.03);
}
