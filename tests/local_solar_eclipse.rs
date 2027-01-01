//! Local circumstances of a solar eclipse: routes O, X and P of `spec/local_solar_eclipse.yaml`.

use ricemath_sky::Error;
use ricemath_sky::phases::{
    LocalContact, LocalSolarEclipse, LocalSolarEclipseKind, local_solar_eclipse, next_solar_eclipse,
};

const DATA: &str = include_str!("reference/local_solar_eclipse.tsv");

fn number(text: &str) -> f64 {
    text.parse().unwrap()
}

/// The value of one reference field; `None` when the result has no such field.
fn field(e: Option<LocalSolarEclipse>, name: &str) -> Option<f64> {
    if name == "kind" {
        return Some(e.map_or(0.0, |e| match e.kind {
            LocalSolarEclipseKind::Partial => 1.0,
            LocalSolarEclipseKind::Annular => 2.0,
            LocalSolarEclipseKind::Total => 3.0,
        }));
    }
    let e = e?;
    let of =
        |c: Option<LocalContact>, alt: bool| c.map(|c| if alt { c.sun_altitude } else { c.jd_tt });
    let alt = name.ends_with("_alt");
    match name.trim_end_matches("_alt") {
        "max" => of(Some(e.maximum), alt),
        "c1" => of(Some(e.first_contact), alt),
        "c2" => of(e.second_contact, alt),
        "c3" => of(e.third_contact, alt),
        "c4" => of(Some(e.fourth_contact), alt),
        "magnitude" => Some(e.magnitude),
        "ratio" => Some(e.moon_sun_ratio),
        _ => None,
    }
}

#[test]
fn replay_local_solar_eclipse() {
    // Given the mpmath and numpy references, when local_solar_eclipse runs, then each field
    // is within the tolerance of its row.
    let mut rows = 0;
    for line in DATA
        .lines()
        .filter(|l| l.starts_with("local_solar_eclipse\t"))
    {
        let c: Vec<&str> = line.split('\t').collect();
        let result = local_solar_eclipse(
            number(c[2]),
            number(c[3]),
            number(c[4]),
            number(c[5]),
            number(c[6]),
        )
        .unwrap();
        let y = field(result, c[1]).unwrap_or_else(|| panic!("no field: {line}"));
        let (o, tol, x) = (number(c[7]), number(c[9]), number(c[10]));
        assert!((y - o).abs() <= tol, "{line}: got {y}");
        assert!((y - x).abs() <= tol + (x - o).abs(), "{line}: got {y}");
        rows += 1;
    }
    assert!(rows > 50, "{rows}");
}

#[test]
fn local_solar_eclipse_properties() {
    // Given the greatest eclipse after 2024-01-01, when the circumstances at Dallas are asked,
    // then it is total, the contacts are in time order and the Sun is up.
    let greatest = next_solar_eclipse(2_460_310.5).unwrap();
    let (lat, lon) = (32.78_f64.to_radians(), (-96.80_f64).to_radians());
    let e = local_solar_eclipse(greatest.jd_tt, 69.0, lat, lon, 150.0)
        .unwrap()
        .unwrap();
    assert_eq!(e.kind, LocalSolarEclipseKind::Total);
    assert!(e.magnitude >= 1.0 && e.moon_sun_ratio > 1.0);
    let times = [
        e.first_contact,
        e.second_contact.unwrap(),
        e.maximum,
        e.third_contact.unwrap(),
        e.fourth_contact,
    ];
    assert!(times.windows(2).all(|w| w[0].jd_tt < w[1].jd_tt));
    assert!(times.iter().all(|c| c.sun_altitude > 0.0));
}

#[test]
fn local_solar_eclipse_rejects_invalid_inputs() {
    // Given one input out of range, when the function runs, then the error names it; the
    // edges of the ranges are accepted.
    let good = [2_460_409.26, 69.0, 0.5, -1.7, 100.0];
    let bad = [
        (0, f64::NAN, "jd_tt"),
        (0, 2_451_545.0 + 365_251.0, "jd_tt"),
        (1, 2e6, "delta_t"),
        (2, 1.6, "latitude"),
        (3, f64::INFINITY, "longitude"),
        (4, 2e5, "height_m"),
    ];
    for (index, value, want) in bad {
        let mut a = good;
        a[index] = value;
        let got = local_solar_eclipse(a[0], a[1], a[2], a[3], a[4]);
        assert!(
            matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
            "{want}: {got:?}"
        );
    }
    for latitude in [-core::f64::consts::FRAC_PI_2, core::f64::consts::FRAC_PI_2] {
        assert!(local_solar_eclipse(good[0], 69.0, latitude, 0.0, 0.0).is_ok());
    }
}

