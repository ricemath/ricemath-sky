//! Lunar eclipse routes O, X and P, including model boundary errors.
use ricemath_sky::Error;
use ricemath_sky::moon::moon_position;
use ricemath_sky::phases::{LunarEclipseKind, lunar_shadow_radii, next_lunar_eclipse};

#[test]
fn replay_lunar_eclipse() {
    // Given generated rows, when each API runs, then all fields and errors match O and X.
    let mut counts = [0; 3];
    for line in include_str!("data/lunar_eclipse.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
    {
        let c: Vec<_> = line.split('\t').collect();
        assert_eq!(c.len(), 15);
        let start = c[2].parse().unwrap();
        let result = if c[0] == "lunar_shadow_radii" {
            counts[0] += 1;
            lunar_shadow_radii(start).map(|(u, p)| if c[1] == "umbra" { u } else { p })
        } else {
            counts[1] += 1;
            next_lunar_eclipse(start).map(|e| match c[1] {
                "kind" => match e.kind {
                    LunarEclipseKind::Penumbral => 0.0,
                    LunarEclipseKind::Partial => 1.0,
                    LunarEclipseKind::Total => 2.0,
                },
                "jd_tt" => e.jd_tt,
                "separation" => e.separation,
                "umbral_magnitude" => e.umbral_magnitude,
                "penumbral_magnitude" => e.penumbral_magnitude,
                field => unreachable!("unknown field {field}"),
            })
        };
        if c[9] != "-" {
            counts[2] += 1;
            assert!(
                matches!(result, Err(Error::InvalidInput { name: "jd_tt", .. })),
                "{line}"
            );
        } else {
            let (o, x, tol): (f64, f64, f64) = (
                c[10].parse().unwrap(),
                c[14].parse().unwrap(),
                c[12].parse().unwrap(),
            );
            let y = result.unwrap();
            assert!(
                (y - o).abs() <= tol,
                "O: {line}; got {y}; error {}",
                (y - o).abs()
            );
            assert!((y - x).abs() <= tol + (x - o).abs(), "X: {line}; got {y}");
        }
    }
    assert_eq!(counts, [25, 157, 12]);
}

#[test]
fn lunar_eclipse_geometry_and_sequence() {
    // Given successive starts, when eclipses are found, then geometry and lunations agree.
    let mut start = 2_451_545.0;
    let mut kinds = [false; 3];
    for _ in 0..18 {
        let e = next_lunar_eclipse(start).unwrap();
        assert!(e.jd_tt > start);
        let m = moon_position(e.jd_tt).unwrap();
        assert!(m.latitude.abs() < 1.6_f64.to_radians());
        assert!(e.umbral_magnitude < e.penumbral_magnitude && e.penumbral_magnitude > 0.0);
        let (u, p) = lunar_shadow_radii(e.jd_tt).unwrap();
        let r = (1737.4 / m.distance).asin();
        assert!(u > 0.0 && u < p && e.separation < p + r);
        let index = match e.kind {
            LunarEclipseKind::Total => {
                assert!(e.separation <= u - r);
                2
            }
            LunarEclipseKind::Partial => {
                assert!(e.separation > u - r && e.separation < u + r);
                1
            }
            LunarEclipseKind::Penumbral => {
                assert!(e.separation >= u + r);
                0
            }
        };
        kinds[index] = true;
        let next = next_lunar_eclipse(e.jd_tt + 1.0).unwrap();
        let months = ((next.jd_tt - e.jd_tt) / 29.5).round();
        assert!((1.0..=8.0).contains(&months));
        assert!((next.jd_tt - e.jd_tt - 29.5 * months).abs() < 1.5);
        start = e.jd_tt + 1.0;
    }
    assert!(kinds.into_iter().all(|seen| seen));
}
