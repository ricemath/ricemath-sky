//! Numbers with an uncertainty for the functions of part 2: parallax. Gradients against central
//! differences of the plain call, value bits, exact inputs and the `near_limit` warning.

use ricemath_sky::parallax as p;
use ricemath_sky::uncertain::{Measured, WarningKind};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

#[test]
fn observer_value_bits_and_gradient() {
    let (lat, h) = (0.7, 250.0);
    let plain = p::geocentric_observer(lat, h).unwrap();
    let r = p::geocentric_observer_u(m(lat, 1e-6), m(h, 1.0)).unwrap();
    assert_eq!(r.rho_sin.unwrap().value.to_bits(), plain.rho_sin.to_bits());
    assert_eq!(r.rho_cos.unwrap().value.to_bits(), plain.rho_cos.to_bits());
    let g = p::geocentric_observer_propagate([lat, h], [1e-6, 1.0], None).unwrap();
    let e = 1e-6;
    let a = p::geocentric_observer(lat + e, h).unwrap();
    let b = p::geocentric_observer(lat - e, h).unwrap();
    let d = (a.rho_sin - b.rho_sin) / (2.0 * e);
    let got = g[0].unwrap().gradient[0];
    assert!((d - got).abs() < 1e-8 * got.abs().max(1.0));
}

#[test]
fn observer_exact_inputs_give_zero() {
    let r = p::geocentric_observer_u(Measured::exact(0.3), Measured::exact(0.0)).unwrap();
    assert_eq!(r.rho_sin.unwrap().std_dev, 0.0);
    assert_eq!(r.rho_cos.unwrap().std_dev, 0.0);
}

#[test]
fn observer_near_limit_warns() {
    let r = p::geocentric_observer_u(m(1.57, 0.01), m(0.0, 1.0)).unwrap();
    let w = r.rho_sin.unwrap().warning.unwrap();
    assert_eq!(w.kind, WarningKind::NearLimit);
    assert_eq!(w.input, "latitude");
}

#[test]
fn topocentric_value_bits_and_gradient() {
    let x = [1.0, 0.2, 384_400.0, 0.5, 100.0, 1.5];
    let plain = p::topocentric_equatorial(x[0], x[1], x[2], x[3], x[4], x[5]).unwrap();
    let s = [1e-6, 1e-6, 10.0, 1e-6, 1.0, 1e-6];
    let r = p::topocentric_equatorial_u(
        m(x[0], s[0]),
        m(x[1], s[1]),
        m(x[2], s[2]),
        m(x[3], s[3]),
        m(x[4], s[4]),
        m(x[5], s[5]),
    )
    .unwrap();
    assert_eq!(
        r.right_ascension.unwrap().value.to_bits(),
        plain.right_ascension.to_bits()
    );
    assert_eq!(
        r.declination.unwrap().value.to_bits(),
        plain.declination.to_bits()
    );
    let g = p::topocentric_equatorial_propagate(x, s, None).unwrap();
    for i in 0..6 {
        let h = if i == 2 { 1.0 } else { 1e-6 };
        let (mut a, mut b) = (x, x);
        a[i] += h;
        b[i] -= h;
        let f =
            |y: [f64; 6]| p::topocentric_equatorial(y[0], y[1], y[2], y[3], y[4], y[5]).unwrap();
        let (fa, fb) = (f(a), f(b));
        let dr = (fa.right_ascension - fb.right_ascension) / (2.0 * h);
        let dd = (fa.declination - fb.declination) / (2.0 * h);
        let (gr, gd) = (g[0].unwrap().gradient[i], g[1].unwrap().gradient[i]);
        assert!((dr - gr).abs() < 1e-7 * gr.abs().max(1e-3), "ra {i}");
        assert!((dd - gd).abs() < 1e-7 * gd.abs().max(1e-3), "dec {i}");
    }
}

#[test]
fn topocentric_bad_std_dev_names_input() {
    let e = p::topocentric_equatorial_propagate(
        [1.0, 0.2, 384_400.0, 0.5, 100.0, 1.5],
        [0.0, 0.0, f64::NAN, 0.0, 0.0, 0.0],
        None,
    )
    .unwrap_err();
    assert!(format!("{e}").contains("distance_km"));
}

use ricemath_sky::refraction as r;

fn refr_fd(f: &dyn Fn(f64, f64, f64) -> f64, x: [f64; 3], i: usize) -> f64 {
    let h = [1e-7, 1e-3, 1e-4][i];
    let (mut a, mut b) = (x, x);
    a[i] += h;
    b[i] -= h;
    (f(a[0], a[1], a[2]) - f(b[0], b[1], b[2])) / (2.0 * h)
}

