//! Given model epochs, event fields replay route O and consecutive events obey route P.
use ricemath_sky::Error;
use ricemath_sky::phases::{next_moon_apsis, next_moon_node};

/// Given generated field rows, when searched, then each result meets its bound or error.
#[test]
fn replay_moon_events() {
    let mut values = 0;
    let mut errors = 0;
    for line in include_str!("data/moon_apsides.tsv").lines() {
        if line.starts_with('#') || line.starts_with("function") {
            continue;
        }
        let fields: Vec<_> = line.split('\t').collect();
        let [
            function,
            variant,
            start,
            _,
            _,
            _,
            _,
            _,
            _,
            error,
            oracle,
            _,
            tol,
            _,
            x,
        ] = fields.as_slice()
        else {
            panic!("bad fixture row: {line}");
        };
        assert_eq!(*x, "-");
        let start = start.parse().unwrap();
        let result = match *function {
            "next_moon_apsis" => next_moon_apsis(start).map(|m| match *variant {
                "perigee" => f64::from(m.perigee),
                "jd_tt" => m.jd_tt,
                "distance" => m.distance,
                _ => panic!("unknown apsis field"),
            }),
            "next_moon_node" => next_moon_node(start).map(|m| match *variant {
                "ascending" => f64::from(m.ascending),
                "jd_tt" => m.jd_tt,
                _ => panic!("unknown node field"),
            }),
            _ => panic!("unknown event"),
        };
        if *error == "-" {
            let expected: f64 = oracle.parse().unwrap();
            let bound: f64 = tol.parse().unwrap();
            let actual = result.unwrap();
            assert!((actual - expected).abs() <= bound, "{line}: got {actual}");
            values += 1;
        } else {
            assert_eq!(*error, "InvalidInput:jd_tt");
            assert!(matches!(
                result,
                Err(Error::InvalidInput { name: "jd_tt", .. })
            ));
            errors += 1;
        }
    }
    assert_eq!(values, 150);
    assert_eq!(errors, 15);
}

/// Given successive apsides, when searched past each event, then type and distance alternate.
#[test]
fn apsides_alternate() {
    for start in [2_451_545.0] {
        let mut previous = next_moon_apsis(start).unwrap();
        for _ in 0..2 {
            let next = next_moon_apsis(previous.jd_tt + 0.001).unwrap();
            assert_ne!(previous.perigee, next.perigee);
            assert!(
                (12.0..17.0).contains(&(next.jd_tt - previous.jd_tt)),
                "{previous:?} -> {next:?}"
            );
            assert_eq!(next.perigee, next.distance < 370_000.0);
            previous = next;
        }
    }
}

/// Given successive nodes, when searched past each event, then direction alternates.
#[test]
fn nodes_alternate() {
    for start in [2_451_545.0, 2_461_041.5] {
        let mut previous = next_moon_node(start).unwrap();
        for _ in 0..2 {
            let next = next_moon_node(previous.jd_tt + 0.001).unwrap();
            assert_ne!(previous.ascending, next.ascending);
            assert!(
                (12.5..15.0).contains(&(next.jd_tt - previous.jd_tt)),
                "{previous:?} -> {next:?}"
            );
            previous = next;
        }
    }
}

/// Given model extrema near 2000 and nodes near 2026, the rounded spacing bounds are not global.
#[test]
fn short_model_intervals() {
    let a = next_moon_apsis(2_451_590.0).unwrap();
    let b = next_moon_apsis(a.jd_tt + 0.001).unwrap();
    assert!(a.perigee && !b.perigee && b.jd_tt - a.jd_tt < 12.0);
    let a = next_moon_node(2_461_171.0).unwrap();
    let b = next_moon_node(a.jd_tt + 0.001).unwrap();
    assert!(a.ascending && !b.ascending && b.jd_tt - a.jd_tt < 12.5);
}
