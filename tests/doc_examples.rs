//! Runnable README and guide examples, with coverage of their documented contracts.

/// Given root exports, when the README is read, then every function has an index row.
#[test]
fn readme_covers_root_functions_and_sections() {
    let readme = include_str!("../README.md");
    let mut remaining = readme;
    for heading in [
        "## What you can compute",
        "## Install and compute sunrise",
        "## Find a function",
        "## Handle errors and inputs",
        "## Accuracy and validation",
        "## Citations and licence",
    ] {
        remaining = remaining.split_once(heading).unwrap().1;
    }
    let root = include_str!("../src/lib.rs");
    for export in root.split("pub use ").skip(1) {
        let declaration = export.split(';').next().unwrap();
        let names = declaration.split_once("::").unwrap().1;
        for name in names.split(|c: char| !c.is_alphanumeric() && c != '_') {
            if name.chars().next().is_some_and(char::is_lowercase) {
                assert!(readme.contains(&format!("| `{name}` |")), "{name}");
            }
        }
    }
}

/// Given Greenwich at the equinox, when events are computed, then sunrise precedes noon and sunset.
#[test]
fn readme_sunrise_block_1() {
    use ricemath_sky::{delta_t, julian_day, sun_rise_set};
    let start = julian_day(2024, 3, 20.0).unwrap();
    let latitude = 51.48_f64.to_radians();
    let events = sun_rise_set(start, delta_t(2024.0).unwrap(), latitude, 0.0).unwrap();
    let sunrise = events.rise.unwrap();
    let noon = events.transit.unwrap();
    let sunset = events.set.unwrap();
    assert!(start <= sunrise && sunrise < noon);
    assert!(noon < sunset && sunset <= start + 1.0);
    // Each event is a UT1 Julian day; an absent event is None.
}

/// Given the first four guides, when read, then each has the required sections and tested code.
#[test]
fn guides_have_sections_and_matching_examples() {
    let tests = include_str!("doc_examples.rs");
    for (page, name) in [
        (
            include_str!("../docs/guide/gregorian-date-julian-day-and-time-scales.md"),
            "gregorian_date_julian_day_and_time_scales_block_1",
        ),
        (
            include_str!("../docs/guide/celestial-coordinates-and-sidereal-time.md"),
            "celestial_coordinates_and_sidereal_time_block_1",
        ),
        (
            include_str!("../docs/guide/sun-and-moon-positions.md"),
            "sun_and_moon_positions_block_1",
        ),
        (
            include_str!("../docs/guide/topocentric-parallax-and-atmospheric-refraction.md"),
            "topocentric_parallax_and_atmospheric_refraction_block_1",
        ),
    ] {
        for heading in [
            "## Compute",
            "## Inputs",
            "## Handle errors",
            "## Accuracy",
            "## Pitfalls",
            "## Related",
        ] {
            assert!(page.contains(heading), "{name}: {heading}");
        }
        assert!(page.lines().count() <= 70, "{name}");
        let body = page
            .split_once("```rust\n")
            .unwrap()
            .1
            .split_once("```")
            .unwrap()
            .0;
        assert_eq!(page.matches("```rust").count(), 1);
        let test = tests.split_once(&format!("fn {name}() {{\n")).unwrap().1;
        let test_body = test.split_once("\n}").unwrap().0;
        let unindented = test_body
            .lines()
            .map(|line| line.strip_prefix("    ").unwrap_or(line))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(body.trim_end(), unindented, "{name}: example drift");
    }
}

/// Given valid guide inputs, when the example runs, then its results satisfy the assertions.
#[test]
fn celestial_coordinates_and_sidereal_time_block_1() {
    use ricemath_sky::{
        angular_separation, ecliptic_to_equatorial, equatorial_to_horizontal,
        greenwich_mean_sidereal_time, julian_day, mean_obliquity, tt_from_ut1,
    };
    use std::io::Write;
    let jd_ut1 = julian_day(2000, 1, 1.5).unwrap(); // UT1 days
    let jd_tt = tt_from_ut1(jd_ut1, 63.86).unwrap(); // delta T in seconds
    let equatorial = ecliptic_to_equatorial(0.0, 0.0, mean_obliquity(jd_tt).unwrap()).unwrap();
    let local_sidereal = greenwich_mean_sidereal_time(jd_ut1).unwrap() + 0.0; // east longitude, rad
    let horizontal = equatorial_to_horizontal(
        local_sidereal - equatorial.right_ascension,
        equatorial.declination,
        51.48_f64.to_radians(),
    )
    .unwrap();
    let separation = angular_separation(
        equatorial.right_ascension,
        equatorial.declination,
        equatorial.right_ascension,
        equatorial.declination,
    )
    .unwrap();
    assert!(separation.abs() <= f64::EPSILON);
    assert!((0.0..core::f64::consts::TAU).contains(&horizontal.azimuth));
    writeln!(
        std::io::stdout(),
        "azimuth={} rad; altitude={} rad",
        horizontal.azimuth,
        horizontal.altitude
    )
    .unwrap();
}