#[test]
fn refraction_bits_gradient_and_exact() {
    let x = [0.3, 1000.0, 5.0];
    let pl = |a, p, t| r::refraction_from_apparent(a, p, t).unwrap();
    let u = r::refraction_from_apparent_u(m(x[0], 1e-4), m(x[1], 1.0), m(x[2], 1.0)).unwrap();
    assert_eq!(u.value.to_bits(), pl(x[0], x[1], x[2]).to_bits());
    let g = r::refraction_from_apparent_propagate(x, [0.0; 3], None).unwrap();
    assert_eq!(g.output.std_dev, 0.0);
    for (i, gi) in g.gradient.iter().enumerate() {
        let d = refr_fd(&pl, x, i);
        assert!((d - gi).abs() < 1e-7 * d.abs(), "input {i}");
    }
    let pt = |a, p, t| r::refraction_from_true(a, p, t).unwrap();
    let g = r::refraction_from_true_propagate(x, [0.0; 3], None).unwrap();
    for (i, gi) in g.gradient.iter().enumerate() {
        let d = refr_fd(&pt, x, i);
        assert!((d - gi).abs() < 1e-7 * d.abs(), "true input {i}");
    }
}

#[test]
fn refraction_zenith_corner_warns() {
    let z = core::f64::consts::FRAC_PI_2;
    let u = r::refraction_from_apparent_u(m(z - 1e-4, 1e-3), m(1010.0, 1.0), m(10.0, 1.0)).unwrap();
    assert_eq!(u.warning.unwrap().kind, WarningKind::NearLimit);
    assert!(u.std_dev > 0.0);
}

#[test]
fn refraction_bad_std_dev() {
    let e = r::refraction_from_true_propagate([0.3, 1000.0, 5.0], [0.0, f64::INFINITY, 0.0], None);
    assert!(format!("{}", e.unwrap_err()).contains("pressure_hpa"));
}

use ricemath_sky::time as t;
use ricemath_sky::uncertain::UncertainError;

#[test]
fn time_simple_functions_bits_and_gradient() {
    let u = t::tt_from_ut1_propagate([2_451_545.0, 69.0], [1e-6, 1.0], None).unwrap();
    assert_eq!(
        u.output.value.to_bits(),
        t::tt_from_ut1(2_451_545.0, 69.0).unwrap().to_bits()
    );
    assert_eq!(u.gradient, [1.0, 1.0 / 86_400.0]);
    let u = t::ut1_from_tt_propagate([2_451_545.0, 69.0], [0.0, 0.0], None).unwrap();
    assert_eq!(u.gradient, [1.0, -1.0 / 86_400.0]);
    assert_eq!(u.output.std_dev, 0.0);
    let u = t::jd_from_unix_u(m(1e9, 2.0)).unwrap();
    assert_eq!(u.value.to_bits(), t::jd_from_unix(1e9).unwrap().to_bits());
    assert!((u.std_dev - 2.0 / 86_400.0).abs() < 1e-18);
    let u = t::unix_from_jd_u(m(2_451_545.0, 1e-3)).unwrap();
    assert!((u.std_dev - 86.4).abs() < 1e-9);
    let u = t::julian_day_u(2000, 1, m(1.5, 0.25)).unwrap();
    assert_eq!(
        u.value.to_bits(),
        t::julian_day(2000, 1, 1.5).unwrap().to_bits()
    );
    assert_eq!(u.std_dev, 0.25);
}

#[test]
fn delta_t_gradient_and_seams() {
    let g = t::delta_t_propagate([2010.0], [0.1], None).unwrap();
    let h = 1e-5;
    let d = (t::delta_t(2010.0 + h).unwrap() - t::delta_t(2010.0 - h).unwrap()) / (2.0 * h);
    assert!((d - g.gradient[0]).abs() < 1e-6);
    assert_eq!(
        g.output.value.to_bits(),
        t::delta_t(2010.0).unwrap().to_bits()
    );
    // Near 1986 the pieces meet with a step of a few hundredths of a second: with a small
    // standard deviation the step is a jump and the only output is unavailable.
    let near = t::delta_t_u(m(1986.0, 0.5));
    match near {
        Ok(r) => {
            assert_eq!(r.warning.unwrap().kind, WarningKind::NearLimit);
            assert!(r.std_dev > 0.0);
        }
        Err(e) => assert!(matches!(e, UncertainError::Unavailable(_))),
    }
    // Away from every seam there is no warning.
    assert!(t::delta_t_u(m(1995.0, 0.1)).unwrap().warning.is_none());
}

