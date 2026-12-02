//! Solar local coordinates: generated replay (O/X), error checks, and route P.
use core::f64::consts::{FRAC_PI_2, PI, TAU};
use ricemath_sky::Error;
use ricemath_sky::sun::{equation_of_time, sun_horizontal, sun_hour_angle};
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
    for line in include_str!("data/sun_local.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
    {
        let c: Vec<&str> = line.split('\t').collect();
        assert_eq!(c.len(), 15, "bad row {line:?}");
        if c[0] != function {
            continue;
        }
        rows += 1;
        let a: Vec<f64> = c[2..9].iter().filter_map(|s| s.parse().ok()).collect();
        let got = f(c[1], &a);
        if c[9] != "-" {
            let want = c[9].strip_prefix("InvalidInput:").unwrap();
            assert!(
                matches!(got, Err(Error::InvalidInput {name, ..}) if name == want),
                "{line}: {got:?}"
            );
            continue;
        }
        let (o, tol): (f64, f64) = (c[10].parse().unwrap(), c[12].parse().unwrap());
        let y = got.unwrap();
        assert!(diff(y, o, c[13]).abs() <= tol, "route O: {line}: {y}");
        let x: f64 = c[14].parse().unwrap();
        assert!(
            diff(y, x, c[13]).abs() <= tol + diff(x, o, c[13]).abs(),
            "route X: {line}: {y}"
        );
    }
    rows
}

#[test]
fn replay_sun_local() {
    assert_eq!(
        replay("equation_of_time", |_, a| equation_of_time(a[0])),
        64
    );
    assert_eq!(
        replay("sun_hour_angle", |_, a| sun_hour_angle(a[0], a[1], a[2])),
        52
    );
    assert_eq!(
        replay("sun_horizontal", |v, a| {
            sun_horizontal(a[0], a[1], a[2], a[3]).map(|q| {
                if v == "azimuth" {
                    q.azimuth
                } else {
                    q.altitude
                }
            })
        }),
        96
    );
}
#[test]
fn annual_bounds_and_mean() {
    let mut sum = 0.0;
    for day in 0..365 {
        let e = equation_of_time(2_461_041.5 + f64::from(day)).unwrap();
        assert!(e.abs() < 0.0745);
        sum += e;
    }
    assert!((sum / 365.0).abs() < 0.0002);
}
#[test]
fn meridian_and_longitude_periodicity() {
    for jd in [
        2_451_545.0,
        2_461_041.5,
        2_451_545.0 - 365_250.0,
        2_451_545.0 + 365_250.0,
    ] {
        let h = sun_hour_angle(jd, 0.0, 0.0).unwrap();
        for latitude in [-FRAC_PI_2, -0.7, 0.0, 0.7, FRAC_PI_2] {
            let q = sun_horizontal(jd, 0.0, latitude, -h).unwrap();
            assert!(q.azimuth.sin().abs() < 1e-12);
            let r = sun_horizontal(jd, 0.0, latitude, TAU - h).unwrap();
            assert!(diff(q.azimuth, r.azimuth, "tau").abs() < 1e-12);
            assert!((q.altitude - r.altitude).abs() < 1e-12);
        }
        assert!(sun_hour_angle(jd, 0.0, 1e300).unwrap().is_finite());
    }
}
