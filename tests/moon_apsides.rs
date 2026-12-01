//! Given generated fields and successive events, searches meet routes O and P.
use ricemath_sky::Error;
use ricemath_sky::phases::{next_moon_apsis, next_moon_node};
#[test]
fn replay_moon_events() {
    let mut counts = (0, 0);
    for line in include_str!("data/moon_apsides.tsv").lines().skip(6) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 15);
        assert_eq!(f[14], "-");
        let start = f[2].parse().unwrap();
        let result = match f[0] {
            "next_moon_apsis" => next_moon_apsis(start).map(|m| match f[1] {
                "perigee" => f64::from(m.perigee),
                "jd_tt" => m.jd_tt,
                "distance" => m.distance,
                _ => panic!("unknown apsis field"),
            }),
            "next_moon_node" => next_moon_node(start).map(|m| match f[1] {
                "ascending" => f64::from(m.ascending),
                "jd_tt" => m.jd_tt,
                _ => panic!("unknown node field"),
            }),
            _ => panic!("unknown event"),
        };
        if f[9] == "-" {
            let actual = result.unwrap();
            assert!(
                (actual - f[10].parse::<f64>().unwrap()).abs() <= f[12].parse().unwrap(),
                "{line}: {actual}"
            );
            counts.0 += 1;
        } else {
            assert_eq!(f[9], "InvalidInput:jd_tt");
            assert!(matches!(
                result,
                Err(Error::InvalidInput { name: "jd_tt", .. })
            ));
            counts.1 += 1;
        }
    }
    assert_eq!(counts, (150, 15));
}
/// Given successive events, when advancing past each, then directions and distances alternate.
#[test]
fn events_alternate() {
    let mut a = next_moon_apsis(2_451_545.0).unwrap();
    let mut n = next_moon_node(2_451_545.0).unwrap();
    for _ in 0..2 {
        let b = next_moon_apsis(a.jd_tt + 0.001).unwrap();
        assert_ne!(a.perigee, b.perigee);
        assert!((12.0..17.0).contains(&(b.jd_tt - a.jd_tt)));
        assert_eq!(b.perigee, b.distance < 370_000.0);
        let m = next_moon_node(n.jd_tt + 0.001).unwrap();
        assert_ne!(n.ascending, m.ascending);
        assert!((12.5..15.0).contains(&(m.jd_tt - n.jd_tt)));
        (a, n) = (b, m);
    }
}
/// Given short model intervals, when searched, then rounded spacing bounds are not global.
#[test]
fn short_model_intervals() {
    let a = next_moon_apsis(2_451_590.0).unwrap();
    let b = next_moon_apsis(a.jd_tt + 0.001).unwrap();
    assert!(a.perigee && !b.perigee && b.jd_tt - a.jd_tt < 12.0);
    let a = next_moon_node(2_461_171.0).unwrap();
    let b = next_moon_node(a.jd_tt + 0.001).unwrap();
    assert!(a.ascending && !b.ascending && b.jd_tt - a.jd_tt < 12.5);
}
