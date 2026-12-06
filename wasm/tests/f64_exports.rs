//! Contract and core parity checks for the numeric WebAssembly interface.
use core::ffi::c_char;
use ricemath_sky::{frames, moon, phases, sun, sun_events, time};
use ricemath_sky_capi::RmSkyErrorDetail;
use ricemath_sky_wasm::{FUNCTION_NAMES, call};

fn detail() -> RmSkyErrorDetail {
    RmSkyErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}
fn number(name: &str) -> u32 {
    FUNCTION_NAMES
        .iter()
        .position(|n| n.to_str() == Ok(name))
        .and_then(|n| u32::try_from(n).ok())
        .unwrap_or(u32::MAX)
}

fn text(chars: &[c_char]) -> String {
    chars
        .iter()
        .take_while(|c| **c != 0)
        .map(|c| char::from(c.to_ne_bytes()[0]))
        .collect()
}
fn check(name: &str, args: &[f64], expected: &[f64]) {
    let mut out = vec![123.0];
    let mut d = detail();
    assert_eq!(
        call(number(name), args, &mut out, &mut d),
        0,
        "{name}: {d:?}"
    );
    assert_eq!(
        out.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
        expected.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
        "{name}"
    );
    assert_eq!(d, detail());
}

#[test]
fn all_numeric_functions_have_compatible_rust_exports() {
    // Given the core API, when names are enumerated, then all 49 numeric functions
    // and the existing host callback are present, with no duplicate dispatch names.
    let mut expected = Vec::new();
    for source in [
        include_str!("../../src/time.rs"),
        include_str!("../../src/frames.rs"),
        include_str!("../../src/sun.rs"),
        include_str!("../../src/moon.rs"),
        include_str!("../../src/parallax.rs"),
        include_str!("../../src/refraction.rs"),
        include_str!("../../src/illumination.rs"),
        include_str!("../../src/phases.rs"),
        include_str!("../../src/sun_events.rs"),
        include_str!("../../src/moon_events.rs"),
        include_str!("../../src/riseset.rs"),
    ] {
        expected.extend(source.lines().filter_map(|line| {
            line.strip_prefix("pub fn ")
                .and_then(|s| s.split('(').next())
                .map(|s| s.split('<').next().unwrap())
        }));
    }
    expected.sort_unstable();
    let mut actual: Vec<_> = FUNCTION_NAMES.iter().map(|n| n.to_str().unwrap()).collect();
    actual.sort_unstable();
    assert_eq!(actual, expected);
    assert_eq!(actual.len(), 50);
    for name in actual {
        let mut out = vec![123.0];
        let mut d = detail();
        assert_eq!(call(number(name), &[], &mut out, &mut d), 100);
        assert_eq!(out.len(), 0);
        assert_eq!(text(&d.reason), "wrong argument count");
    }
}