// ---- next_apsis_kepler -------------------------------------------------------------------

mod apsis {
    use super::m;
    use ricemath_sky::planet_events::{
        Apsis, Orbit, OrbitU, next_apsis_kepler, next_apsis_kepler_propagate, next_apsis_kepler_u,
    };
    use ricemath_sky::uncertain::{Measured, WarningKind};

    const X: [f64; 6] = [2_458_000.0, 2_451_545.0, 1.0, 0.017_2, 1.0, 0.0167];

    fn plain(x: [f64; 6], a: Apsis) -> (f64, f64) {
        let o = Orbit {
            epoch_jd_tt: x[1],
            mean_anomaly: x[2],
            mean_motion: x[3],
            semi_major_axis: x[4],
            eccentricity: x[5],
        };
        let r = next_apsis_kepler(x[0], a, &o).unwrap();
        (r.jd_tt, r.distance)
    }

    #[test]
    fn bits_exact_and_gradient() {
        for a in [Apsis::Perihelion, Apsis::Aphelion] {
            let (t, d) = plain(X, a);
            let o = OrbitU {
                epoch_jd_tt: m(X[1], 1e-6),
                mean_anomaly: m(X[2], 1e-6),
                mean_motion: m(X[3], 1e-9),
                semi_major_axis: m(X[4], 1e-6),
                eccentricity: m(X[5], 1e-6),
            };
            let r = next_apsis_kepler_u(m(X[0], 1e-6), a, &o).unwrap();
            assert_eq!(r.jd_tt.unwrap().value.to_bits(), t.to_bits());
            assert_eq!(r.distance.unwrap().value.to_bits(), d.to_bits());
            let z = next_apsis_kepler_propagate(a, X, [0.0; 6], None).unwrap();
            assert_eq!(z[0].unwrap().output.std_dev, 0.0);
            assert_eq!(z[1].unwrap().output.std_dev, 0.0);
            let g = next_apsis_kepler_propagate(a, X, [1e-6; 6], None).unwrap();
            for i in 0..6 {
                let h = [1e-2, 1e-2, 1e-6, 1e-9, 1e-6, 1e-6][i];
                let (mut up, mut dn) = (X, X);
                up[i] += h;
                dn[i] -= h;
                let (tu, du) = plain(up, a);
                let (td, dd) = plain(dn, a);
                let gt = g[0].unwrap().gradient[i];
                let gd = g[1].unwrap().gradient[i];
                assert!(
                    ((tu - td) / (2.0 * h) - gt).abs() < 1e-4 * gt.abs().max(1.0),
                    "t {i}"
                );
                assert!(
                    ((du - dd) / (2.0 * h) - gd).abs() < 1e-6 * gd.abs().max(1.0),
                    "d {i}"
                );
            }
        }
    }

    #[test]
    fn seam_makes_time_unavailable_and_distance_stays() {
        // Put the nominal point on the apsis: the mean anomaly at the time is 0.
        let mut x = X;
        x[2] = -x[3] * (x[0] - x[1]);
        let r = next_apsis_kepler_propagate(Apsis::Perihelion, x, [1e-6; 6], None).unwrap();
        assert!(r[0].is_err());
        assert!(r[1].is_ok());
        let o = OrbitU {
            epoch_jd_tt: Measured::exact(x[1]),
            mean_anomaly: Measured::exact(x[2]),
            mean_motion: Measured::exact(x[3]),
            semi_major_axis: Measured::exact(x[4]),
            eccentricity: Measured::exact(x[5]),
        };
        let e = next_apsis_kepler_u(m(x[0], 1e-6), Apsis::Perihelion, &o).unwrap();
        assert!(e.jd_tt.is_err() && e.distance.is_ok());
    }

    #[test]
    fn eccentricity_near_limit_warns() {
        let mut x = X;
        x[5] = 0.999_9;
        let mut u = [0.0; 6];
        u[5] = 1e-4;
        let r = next_apsis_kepler_propagate(Apsis::Aphelion, x, u, None).unwrap();
        let w = r[1].unwrap().output.warning.unwrap();
        assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "eccentricity"));
    }
}

// ---- moon_position, moon_topocentric, moon_horizontal ------------------------------------

mod moon {
    use super::m;
    use ricemath_sky::moon::{
        moon_horizontal, moon_horizontal_propagate, moon_horizontal_u, moon_position,
        moon_position_propagate, moon_position_u, moon_topocentric, moon_topocentric_propagate,
        moon_topocentric_u,
    };
    use ricemath_sky::uncertain::WarningKind;

