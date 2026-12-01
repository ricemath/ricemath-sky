//! Given generated fields and successive events, searches meet routes O and P.
mod common;
use common::num;
use ricemath_sky::Error;
use ricemath_sky::phases::{next_moon_apsis, next_moon_node};
#[test]
fn replay_moon_events() {
    let mut counts = (0, 0);
    for line in include_str!("data/moon_apsides.tsv").lines().skip(5) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 15);
        assert_eq!(f[14], "-");
        let start = num(f[2]);
        let result = match f[0] {
            "next_moon_apsis" => {
                next_moon_apsis(start).map(|m| [f64::from(m.perigee), m.jd_tt, m.distance])
            }
            "next_moon_node" => {
                next_moon_node(start).map(|m| [f64::from(m.ascending), m.jd_tt, f64::NAN])
            }
            _ => panic!("unknown event"),
        };
        if f[9] == "-" {
            let actual = result.unwrap()[match f[1] {
                "perigee" | "ascending" => 0,
                "jd_tt" => 1,
                "distance" => 2,
                _ => panic!("unknown field"),
            }];
            assert!(
                (actual - num(f[10])).abs() <= num(f[12]),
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
