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
    let mut above = 0;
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
            moon_horizontal(a[0], a[1], a[2], a[3], a[4]).map(|q| [q.azimuth, q.altitude])
        } else {
            moon_topocentric(a[0], a[1], a[2], a[3], a[4])
                .map(|q| [q.right_ascension, q.declination])
        }
        .map(|q| q[usize::from(matches!(c[1], "altitude" | "declination"))]);
        if c[7] == "-" {
            let o: f64 = c[8].parse().unwrap();
            let x: f64 = c[9].parse().unwrap();
            let tol: f64 = c[10].parse().unwrap();
            let cyclic = c[11] == "tau";
            let y = got.unwrap();
            assert!(difference(y, o, cyclic).abs() <= tol, "O: {line}: {y}");
            assert!(difference(y, x, cyclic).abs() <= tol, "X: {line}: {y}");
            if c[1] == "altitude" {
                above += usize::from(properties(&a));
            }
        } else {
            assert!(
                matches!(got, Err(Error::InvalidInput { name, .. }) if name == c[7]),
                "{line}: {got:?}"
            );
        }
    }
    assert!(above > 100);
    assert_eq!(count, [2172, 2172]);
}

fn properties(a: &[f64]) -> bool {
    let [jd, dt, lat, lon, height]: [f64; 5] = a.try_into().unwrap();
    let tt = tt_from_ut1(jd, dt).unwrap();
    let m = moon_position(tt).unwrap();
    let q = moon_topocentric(jd, dt, lat, lon, height).unwrap();
    let h = moon_horizontal(jd, dt, lat, lon, height).unwrap();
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
    let geo = equatorial_to_horizontal(lst - m.right_ascension, m.declination, lat).unwrap();
    if geo.altitude > 0.0 {
        assert!(h.altitude <= geo.altitude + 1e-11);
    }
    geo.altitude > 0.0
}
