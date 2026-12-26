//! Tests of `sun_times` and `sun_times_u`: the worked examples of the task, equality with the
//! direct calls, bad inputs, the partial-day rules and the uncertain form.

use core::f64::consts::PI;

use ricemath_sky::uncertain::Measured;
use ricemath_sky::whole_task::{DayKind, sun_times, sun_times_u};
use ricemath_sky::{Error, Twilight, delta_t, julian_day, sun_rise_set, twilight};

fn near(a: Option<f64>, b: Option<f64>, tol: f64) {
    match (a, b) {
        (None, None) => {}
        (Some(x), Some(y)) => assert!((x - y).abs() <= tol, "{x} vs {y}"),
        _ => panic!("presence differs: {a:?} vs {b:?}"),
    }
}

#[test]
fn london_midsummer() {
    // Given the worked example of London on 2026-06-21, when sun_times runs, then each field agrees.
    let t = sun_times(2026, 6, 21, 1.0, 51.5, -0.1).unwrap();
    let tol = 1e-4;
    near(t.sunrise, Some(4.717_027), tol);
    near(t.noon, Some(13.037_207), tol);
    near(t.sunset, Some(21.357_295), tol);
    near(t.civil_dawn, Some(3.921_063), tol);
    near(t.civil_dusk, Some(22.153_225), tol);
    near(t.nautical_dawn, Some(2.677_480), tol);
    near(t.nautical_dusk, Some(23.396_688), tol);
    near(t.astronomical_dawn, None, tol);
    near(t.astronomical_dusk, None, tol);
    assert!((t.day_length - 16.640_268).abs() <= tol);
    assert_eq!(t.kind, DayKind::Normal);
}

#[test]
fn tromso_polar_night() {
    let t = sun_times(2026, 12, 21, 1.0, 69.65, 18.96).unwrap();
    let tol = 1e-4;
    near(t.sunrise, None, tol);
    near(t.sunset, None, tol);
    near(t.noon, Some(11.703_400), tol);
    near(t.civil_dawn, Some(9.520_183), tol);
    near(t.civil_dusk, Some(13.886_392), tol);
    near(t.nautical_dawn, Some(7.778_023), tol);
    near(t.nautical_dusk, Some(15.628_532), tol);
    near(t.astronomical_dawn, Some(6.471_635), tol);
    near(t.astronomical_dusk, Some(16.934_894), tol);
    assert_eq!(t.day_length, 0.0);
    assert_eq!(t.kind, DayKind::PolarNight);
}

#[test]
fn polar_day() {
    let t = sun_times(2026, 6, 21, 2.0, 69.65, 18.96).unwrap();
    assert_eq!(t.kind, DayKind::PolarDay);
    assert_eq!(t.day_length, 24.0);
    assert!(t.sunrise.is_none() && t.sunset.is_none());
}

#[test]
fn fields_equal_the_direct_calls() {
    for (y, m, d, off, lat, lon) in [
        (2026, 6, 21, 1.0, 51.5, -0.1),
        (2026, 12, 21, 1.0, 69.65, 18.96),
        (2024, 3, 20, -5.0, -33.9, 151.2),
    ] {
        let t = sun_times(y, m, d, off, lat, lon).unwrap();
        let start = julian_day(y, m, f64::from(d)).unwrap() - off / 24.0;
        let dt = delta_t(f64::from(y) + (f64::from(m) - 0.5) / 12.0).unwrap();
        assert_eq!(t.delta_t.to_bits(), dt.to_bits());
        let (la, lo) = (lat * (PI / 180.0), lon * (PI / 180.0));
        let h = |e: Option<f64>| e.map(|e| ((e - start) * 24.0).to_bits());
        let main = sun_rise_set(start, dt, la, lo).unwrap();
        assert_eq!(t.sunrise.map(f64::to_bits), h(main.rise));
        assert_eq!(t.noon.map(f64::to_bits), h(main.transit));
        assert_eq!(t.sunset.map(f64::to_bits), h(main.set));
        for (kind, dawn, dusk) in [
            (Twilight::Civil, t.civil_dawn, t.civil_dusk),
            (Twilight::Nautical, t.nautical_dawn, t.nautical_dusk),
            (
                Twilight::Astronomical,
                t.astronomical_dawn,
                t.astronomical_dusk,
            ),
        ] {
            let e = twilight(start, dt, la, lo, kind).unwrap();
            assert_eq!(dawn.map(f64::to_bits), h(e.rise));
            assert_eq!(dusk.map(f64::to_bits), h(e.set));
        }
        if let (Some(r), Some(s)) = (t.sunrise, t.sunset)
            && s > r
        {
            assert_eq!(t.day_length.to_bits(), (s - r).to_bits());
        }
    }
}