macro_rules! parity {
    ($($test:ident, $name:literal, $args:expr, $expected:expr, $v:ident => $values:expr;)+) => {$(
        #[test]
        fn $test() {
            let $v = $expected.unwrap();
            check($name, &$args, &$values);
        }
    )+};
}
const JD: f64 = 2_451_545.0;
parity! {
    inverse_ecliptic, "equatorial_to_ecliptic", [1.2, -0.3, 0.409], frames::equatorial_to_ecliptic(1.2, -0.3, 0.409), v => [v.longitude, v.latitude];
    inverse_horizontal, "horizontal_to_equatorial", [1.2, -0.3, 0.5], frames::horizontal_to_equatorial(1.2, -0.3, 0.5), v => [v.hour_angle, v.declination];
    parallactic, "parallactic_angle", [1.2, -0.3, 0.5], frames::parallactic_angle(1.2, -0.3, 0.5), v => [v];
    precession, "precess_equatorial", [1.2, -0.3, JD, JD + 1234.5], frames::precess_equatorial(1.2, -0.3, JD, JD + 1234.5), v => [v.right_ascension, v.declination];
    to_galactic, "equatorial_to_galactic", [1.2, -0.3], frames::equatorial_to_galactic(1.2, -0.3), v => [v.longitude, v.latitude];
    from_galactic, "galactic_to_equatorial", [1.2, -0.3], frames::galactic_to_equatorial(1.2, -0.3), v => [v.right_ascension, v.declination];
    weekday, "day_of_week", [JD], time::day_of_week(JD), v => [f64::from(v)];
    ordinal, "day_of_year", [2024.0, 3.0, 1.0], time::day_of_year(2024, 3, 1), v => [f64::from(v)];
    easter, "gregorian_easter", [2024.0], time::gregorian_easter(2024), v => [f64::from(v.0), f64::from(v.1)];
    from_unix, "jd_from_unix", [1_234_567_890.125], time::jd_from_unix(1_234_567_890.125), v => [v];
    to_unix, "unix_from_jd", [JD + 0.125], time::unix_from_jd(JD + 0.125), v => [v];
    equation, "equation_of_time", [JD], sun::equation_of_time(JD), v => [v];
    solar_hour, "sun_hour_angle", [JD, 63.8, 0.7], sun::sun_hour_angle(JD, 63.8, 0.7), v => [v];
    solar_horizontal, "sun_horizontal", [JD, 63.8, -0.4, 0.7], sun::sun_horizontal(JD, 63.8, -0.4, 0.7), v => [v.azimuth, v.altitude];
    lunar_topocentric, "moon_topocentric", [JD, 63.8, -0.4, 0.7, 123.0], moon::moon_topocentric(JD, 63.8, -0.4, 0.7, 123.0), v => [v.right_ascension, v.declination];
    lunar_horizontal, "moon_horizontal", [JD, 63.8, -0.4, 0.7, 123.0], moon::moon_horizontal(JD, 63.8, -0.4, 0.7, 123.0), v => [v.azimuth, v.altitude];
    apsis, "next_moon_apsis", [JD], phases::next_moon_apsis(JD), v => [f64::from(v.perigee), v.jd_tt, v.distance];
    node, "next_moon_node", [JD], phases::next_moon_node(JD), v => [f64::from(v.ascending), v.jd_tt];
    shadow, "lunar_shadow_radii", [JD], phases::lunar_shadow_radii(JD), v => [v.0, v.1];
    solar_longitude, "next_solar_longitude", [JD, 0.7], sun_events::next_solar_longitude(JD, 0.7), v => [v];
    season, "equinox_solstice", [2024.0, 2.0], sun_events::equinox_solstice(2024, 2), v => [v];
    lunar_eclipse, "next_lunar_eclipse", [JD], phases::next_lunar_eclipse(JD), v => [f64::from(match v.kind { phases::LunarEclipseKind::Penumbral => 0, phases::LunarEclipseKind::Partial => 1, phases::LunarEclipseKind::Total => 2 }), v.jd_tt, v.separation, v.umbral_magnitude, v.penumbral_magnitude];
    solar_eclipse, "next_solar_eclipse", [JD], phases::next_solar_eclipse(JD), v => [f64::from(match v.kind { phases::SolarEclipseKind::Partial => 0, phases::SolarEclipseKind::Annular => 1, phases::SolarEclipseKind::Total => 2 }), v.jd_tt, v.axis_distance];
}

#[test]
fn part_one_values_and_errors_match_core() {
    for jd in [JD - 365_250.0, JD, JD + 365_250.0] {
        check(
            "mean_obliquity",
            &[jd],
            &[frames::mean_obliquity(jd).unwrap()],
        );
        let n = frames::nutation(jd).unwrap();
        check("nutation", &[jd], &[n.longitude, n.obliquity]);
    }
    for a in [
        [1.2, -0.3, 0.409],
        [0.0, core::f64::consts::FRAC_PI_2, 0.0],
        [6.2, -1.5, -1.5],
    ] {
        let q = frames::ecliptic_to_equatorial(a[0], a[1], a[2]).unwrap();
        check(
            "ecliptic_to_equatorial",
            &a,
            &[q.right_ascension, q.declination],
        );
        let e = frames::equatorial_to_ecliptic(a[0], a[1], a[2]).unwrap();
        check("equatorial_to_ecliptic", &a, &[e.longitude, e.latitude]);
    }
    for bad in [f64::NAN, f64::INFINITY, JD + 365_251.0] {
        for name in ["mean_obliquity", "nutation"] {
            let error = frames::mean_obliquity(bad).unwrap_err();
            check_error(name, &[bad], &error, &["jd_tt"]);
        }
    }
    for (name, inputs) in [
        (
            "ecliptic_to_equatorial",
            ["longitude", "latitude", "obliquity"],
        ),
        (
            "equatorial_to_ecliptic",
            ["right_ascension", "declination", "obliquity"],
        ),
    ] {
        for a in [
            [f64::NAN, f64::NAN, f64::NAN],
            [0.1, 2.0, f64::NAN],
            [0.1, 0.2, 2.0],
            [f64::INFINITY, 0.0, 0.0],
        ] {
            let error = if name == "ecliptic_to_equatorial" {
                frames::ecliptic_to_equatorial(a[0], a[1], a[2]).unwrap_err()
            } else {
                frames::equatorial_to_ecliptic(a[0], a[1], a[2]).unwrap_err()
            };
            check_error(name, &a, &error, &inputs);
        }
    }
}
fn check_error(name: &str, args: &[f64], error: &ricemath_sky::Error, inputs: &[&str]) {
    let expected = ricemath_sky_capi::fault_of(error, inputs).detail();
    let mut d = detail();
    let mut out = vec![123.0];
    assert_eq!(call(number(name), args, &mut out, &mut d), expected.code);
    assert_eq!(out.len(), 0);
    assert_eq!(d, expected);
}

