//! Runnable README and guide examples, with coverage of their documented contracts.

/// Given root exports, when the README is read, then every function has an index row.
#[test]
fn readme_covers_root_functions_and_sections() {
    let readme = include_str!("../README.md");
    let mut remaining = readme;
    for heading in [
        "## Install",
        "## Example",
        "## What you can calculate",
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

/// Given guide blocks, when compared with runnable tests, then their bodies match exactly.
#[test]
fn guides_match_runnable_examples() {
    let tests = include_str!("doc_examples.rs");
    for path in documentation_pages() {
        let page = std::fs::read_to_string(&path).unwrap();
        let stem = path.file_stem().unwrap().to_str().unwrap();
        let prefix = if stem == "README" {
            "readme_sunrise".to_owned()
        } else {
            stem.replace('-', "_")
        };
        for (index, example) in page.split("```rust\n").skip(1).enumerate() {
            let name = format!("{prefix}_block_{}", index + 1);
            let (body, _) = example.split_once("```").unwrap();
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
}

fn documentation_pages() -> Vec<std::path::PathBuf> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "md") {
            pages.push(path);
        }
    }
    pages
}

/// Given README task groups, when browsing the index, then every group has a linked page and question map.
#[test]
fn guide_index_covers_readme_task_groups() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md")).unwrap();
    assert!(index.contains("## Which function do I need?"));
    let readme = include_str!("../README.md");
    for link in readme.split("](docs/guide/").skip(1) {
        let target = link.split(')').next().unwrap();
        assert!(root.join("docs/guide").join(target).is_file(), "{target}");
        if target != "index.md" {
            assert!(index.contains(&format!("]({target})")), "{target}");
        }
    }
}

/// Given README and guide links, when resolving relative paths, then every target exists in the repository.
#[test]
fn documentation_links_resolve() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .canonicalize()
        .unwrap();
    for path in documentation_pages() {
        let page = std::fs::read_to_string(&path).unwrap();
        for link in page.split("](").skip(1) {
            let target = link.split(')').next().unwrap();
            let file = target.split('#').next().unwrap();
            let resolved = if file.is_empty() {
                path.clone()
            } else {
                path.parent().unwrap().join(file)
            };
            let resolved = resolved.canonicalize().unwrap_or_else(|error| {
                panic!("{}: {target}: {error}", path.display());
            });
            assert!(resolved.starts_with(&root), "{target}: outside repository");
        }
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
    let q = ecliptic_to_equatorial(0.0, 0.0, mean_obliquity(jd_tt).unwrap()).unwrap();
    let east_longitude = 0.0; // radians, Greenwich
    let lst = greenwich_mean_sidereal_time(jd_ut1).unwrap() + east_longitude;
    let hour_angle = lst - q.right_ascension;
    let latitude = 51.48_f64.to_radians();
    let h = equatorial_to_horizontal(hour_angle, q.declination, latitude).unwrap();
    let (ra, dec) = (q.right_ascension, q.declination);
    assert!(angular_separation(ra, dec, ra, dec).unwrap().abs() <= f64::EPSILON);
    assert!((0.0..core::f64::consts::TAU).contains(&h.azimuth));
    writeln!(std::io::stdout(), "horizontal={h:?} (radians)").unwrap();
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
        equatorial_to_horizontal, geocentric_observer, moon_position, refraction_from_true,
        topocentric_equatorial,
    };
    use std::io::Write;
    let m = moon_position(2_451_545.0).unwrap(); // TT Julian days
    let (latitude, height_m) = (0.0, 0.0); // geodetic radians, ellipsoid metres
    let observer = geocentric_observer(latitude, height_m).unwrap();
    let (ra, dec, km) = (m.right_ascension, m.declination, m.distance);
    let lst = ra; // choose the instant's meridian longitude
    let top = topocentric_equatorial(ra, dec, km, latitude, height_m, lst).unwrap();
    let hour_angle = lst - top.right_ascension;
    let h = equatorial_to_horizontal(hour_angle, top.declination, latitude).unwrap();
    let correction = refraction_from_true(h.altitude, 1_010.0, 10.0).unwrap();
    let apparent = h.altitude + correction;
    assert!(apparent >= h.altitude);
    assert!(refraction_from_true(0.0, 0.0, 10.0).unwrap().abs() <= f64::EPSILON);
    writeln!(
        std::io::stdout(),
        "altitude={apparent} rad; observer={observer:?}"
    )
    .unwrap();
}