#[test]
fn wrong_offset_gives_the_time_with_the_sun_up() {
    // Given utc offset +12 at longitude 0, the sunset is before the sunrise in the clock day.
    let t = sun_times(2026, 3, 20, 12.0, 0.0, 0.0).unwrap();
    let (r, s) = (t.sunrise.unwrap(), t.sunset.unwrap());
    assert!(s < r);
    assert_eq!(t.day_length.to_bits(), (s + (24.0 - r)).to_bits());
    assert!((t.day_length - 12.0).abs() < 0.2);
}

fn name(r: Result<impl core::fmt::Debug, Error>) -> &'static str {
    match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}

#[test]
fn bad_inputs_name_the_argument() {
    let ok = (2026, 6, 21, 1.0, 51.5, -0.1);
    assert_eq!(name(sun_times(2026, 2, 31, ok.3, ok.4, ok.5)), "day");
    assert_eq!(name(sun_times(2026, 6, 0, ok.3, ok.4, ok.5)), "day");
    assert_eq!(name(sun_times(2026, 13, 1, ok.3, ok.4, ok.5)), "month");
    assert_eq!(name(sun_times(10_000, 6, 1, ok.3, ok.4, ok.5)), "year");
    for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 14.1, -14.1] {
        assert_eq!(
            name(sun_times(ok.0, ok.1, ok.2, v, ok.4, ok.5)),
            "utc_offset_hours"
        );
    }
    for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 90.1, -90.1] {
        assert_eq!(
            name(sun_times(ok.0, ok.1, ok.2, ok.3, v, ok.5)),
            "latitude_deg"
        );
    }
    for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 180.1, -180.1] {
        assert_eq!(
            name(sun_times(ok.0, ok.1, ok.2, ok.3, ok.4, v)),
            "longitude_deg"
        );
    }
}

#[test]
fn extreme_valid_inputs_do_not_panic() {
    for lat in [-90.0, 90.0] {
        for lon in [-180.0, 180.0] {
            let _ = sun_times(2026, 6, 21, 14.0, lat, lon);
            let _ = sun_times(2026, 12, 21, -14.0, lat, lon);
        }
    }
}

#[test]
fn measured_values_match_the_plain_call_and_day_length_uses_gradients() {
    let m = |v, u| Measured::new(v, u).unwrap();
    let plain = sun_times(2026, 6, 21, 1.0, 51.5, -0.1).unwrap();
    let t = sun_times_u(2026, 6, 21, 1.0, m(51.5, 0.01), m(-0.1, 0.01)).unwrap();
    let rise = t.sunrise.unwrap().unwrap();
    let set = t.sunset.unwrap().unwrap();
    assert_eq!(rise.value.to_bits(), plain.sunrise.unwrap().to_bits());
    assert_eq!(set.value.to_bits(), plain.sunset.unwrap().to_bits());
    let day = t.day_length.unwrap();
    assert_eq!(day.value.to_bits(), plain.day_length.to_bits());
    // Rise and set depend on the same inputs: the day length is not the root sum of squares.
    let independent = libm::sqrt(rise.std_dev * rise.std_dev + set.std_dev * set.std_dev);
    assert!(day.std_dev > 0.0);
    assert!((day.std_dev - independent).abs() > 1e-9);
    // Exact inputs give zero spread.
    let e = sun_times_u(
        2026,
        6,
        21,
        1.0,
        Measured::exact(51.5),
        Measured::exact(-0.1),
    )
    .unwrap();
    assert_eq!(e.day_length.unwrap().std_dev, 0.0);
    // Polar night.
    let p = sun_times_u(2026, 12, 21, 1.0, m(69.65, 0.01), m(18.96, 0.01)).unwrap();
    assert_eq!(p.kind, DayKind::PolarNight);
    assert_eq!(p.day_length.unwrap().value, 0.0);
    assert!(p.sunrise.is_none());
    // Bad input.
    assert!(sun_times_u(2026, 2, 31, 1.0, m(0.0, 0.0), m(0.0, 0.0)).is_err());
}

const DATA: &str = include_str!("data/whole_task.tsv");

#[test]
fn replay_generated_rows() {
    // Given the rows of the generator (route O), each field agrees within the row tolerance.
    let mut rows = 0;
    for line in DATA.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        let t = sun_times(
            c[2].parse().unwrap(),
            c[3].parse().unwrap(),
            c[4].parse().unwrap(),
            c[5].parse().unwrap(),
            c[6].parse().unwrap(),
            c[7].parse().unwrap(),
        )
        .unwrap();
        let got = match c[1] {
            "sunrise" => t.sunrise,
            "noon" => t.noon,
            "sunset" => t.sunset,
            "civil_dawn" => t.civil_dawn,
            "civil_dusk" => t.civil_dusk,
            "nautical_dawn" => t.nautical_dawn,
            "nautical_dusk" => t.nautical_dusk,
            "astronomical_dawn" => t.astronomical_dawn,
            _ => t.astronomical_dusk,
        };
        near(got, c[8].parse().ok(), c[9].parse().unwrap());
        rows += 1;
    }
    assert_eq!(rows, 45);
}
