//! Given generated calendar references, replay values and named errors, then check properties.
use ricemath_sky::Error;
use ricemath_sky::time::{
    day_of_week, day_of_year, gregorian_easter, jd_from_unix, julian_day, unix_from_jd,
};

#[test]
fn replay_calendar() {
    let mut count = 0;
    for line in include_str!("data/calendar.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
    {
        let c: Vec<_> = line.split('\t').collect();
        assert_eq!(c.len(), 10);
        let result = match c[0] {
            "day_of_week" => day_of_week(c[1].parse().unwrap()).map(|v| (f64::from(v), 0)),
            "day_of_year" => day_of_year(
                c[1].parse().unwrap(),
                c[2].parse().unwrap(),
                c[3].parse().unwrap(),
            )
            .map(|v| (f64::from(v), 0)),
            "gregorian_easter" => {
                gregorian_easter(c[1].parse().unwrap()).map(|(m, d)| (f64::from(m), d))
            }
            "jd_from_unix" => jd_from_unix(c[1].parse().unwrap()).map(|v| (v, 0)),
            "unix_from_jd" => unix_from_jd(c[1].parse().unwrap()).map(|v| (v, 0)),
            _ => panic!("unknown function: {line}"),
        };
        if c[4] == "-" {
            let (value, day) = result.unwrap();
            let tol: f64 = c[7].parse().unwrap();
            for reference in [c[5], c[8]].into_iter().filter(|s| *s != "-") {
                assert!(
                    (value - reference.parse::<f64>().unwrap()).abs() <= tol,
                    "{line}: {value}"
                );
            }
            for reference in [c[6], c[9]].into_iter().filter(|s| *s != "-") {
                assert_eq!(day, reference.parse::<u32>().unwrap(), "{line}");
            }
        } else {
            match result {
                Err(Error::InvalidInput { name, .. }) => {
                    assert_eq!(c[4], format!("InvalidInput:{name}"));
                }
                other => panic!("{line}: {other:?}"),
            }
        }
        count += 1;
    }
    assert!(count >= 170);
}

#[test]
fn calendar_properties() {
    for year in -9999..=9999 {
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        assert_eq!(day_of_year(year, 12, 31), Ok(if leap { 366 } else { 365 }));
        let jd = julian_day(year, 1, 1.0).unwrap();
        for offset in 0..7 {
            assert_eq!(
                day_of_week(jd + f64::from(offset)),
                Ok((day_of_week(jd).unwrap() + offset) % 7)
            );
        }
        if year >= 1583 {
            let (m, d) = gregorian_easter(year).unwrap();
            assert!((m == 3 && (22..=31).contains(&d)) || (m == 4 && (1..=25).contains(&d)));
            assert_eq!(
                day_of_week(julian_day(year, m, f64::from(d)).unwrap()),
                Ok(0)
            );
        }
    }
}