/// Given exact observer inputs, when propagated, then every real field keeps the plain bits.
#[test]
fn uncertain_local_eclipse_preserves_all_plain_fields() {
    use ricemath_sky::phases::local_solar_eclipse_u;
    use ricemath_sky::uncertain::Measured;
    let x = [
        2_460_409.26,
        69.0,
        32.78_f64.to_radians(),
        (-96.80_f64).to_radians(),
        150.0,
    ];
    let p = local_solar_eclipse(x[0], x[1], x[2], x[3], x[4])
        .unwrap()
        .unwrap();
    let [a, b, c, d, e] = x.map(Measured::exact);
    let u = local_solar_eclipse_u(a, b, c, d, e).unwrap().unwrap();
    assert_eq!(u.kind, p.kind);
    assert_eq!(u.magnitude.value.to_bits(), p.magnitude.to_bits());
    assert_eq!(u.moon_sun_ratio.value.to_bits(), p.moon_sun_ratio.to_bits());
    for (v, w) in [
        (Some(p.maximum), Some(u.maximum)),
        (Some(p.first_contact), Some(u.first_contact)),
        (p.second_contact, u.second_contact),
        (p.third_contact, u.third_contact),
        (Some(p.fourth_contact), Some(u.fourth_contact)),
    ] {
        assert_eq!(v.is_some(), w.is_some());
        if let (Some(v), Some(w)) = (v, w) {
            assert_eq!(v.jd_tt.to_bits(), w.jd_tt.value.to_bits());
            assert_eq!(v.sun_altitude.to_bits(), w.sun_altitude.value.to_bits());
            assert_eq!(w.jd_tt.std_dev, 0.0);
            assert_eq!(w.sun_altitude.std_dev, 0.0);
        }
    }
    assert_eq!(u.magnitude.std_dev, 0.0);
    assert_eq!(u.moon_sun_ratio.std_dev, 0.0);
}

/// Given a small independent longitude error, when sampled with a fixed seed, then
/// magnitude uncertainty agrees with the empirical linear response.
#[test]
fn uncertain_local_eclipse_matches_fixed_seed_monte_carlo() {
    use ricemath_sky::phases::local_solar_eclipse_u;
    use ricemath_sky::uncertain::Measured;
    let lon = (-96.80_f64).to_radians();
    let lat = 32.78_f64.to_radians();
    let sigma = 1e-4;
    let u = local_solar_eclipse_u(
        Measured::exact(2_460_409.26),
        Measured::exact(69.0),
        Measured::exact(lat),
        Measured::new(lon, sigma).unwrap(),
        Measured::exact(150.0),
    )
    .unwrap()
    .unwrap();
    let center = local_solar_eclipse(2_460_409.26, 69.0, lat, lon, 150.0)
        .unwrap()
        .unwrap();
    assert_eq!(u.magnitude.value.to_bits(), center.magnitude.to_bits());
    let mut seed = 20_261_231_u64;
    let mut xx = 0.0;
    let mut yy = 0.0;
    // Antithetic pairs remove the mean and quadratic response. Normalise by the
    // sampled input variance to avoid finite-sample noise in this derivative check.
    for _ in 0..32 {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        let fraction = f64::from(u32::try_from(seed >> 32).unwrap()) / f64::from(u32::MAX);
        let dx = sigma * (0.5 + fraction);
        let a = local_solar_eclipse(2_460_409.26, 69.0, lat, lon + dx, 150.0)
            .unwrap()
            .unwrap();
        let b = local_solar_eclipse(2_460_409.26, 69.0, lat, lon - dx, 150.0)
            .unwrap()
            .unwrap();
        xx += dx * dx;
        let d = (a.magnitude - b.magnitude) / 2.0;
        yy += d * d;
    }
    let sampled = sigma * (yy / xx).sqrt();
    assert!(
        (u.magnitude.std_dev / sampled - 1.0).abs() <= 1e-6,
        "{} {sampled}",
        u.magnitude.std_dev
    );
    assert!(u.moon_sun_ratio.std_dev.is_finite() && u.moon_sun_ratio.std_dev > 0.0);
}

/// Given an invalid central input or no eclipse, when propagated, then the plain outcome is retained.
#[test]
fn uncertain_local_eclipse_retains_errors_and_no_eclipse() {
    use ricemath_sky::phases::local_solar_eclipse_u;
    use ricemath_sky::uncertain::{Measured, UncertainError};
    let r = local_solar_eclipse_u(
        Measured::exact(f64::NAN),
        Measured::exact(69.0),
        Measured::exact(0.5),
        Measured::exact(0.0),
        Measured::exact(0.0),
    );
    assert!(matches!(
        r,
        Err(UncertainError::Plain(Error::InvalidInput {
            name: "jd_tt",
            ..
        }))
    ));
    let p = local_solar_eclipse(2_451_545.0, 64.0, 0.0, 0.0, 0.0).unwrap();
    let r = local_solar_eclipse_u(
        Measured::exact(2_451_545.0),
        Measured::exact(64.0),
        Measured::exact(0.0),
        Measured::exact(0.0),
        Measured::exact(0.0),
    )
    .unwrap();
    assert_eq!(p.is_none(), r.is_none());
    assert!(r.is_none());
}

/// Given every generated local-eclipse case, when exact inputs run, then kind and contact
/// presence agree; this covers partial, annular, total and absent eclipses.
#[test]
fn uncertain_local_eclipse_keeps_reference_case_shapes() {
    use ricemath_sky::phases::local_solar_eclipse_u;
    use ricemath_sky::uncertain::Measured;
    for line in DATA
        .lines()
        .filter(|l| l.starts_with("local_solar_eclipse\tkind\t"))
    {
        let c: Vec<&str> = line.split('\t').collect();
        let x = [
            number(c[2]),
            number(c[3]),
            number(c[4]),
            number(c[5]),
            number(c[6]),
        ];
        let p = local_solar_eclipse(x[0], x[1], x[2], x[3], x[4]).unwrap();
        let [a, b, c, d, e] = x.map(Measured::exact);
        let u = local_solar_eclipse_u(a, b, c, d, e).unwrap();
        assert_eq!(p.is_some(), u.is_some());
        if let (Some(p), Some(u)) = (p, u) {
            assert_eq!(p.kind, u.kind);
            assert_eq!(p.second_contact.is_some(), u.second_contact.is_some());
            assert_eq!(p.third_contact.is_some(), u.third_contact.is_some());
        }
    }
}