/// Given the guide inputs, when its example runs, then valid results and edge cases match the contract.
#[test]
fn sunrise_sunset_twilight_and_moonrise_block_1() {
    use ricemath_sky::{
        BodyState, Twilight, delta_t, julian_day, moon_rise_set, rise_transit_set, sun_rise_set,
        twilight,
    };
    use std::io::Write;
    let start = julian_day(2024, 3, 20.0).unwrap(); // UT1 days, midnight
    let offset_s = delta_t(2024.0).unwrap();
    let latitude = 51.48_f64.to_radians();
    let sun = sun_rise_set(start, offset_s, latitude, 0.0).unwrap();
    let civil = twilight(start, offset_s, latitude, 0.0, Twilight::Civil).unwrap();
    assert!(civil.rise.unwrap() < sun.rise.unwrap());
    assert!(sun.rise.unwrap() < sun.transit.unwrap());
    assert!(sun.transit.unwrap() < sun.set.unwrap());
    assert!(sun.set.unwrap() < civil.set.unwrap());
    let moon = moon_rise_set(start, offset_s, latitude, 0.0).unwrap();
    for time in [moon.rise, moon.transit, moon.set].into_iter().flatten() {
        assert!((start..=start + 1.0).contains(&time));
    }
    let fixed = rise_transit_set(start, offset_s, 0.0, 0.0, |_jd_tt| {
        Ok(BodyState {
            right_ascension: 0.0,
            declination: 0.0,
            standard_altitude: 0.0, // geometric centre at the horizon, radians
        })
    })
    .unwrap();
    assert!(fixed.rise.is_some() && fixed.set.is_some());
    let winter = julian_day(2024, 12, 21.0).unwrap();
    let polar = sun_rise_set(winter, offset_s, 78.2_f64.to_radians(), 0.0).unwrap();
    assert!(polar.rise.is_none() && polar.set.is_none());
    assert!(sun_rise_set(start, offset_s, f64::NAN, 0.0).is_err());
    writeln!(std::io::stdout(), "Sun={sun:?}; Moon={moon:?} (UT1 days)").unwrap();
}

/// Given the guide inputs, when its example runs, then valid results and edge cases match the contract.
#[test]
fn lunar_illumination_and_next_moon_phase_block_1() {
    use ricemath_sky::{
        bright_limb_angle, illuminated_fraction, julian_day, moon_illumination, moon_position,
        next_moon_quarter, sun_position,
    };
    use std::io::Write;
    let jd_tt = julian_day(2024, 3, 20.0).unwrap(); // calendar date already in TT
    let light = moon_illumination(jd_tt).unwrap();
    assert!((0.0..=1.0).contains(&light.illuminated_fraction));
    let sun = sun_position(jd_tt).unwrap();
    let moon = moon_position(jd_tt).unwrap();
    let limb = bright_limb_angle(
        sun.right_ascension,
        sun.declination,
        moon.right_ascension,
        moon.declination,
    )
    .unwrap();
    assert!((0.0..core::f64::consts::TAU).contains(&limb));
    let next = next_moon_quarter(jd_tt).unwrap();
    assert!(next.jd_tt > jd_tt);
    assert!(next_moon_quarter(next.jd_tt + 1.0).unwrap().jd_tt > next.jd_tt);
    assert!(illuminated_fraction(f64::NAN).is_err());
    writeln!(
        std::io::stdout(),
        "light={light:?}; limb={limb} rad; next={next:?}"
    )
    .unwrap();
}
