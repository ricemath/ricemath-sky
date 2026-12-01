//! Given a generated season table, both searches replay its values and errors.

use core::f64::consts::{FRAC_PI_2, TAU};
use ricemath_sky::Error;
use ricemath_sky::constants::{J2000, JD_SPAN};
use ricemath_sky::sun::sun_position;
use ricemath_sky::sun_events::{equinox_solstice, next_solar_longitude};
use ricemath_sky::time::julian_day;

#[test]
fn replay_seasons() {
    let mut values = 0;
    let mut errors = 0;
    for line in include_str!("data/seasons.tsv").lines() {
        if line.starts_with('#') || line.starts_with("function") {
            continue;
        }
        let c: Vec<_> = line.split('\t').collect();
        assert_eq!(c.len(), 15);
        let result = if c[0] == "equinox_solstice" {
            equinox_solstice(c[2].parse().unwrap(), c[3].parse().unwrap())
        } else {
            assert_eq!(c[0], "next_solar_longitude");
            next_solar_longitude(c[2].parse().unwrap(), c[3].parse().unwrap())
        };
        if c[9] == "-" {
            let y = result.unwrap();
            let o: f64 = c[10].parse().unwrap();
            let tol: f64 = c[12].parse().unwrap();
            let x: f64 = c[14].parse().unwrap();
            assert!((y - o).abs() <= tol, "{line}: got {y}");
            assert!((y - x).abs() <= tol + (x - o).abs());
            values += 1;
        } else {
            match result {
                Err(Error::InvalidInput { name, .. }) => {
                    assert_eq!(c[9], format!("InvalidInput:{name}"));
                }
                other => panic!("{line}: {other:?}"),
            }
            errors += 1;
        }
    }
    assert_eq!(values, 200);
    assert!(errors >= 12);
}

/// Given each epoch, seasonal gaps and successive March years have bounded lengths.
#[test]
fn seasonal_order_and_year_length() {
    for year in (1001..=2998).step_by(101) {
        let march = equinox_solstice(year, 0).unwrap();
        let mut previous = march;
        for k in 1..=4 {
            let next = equinox_solstice(year + i32::from(k == 4), k % 4).unwrap();
            assert!((88.0..=95.0).contains(&(next - previous)));
            previous = next;
        }
        assert!((previous - march - 365.24).abs() <= 0.01);
    }
}

/// Given wraparound and exact starting longitudes, the next crossing is strictly later.
#[test]
fn next_is_after_start_and_at_target() {
    let start = julian_day(2024, 3, 1.0).unwrap();
    for target in [0.0, FRAC_PI_2, TAU - 1e-9, 1e-9, -TAU, 9.0 * TAU] {
        let next = next_solar_longitude(start, target).unwrap();
        assert!(next > start && next - start < 370.0);
        let angle = sun_position(next).unwrap().apparent_longitude;
        let residual =
            (angle - target + core::f64::consts::PI).rem_euclid(TAU) - core::f64::consts::PI;
        assert!(residual.abs() < 1e-9);
    }
    let target = sun_position(start).unwrap().apparent_longitude;
    assert!(next_solar_longitude(start, target).unwrap() - start > 360.0);
    assert!(next_solar_longitude(J2000 - JD_SPAN, 0.0).is_ok());
    assert!(matches!(
        next_solar_longitude(J2000 + JD_SPAN, 0.0),
        Err(Error::InvalidInput { name: "jd_tt", .. })
    ));
}