/// Given valid guide inputs, when the example runs, then its results satisfy the assertions.
#[test]
fn gregorian_date_julian_day_and_time_scales_block_1() {
    use ricemath_sky::{calendar_date, delta_t, julian_day, tt_from_ut1, ut1_from_tt};
    use std::io::Write;
    let jd_ut1 = julian_day(2000, 1, 1.5).unwrap(); // UT1, January 1 at noon
    let offset_s = delta_t(2000.0).unwrap(); // decimal year -> TT - UT1, seconds
    let jd_tt = tt_from_ut1(jd_ut1, offset_s).unwrap();
    let date = calendar_date(ut1_from_tt(jd_tt, offset_s).unwrap()).unwrap();
    assert_eq!((date.year, date.month), (2000, 1));
    assert!((date.day - 1.5).abs() <= f64::EPSILON);
    assert!(jd_tt > jd_ut1);
    assert!(julian_day(1900, 2, 29.0).is_err()); // not a Gregorian leap year
    writeln!(
        std::io::stdout(),
        "UT1={jd_ut1} d; TT={jd_tt} d; date={date:?}"
    )
    .unwrap();
}

/// Given valid guide inputs, when the example runs, then its results satisfy the assertions.
#[test]
fn sun_and_moon_positions_block_1() {
    use ricemath_sky::{julian_day, moon_position, sun_position};
    use std::io::Write;
    let jd_tt = julian_day(2000, 1, 1.5).unwrap(); // calendar date already in TT
    let sun = sun_position(jd_tt).unwrap();
    let moon = moon_position(jd_tt).unwrap();
    assert!((0.983..=1.017).contains(&sun.distance));
    assert!((356_000.0..=407_000.0).contains(&moon.distance));
    assert!(sun_position(f64::NAN).is_err());
    assert!(moon_position(jd_tt + 365_251.0).is_err());
    writeln!(
        std::io::stdout(),
        "Sun: RA={} rad, dec={} rad, distance={} au",
        sun.right_ascension,
        sun.declination,
        sun.distance
    )
    .unwrap();
    writeln!(
        std::io::stdout(),
        "Moon: RA={} rad, dec={} rad, distance={} km",
        moon.right_ascension,
        moon.declination,
        moon.distance
    )
    .unwrap();
}

/// Given valid guide inputs, when the example runs, then its results satisfy the assertions.
#[test]
fn topocentric_parallax_and_atmospheric_refraction_block_1() {
    use ricemath_sky::{
        equatorial_to_horizontal, geocentric_observer, moon_position, refraction_from_apparent,
        refraction_from_true, topocentric_equatorial,
    };
    use std::io::Write;
    let moon = moon_position(2_451_545.0).unwrap(); // TT Julian days
    let (latitude, height_m) = (0.0, 0.0); // geodetic radians, ellipsoid metres
    let observer = geocentric_observer(latitude, height_m).unwrap();
    let local_sidereal = moon.right_ascension; // choose the instant's meridian longitude
    let top = topocentric_equatorial(
        moon.right_ascension,
        moon.declination,
        moon.distance,
        latitude,
        height_m,
        local_sidereal,
    )
    .unwrap();
    let horizontal = equatorial_to_horizontal(
        local_sidereal - top.right_ascension,
        top.declination,
        latitude,
    )
    .unwrap();
    let apparent =
        horizontal.altitude + refraction_from_true(horizontal.altitude, 1_010.0, 10.0).unwrap();
    let recovered = apparent - refraction_from_apparent(apparent, 1_010.0, 10.0).unwrap();
    assert!((recovered - horizontal.altitude).abs() < (0.1_f64 / 60.0).to_radians());
    assert!(refraction_from_true(0.0, 0.0, 10.0).unwrap().abs() <= f64::EPSILON);
    writeln!(
        std::io::stdout(),
        "observer={observer:?}; top={top:?}; apparent altitude={apparent} rad"
    )
    .unwrap();
}