#[test]
fn existing_exports_keep_their_function_numbers() {
    // Given existing callers, when they use original dispatch numbers, then names stay stable.
    let expected = [
        "calendar_date",
        "delta_t",
        "tt_from_ut1",
        "ut1_from_tt",
        "mean_obliquity",
        "nutation",
        "ecliptic_to_equatorial",
        "equatorial_to_horizontal",
        "greenwich_mean_sidereal_time",
        "greenwich_apparent_sidereal_time",
        "angular_separation",
        "sun_position",
        "moon_position",
        "geocentric_observer",
        "topocentric_equatorial",
        "refraction_from_apparent",
        "refraction_from_true",
        "phase_angle",
        "illuminated_fraction",
        "bright_limb_angle",
        "moon_illumination",
        "next_moon_quarter",
        "sun_rise_set",
        "moon_rise_set",
        "twilight",
        "julian_day",
        "rise_transit_set",
    ];
    for (index, name) in expected.iter().enumerate() {
        assert_eq!(FUNCTION_NAMES[index].to_str(), Ok(*name));
    }
}

#[test]
fn added_integer_arguments_reject_lossy_conversions() {
    for (name, valid, positions) in [
        ("day_of_year", vec![2024.0, 3.0, 1.0], 3),
        ("gregorian_easter", vec![2024.0], 1),
        ("equinox_solstice", vec![2024.0, 2.0], 2),
    ] {
        for i in 0..positions {
            for invalid in [
                1.5,
                f64::NAN,
                f64::INFINITY,
                f64::NEG_INFINITY,
                4_294_967_296.0,
                -2_147_483_649.0,
            ] {
                let mut a = valid.clone();
                a[i] = invalid;
                let mut out = vec![123.0];
                let mut d = detail();
                assert_eq!(
                    call(number(name), &a, &mut out, &mut d),
                    100,
                    "{name}: {a:?}"
                );
                assert_eq!(out.len(), 0);
                assert_eq!(text(&d.reason), "invalid integer argument");
            }
        }
    }
    check_error(
        "day_of_year",
        &[2023.0, 2.0, 29.0],
        &time::day_of_year(2023, 2, 29).unwrap_err(),
        &["year", "month", "day"],
    );
    check_error(
        "gregorian_easter",
        &[1582.0],
        &time::gregorian_easter(1582).unwrap_err(),
        &["year"],
    );
    check_error(
        "equinox_solstice",
        &[2024.0, 4.0],
        &sun_events::equinox_solstice(2024, 4).unwrap_err(),
        &["year", "k"],
    );
}

#[test]
fn inverse_ecliptic_replays_existing_reference_inputs() {
    // Given generated inverse-frame rows, when bound calls run, then values and errors match Rust.
    for line in include_str!("../../tests/data/frame_inverses.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.first() != Some(&"equatorial_to_ecliptic") {
            continue;
        }
        let a: Vec<f64> = fields[1..4].iter().map(|v| v.parse().unwrap()).collect();
        match frames::equatorial_to_ecliptic(a[0], a[1], a[2]) {
            Ok(e) => check("equatorial_to_ecliptic", &a, &[e.longitude, e.latitude]),
            Err(e) => check_error(
                "equatorial_to_ecliptic",
                &a,
                &e,
                &["right_ascension", "declination", "obliquity"],
            ),
        }
    }
}