    const JD: f64 = 2_458_000.3;
    const L: [f64; 5] = [JD, 69.0, 0.7, 0.3, 120.0];
    const STEP: [f64; 5] = [1e-3, 1.0, 1e-5, 1e-5, 1.0];

    fn pos(j: f64) -> [f64; 7] {
        let p = moon_position(j).unwrap();
        [
            p.longitude,
            p.latitude,
            p.distance,
            p.parallax,
            p.apparent_longitude,
            p.right_ascension,
            p.declination,
        ]
    }

    #[test]
    fn position_bits_exact_and_gradient() {
        let r = moon_position_u(m(JD, 1e-4)).unwrap();
        let p = moon_position(JD).unwrap();
        assert_eq!(r.distance.unwrap().value.to_bits(), p.distance.to_bits());
        assert_eq!(
            r.right_ascension.unwrap().value.to_bits(),
            p.right_ascension.to_bits()
        );
        let z = moon_position_propagate([JD], [0.0], None).unwrap();
        let g = moon_position_propagate([JD], [1e-4], None).unwrap();
        let (up, dn) = (pos(JD + 1e-3), pos(JD - 1e-3));
        for i in 0..7 {
            assert_eq!(z[i].unwrap().output.std_dev, 0.0);
            let fd = (up[i] - dn[i]) / 2e-3;
            let gi = g[i].unwrap().gradient[0];
            assert!(
                (fd - gi).abs() < 1e-5 * gi.abs().max(1e-3),
                "output {i}: {fd} {gi}"
            );
        }
    }

    #[test]
    fn position_errors_and_limit() {
        assert!(ricemath_sky::uncertain::Measured::new(JD, -1.0).is_err());
        let r = moon_position_u(m(2_451_545.0 + 365_250.0 - 1e-5, 1e-5)).unwrap();
        assert_eq!(
            r.distance.unwrap().warning.unwrap().kind,
            WarningKind::NearLimit
        );
        assert!(moon_position_u(ricemath_sky::uncertain::Measured::exact(f64::NAN)).is_err());
    }

    #[test]
    fn local_bits_exact_and_gradient() {
        let a = L.map(|v| m(v, 1e-6));
        let t = moon_topocentric(L[0], L[1], L[2], L[3], L[4]).unwrap();
        let h = moon_horizontal(L[0], L[1], L[2], L[3], L[4]).unwrap();
        let ru = moon_topocentric_u(a[0], a[1], a[2], a[3], a[4]).unwrap();
        assert_eq!(
            ru.right_ascension.unwrap().value.to_bits(),
            t.right_ascension.to_bits()
        );
        let hu = moon_horizontal_u(a[0], a[1], a[2], a[3], a[4]).unwrap();
        assert_eq!(hu.altitude.unwrap().value.to_bits(), h.altitude.to_bits());
        let zt = moon_topocentric_propagate(L, [0.0; 5], None).unwrap();
        assert_eq!(zt[0].unwrap().output.std_dev, 0.0);
        let gt = moon_topocentric_propagate(L, [1e-6; 5], None).unwrap();
        let gh = moon_horizontal_propagate(L, [1e-6; 5], None).unwrap();
        let f = |x: [f64; 5]| {
            let t = moon_topocentric(x[0], x[1], x[2], x[3], x[4]).unwrap();
            let h = moon_horizontal(x[0], x[1], x[2], x[3], x[4]).unwrap();
            [t.right_ascension, t.declination, h.azimuth, h.altitude]
        };
        for i in 0..5 {
            let (mut up, mut dn) = (L, L);
            up[i] += STEP[i];
            dn[i] -= STEP[i];
            let (hi, lo) = (f(up), f(dn));
            let grads = [
                gt[0].unwrap().gradient[i],
                gt[1].unwrap().gradient[i],
                gh[0].unwrap().gradient[i],
                gh[1].unwrap().gradient[i],
            ];
            for k in 0..4 {
                let fd = (hi[k] - lo[k]) / (2.0 * STEP[i]);
                assert!(
                    (fd - grads[k]).abs() < 1e-4 * grads[k].abs().max(1e-3),
                    "{k} {i} {fd} {}",
                    grads[k]
                );
            }
        }
    }

    #[test]
    fn local_limit_warns() {
        let r = moon_topocentric_u(
            m(L[0], 1e-6),
            m(L[1], 1.0),
            m(1.55, 0.02),
            m(L[3], 1e-6),
            m(L[4], 1.0),
        )
        .unwrap();
        assert_eq!(r.declination.unwrap().warning.unwrap().input, "latitude");
    }
}
