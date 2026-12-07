//! Solar eclipse routes O, X and P, including model boundary errors.
use ricemath_sky::Error;
use ricemath_sky::phases::{Quarter, SolarEclipseKind, next_moon_quarter, next_solar_eclipse};
#[test]
fn replay_solar_eclipse() {
    // Given generated rows, when the API runs, then all fields and errors match O and X.
    let (mut rows, mut errors, mut kinds) = (0, 0, [false; 3]);
    for line in include_str!("data/solar_eclipse.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
    {
        let c: Vec<_> = line.split('\t').collect();
        assert_eq!(c.len(), 15);
        let result = next_solar_eclipse(c[2].parse().unwrap()).map(|e| match c[1] {
            "kind" => match e.kind {
                SolarEclipseKind::Partial => 0.0,
                SolarEclipseKind::Annular => 1.0,
                SolarEclipseKind::Total => 2.0,
            },
            "jd_tt" => e.jd_tt,
            _ => {
                assert_eq!(c[1], "axis_distance");
                e.axis_distance
            }
        });
        if c[9] != "-" {
            errors += 1;
            assert!(
                matches!(result, Err(Error::InvalidInput { name: "jd_tt", .. })),
                "{line}"
            );
            continue;
        }
        rows += 1;
        let (o, x, tol): (f64, f64, f64) = (
            c[10].parse().unwrap(),
            c[14].parse().unwrap(),
            c[12].parse().unwrap(),
        );
        let y = result.unwrap();
        if c[1] == "kind" {
            let k: f64 = c[10].parse().unwrap();
            kinds[usize::from(k > 0.5) + usize::from(k > 1.5)] = true;
        }
        assert!((y - o).abs() <= tol, "O: {line}; got {y}");
        assert!((y - x).abs() <= tol + (x - o).abs(), "X: {line}; got {y}");
    }
    assert_eq!((rows, errors), (75, 6));
    assert!(kinds.into_iter().any(|seen| seen));
}
#[test]
fn known_solar_eclipses() {
    // Given a start before a known eclipse, when searched, then date and kind agree.
    let known = [
        (2_457_986.5, SolarEclipseKind::Total),   // 2017-08-21
        (2_458_666.5, SolarEclipseKind::Total),   // 2019-07-02
        (2_459_021.5, SolarEclipseKind::Annular), // 2020-06-21
        (2_460_231.5, SolarEclipseKind::Annular), // 2023-10-14
        (2_460_408.5, SolarEclipseKind::Total),   // 2024-04-08
    ];
    for (day, kind) in known {
        let e = next_solar_eclipse(day - 20.0).unwrap();
        // Greatest eclipse falls on that calendar day (0.5 day window from midnight to noon edge).
        assert!(e.jd_tt >= day && e.jd_tt < day + 1.0, "{day}: {}", e.jd_tt);
        assert_eq!(e.kind, kind, "{day}");
    }
}
#[test]
fn solar_eclipse_near_new_moon() {
    // Given successive eclipses, when compared with new Moons, then each is within 0.3 day.
    let mut start = 2_451_545.0;
    for _ in 0..12 {
        let e = next_solar_eclipse(start).unwrap();
        let mut cursor = e.jd_tt - 3.0;
        let new = loop {
            let q = next_moon_quarter(cursor).unwrap();
            cursor = q.jd_tt + 1e-7;
            if q.quarter == Quarter::New {
                break q.jd_tt;
            }
        };
        assert!((new - e.jd_tt).abs() < 0.3 && e.axis_distance < 1.6);
        start = e.jd_tt + 1.0;
    }
}
