//! Lunar local coordinates: generated O/X replay and geometric properties.
use core::f64::consts::{FRAC_PI_2, PI, TAU};
use ricemath_sky::moon::{moon_horizontal, moon_topocentric};
use ricemath_sky::{
    Error, angular_separation, equatorial_to_horizontal, greenwich_apparent_sidereal_time,
    moon_position, tt_from_ut1,
};

fn difference(y: f64, o: f64, cyclic: bool) -> f64 {
    if cyclic {
        (y - o + PI).rem_euclid(TAU) - PI
    } else {
        y - o
    }
}

#[test]
fn replay_moon_local() {
    let mut count = [0; 2];
    for line in include_str!("data/moon_local.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
    {
        let c: Vec<_> = line.split('\t').collect();
        assert_eq!(c.len(), 12);
        let a: Vec<f64> = c[2..7].iter().map(|s| s.parse().unwrap()).collect();
        let horizontal = c[0] == "moon_horizontal";
        count[usize::from(horizontal)] += 1;
        let got = if horizontal {
            moon_horizontal(a[0], a[1], a[2], a[3], a[4]).map(|q| {
                if c[1] == "azimuth" {
                    q.azimuth
                } else {
                    q.altitude
                }
            })
        } else {
            moon_topocentric(a[0], a[1], a[2], a[3], a[4]).map(|q| {
                if c[1] == "right_ascension" {
                    q.right_ascension
                } else {
                    q.declination
                }
            })
        };
        if c[7] != "-" {
            assert!(
                matches!(got, Err(Error::InvalidInput { name, .. }) if name == c[7]),
                "{line}: {got:?}"
            );
        } else {
            let o: f64 = c[8].parse().unwrap();
            let x: f64 = c[9].parse().unwrap();
            let tol: f64 = c[10].parse().unwrap();
            let cyclic = c[11] == "tau";
            let y = got.unwrap();
            assert!(difference(y, o, cyclic).abs() <= tol, "O: {line}: {y}");
            assert!(difference(y, x, cyclic).abs() <= tol, "X: {line}: {y}");
        }
    }
    assert_eq!(count, [2172, 2172]);
}

#[test]
fn parallax_and_horizon_properties() {
    let mut above = 0;
    for k in 0..30 {
        let jd = 2_433_282.5 + f64::from(k) * 36_524.0 / 29.0;
        let tt = tt_from_ut1(jd, 69.0).unwrap();
        let m = moon_position(tt).unwrap();
        for lat in [-FRAC_PI_2, -0.7, 0.0, 0.7, FRAC_PI_2] {
            for lon in [-PI, 0.0, 1.7] {
                for height in [0.0, 2000.0] {
                    let q = moon_topocentric(jd, 69.0, lat, lon, height).unwrap();
                    let h = moon_horizontal(jd, 69.0, lat, lon, height).unwrap();
                    let separation = angular_separation(
                        m.right_ascension,
                        m.declination,
                        q.right_ascension,
                        q.declination,
                    )
                    .unwrap();
                    // Elevated observers need their radius included in the parallax bound.
                    assert!(separation <= m.parallax * (1.0 + height / 6_378_140.0) + 1e-11);
                    assert!((0.0..TAU).contains(&q.right_ascension));
                    assert!(q.declination.abs() <= FRAC_PI_2);
                    assert!((0.0..TAU).contains(&h.azimuth));
                    assert!(h.altitude.abs() <= FRAC_PI_2);
                    let lst = greenwich_apparent_sidereal_time(jd, tt).unwrap() + lon;
                    let geo = equatorial_to_horizontal(lst - m.right_ascension, m.declination, lat)
                        .unwrap();
                    if geo.altitude > 0.0 {
                        above += 1;
                        assert!(h.altitude <= geo.altitude + 1e-11);
                    }
                    let periodic = moon_horizontal(jd, 69.0, lat, lon + TAU, height).unwrap();
                    assert!(difference(h.azimuth, periodic.azimuth, true).abs() < 1e-11);
                    assert!((h.altitude - periodic.altitude).abs() < 1e-11);
                }
            }
        }
    }
    assert!(above > 100);
}
