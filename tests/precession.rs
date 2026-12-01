//! Tests of precession and galactic coordinates: the replay of every row of
//! `data/precession.tsv` (route O, and route X where a row has an `x` value) and route P
//! properties (round trips, identity, the galactic pole, inverse pair).

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use ricemath_sky::Error;
use ricemath_sky::frames::{equatorial_to_galactic, galactic_to_equatorial, precess_equatorial};

const DATA: &str = include_str!("data/precession.tsv");
const J2000: f64 = 2_451_545.0;

/// The difference `y - o`, reduced to `(-pi, pi]` for the period `tau`.
fn diff(y: f64, o: f64, period: &str) -> f64 {
    let d = y - o;
    if period == "tau" {
        let r = d.rem_euclid(TAU);
        if r > PI { r - TAU } else { r }
    } else {
        d
    }
}

fn replay<F: Fn(&str, &[f64]) -> Result<f64, Error>>(function: &str, f: F) -> usize {
    let mut rows = 0;
    let mut failures = Vec::new();
    for line in DATA.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        assert_eq!(c.len(), 15, "bad row {line:?}");
        if c[0] != function {
            continue;
        }
        rows += 1;
        let a: Vec<f64> = c[2..9].iter().filter_map(|s| s.parse().ok()).collect();
        let got = f(c[1], &a);
        if c[9] != "-" {
            let want = c[9].strip_prefix("InvalidInput:").unwrap_or("");
            if !matches!(&got, Err(Error::InvalidInput { name, .. }) if *name == want) {
                failures.push(format!("{function} {a:?}: expected {} got {got:?}", c[9]));
            }
            continue;
        }
        let (o, tol): (f64, f64) = (c[10].parse().unwrap(), c[12].parse().unwrap());
        let Ok(y) = got else {
            failures.push(format!("{function} {a:?}: expected a value, got {got:?}"));
            continue;
        };
        let err = diff(y, o, c[13]).abs();
        if err.is_nan() || err > tol {
            failures.push(format!(
                "{function} {} {a:?}: route O error {err:e} > {tol:e}",
                c[1]
            ));
        }
        if let Ok(x) = c[14].parse::<f64>() {
            let dx = diff(y, x, c[13]).abs();
            if dx.is_nan() || dx > tol + diff(x, o, c[13]).abs() {
                failures.push(format!("{function} {} {a:?}: route X error {dx:e}", c[1]));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
    rows
}

#[test]
fn replay_precession() {
    let rows = replay("precess_equatorial", |v, a| {
        precess_equatorial(a[0], a[1], a[2], a[3]).map(|q| match v {
            "right_ascension" => q.right_ascension,
            _ => q.declination,
        })
    });
    assert_eq!(rows, 240 * 2 + 6);
}

#[test]
fn replay_galactic() {
    let rows = replay("equatorial_to_galactic", |v, a| {
        equatorial_to_galactic(a[0], a[1]).map(|g| match v {
            "longitude" => g.longitude,
            _ => g.latitude,
        })
    });
    assert_eq!(rows, 12 * 2 + 5);
    let rows = replay("galactic_to_equatorial", |v, a| {
        galactic_to_equatorial(a[0], a[1]).map(|q| match v {
            "right_ascension" => q.right_ascension,
            _ => q.declination,
        })
    });
    assert_eq!(rows, 12 * 2 + 5);
}

#[test]
fn precession_round_trip_and_identity() {
    let epochs = [2_122_820.0, 2_415_020.0, J2000, 2_488_070.0, 2_780_270.0];
    for &(ra, dec) in &[(1.0, 0.5), (3.0, -0.3), (5.5, 1.0), (0.0, 0.0)] {
        for &j0 in &epochs {
            let same = precess_equatorial(ra, dec, j0, j0).unwrap();
            assert!(
                (same.right_ascension - ra).abs() < 1e-15 && (same.declination - dec).abs() < 1e-15
            );
            for &j1 in &epochs {
                let q = precess_equatorial(ra, dec, j0, j1).unwrap();
                let b = precess_equatorial(q.right_ascension, q.declination, j1, j0).unwrap();
                let d = diff(b.right_ascension, ra, "tau").abs();
                // The two epochs use different polynomials, so the inverse holds to about 1e-6 arcsec.
                assert!(
                    d < 1e-8 && (b.declination - dec).abs() < 1e-8,
                    "{ra} {dec} {j0} {j1}"
                );
            }
        }
    }
}

#[test]
fn galactic_pole_and_inverse() {
    let ra = 192.859_48_f64.to_radians();
    let dec = 27.128_25_f64.to_radians();
    let g = equatorial_to_galactic(ra, dec).unwrap();
    assert!((g.latitude - FRAC_PI_2).abs() < 1e-14);
    for &(l, b) in &[(0.0, 0.0), (1.0, 0.5), (4.0, -1.2), (6.0, 1.5)] {
        let q = galactic_to_equatorial(l, b).unwrap();
        let back = equatorial_to_galactic(q.right_ascension, q.declination).unwrap();
        assert!(diff(back.longitude, l, "tau").abs() < 1e-12 && (back.latitude - b).abs() < 1e-12);
    }
}
