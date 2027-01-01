//! Runnable README and guide examples, with coverage of their documented contracts.

use core::cell::RefCell;

thread_local! {
    /// Text that the README examples print. The test `readme_examples_print_their_shown_result` reads it.
    static SHOWN: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Capture the printed lines of an example, so a test can compare them with the README.
macro_rules! println {
    ($($arg:tt)*) => {
        SHOWN.with(|shown| {
            let mut shown = shown.borrow_mut();
            shown.push_str(&format!($($arg)*));
            shown.push('\n');
        })
    };
}

/// Whether `src/generated/` declares the name: the tool of the number forms writes its documentation.
fn is_generated(name: &str) -> bool {
    let dir = format!("{}/src/generated", env!("CARGO_MANIFEST_DIR"));
    let Ok(entries) = std::fs::read_dir(dir) else {
        return false;
    };
    let needle = format!("pub fn {name}(");
    entries
        .filter_map(Result::ok)
        .filter_map(|entry| std::fs::read_to_string(entry.path()).ok())
        .any(|text| text.contains(&needle))
}

/// Given root exports, when the README is read, then every function has an index row.
#[test]
fn readme_covers_root_functions_and_sections() {
    let readme = include_str!("../README.md");
    let mut remaining = readme;
    for heading in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        remaining = remaining.split_once(heading).unwrap().1;
    }
    let root = include_str!("../src/lib.rs");
    for export in root.split("pub use ").skip(1) {
        let declaration = export.split(';').next().unwrap();
        let names = declaration.split_once("::").unwrap().1;
        for name in names.split(|c: char| !c.is_alphanumeric() && c != '_') {
            if name.chars().next().is_some_and(char::is_lowercase) && !is_generated(name) {
                let row = format!("\n- [`{name}`](#{name}): returns ");
                assert!(readme.contains(&row), "{name}");
            }
        }
    }
}

/// Given Greenwich at the equinox, when events are computed, then sunrise precedes noon and sunset.
#[test]
#[rustfmt::skip] // The body equals the README block, wrapped for a narrow column.
fn readme_sunrise_block_1() {
    use ricemath_sky::{delta_t, julian_day, sun_rise_set};
    let start = julian_day(2024, 3, 20.0).unwrap();
    let latitude = 51.48_f64.to_radians();
    let events = sun_rise_set(
        start,
        delta_t(2024.0).unwrap(),
        latitude,
        0.0,
    )
    .unwrap();
    let sunrise = events.rise.unwrap();
    let noon = events.transit.unwrap();
    let sunset = events.set.unwrap();
    assert!(start <= sunrise && sunrise < noon);
    assert!(noon < sunset && sunset <= start + 1.0);
    // Each event is a UT1 Julian day; an absent event is None.
}

/// Given an invalid month, when the call runs, then the error text shows what to correct.
#[test]
fn readme_sunrise_block_2() {
    use ricemath_sky::julian_day;
    match julian_day(2024, 13, 1.0) {
        Ok(jd) => println!("{jd}"),
        Err(error) => println!("{error}"),
    }
}

/// Given a date, when `julian_day` runs, then it prints the Julian day.
#[test]
fn readme_sunrise_block_3() {
    use ricemath_sky::julian_day;
    println!("{:?}", julian_day(2024, 3, 20.0));
}

/// Given a Julian day, when `calendar_date` runs, then it prints the date.
#[test]
fn readme_sunrise_block_4() {
    use ricemath_sky::calendar_date;
    println!("{:?}", calendar_date(2_460_389.5));
}

/// Given a year, when `delta_t` runs, then it prints delta T in seconds.
#[test]
fn readme_sunrise_block_5() {
    use ricemath_sky::delta_t;
    println!("{:?}", delta_t(2024.2));
}

/// Given a UT1 day, when `tt_from_ut1` runs, then it prints the TT day.
#[test]
fn readme_sunrise_block_6() {
    use ricemath_sky::tt_from_ut1;
    println!("{:?}", tt_from_ut1(2_460_389.5, 69.2));
}

/// Given a TT day, when `ut1_from_tt` runs, then it prints the UT1 day.
#[test]
fn readme_sunrise_block_7() {
    use ricemath_sky::ut1_from_tt;
    println!("{:?}", ut1_from_tt(2_460_389.5, 69.2));
}

/// Given a TT day, when `mean_obliquity` runs, then it prints the tilt in radians.
#[test]
fn readme_sunrise_block_8() {
    use ricemath_sky::mean_obliquity;
    println!("{:?}", mean_obliquity(2_460_389.5));
}

/// Given a TT day, when `nutation` runs, then it prints both corrections.
#[test]
fn readme_sunrise_block_9() {
    use ricemath_sky::nutation;
    println!("{:?}", nutation(2_460_389.5));
}

/// Given an ecliptic point, when `ecliptic_to_equatorial` runs, then it prints RA and declination.
#[test]
fn readme_sunrise_block_10() {
    use ricemath_sky::ecliptic_to_equatorial;
    println!("{:?}", ecliptic_to_equatorial(1.0, 0.1, 0.4091));
}

/// Given a body and a place, when `equatorial_to_horizontal` runs, then it prints azimuth and altitude.
#[test]
fn readme_sunrise_block_11() {
    use ricemath_sky::equatorial_to_horizontal;
    println!("{:?}", equatorial_to_horizontal(0.5, 0.2, 0.9));
}

/// Given a UT1 day, when `greenwich_mean_sidereal_time` runs, then it prints the angle.
#[test]
fn readme_sunrise_block_12() {
    use ricemath_sky::greenwich_mean_sidereal_time;
    println!("{:?}", greenwich_mean_sidereal_time(2_460_389.5));
}

/// Given UT1 and TT days, when `greenwich_apparent_sidereal_time` runs, then it prints the angle.
#[test]
fn readme_sunrise_block_13() {
    use ricemath_sky::greenwich_apparent_sidereal_time;
    println!(
        "{:?}",
        greenwich_apparent_sidereal_time(2_460_389.5, 2_460_389.500_8)
    );
}

/// Given two points, when `angular_separation` runs, then it prints the angle between them.
#[test]
fn readme_sunrise_block_14() {
    use ricemath_sky::angular_separation;
    println!("{:?}", angular_separation(0.0, 0.0, 0.5, 0.5));
}

/// Given a TT day, when `sun_position` runs, then it prints the Sun position.
#[test]
fn readme_sunrise_block_15() {
    use ricemath_sky::sun_position;
    println!("{:?}", sun_position(2_460_389.5));
}

/// Given a TT day, when `moon_position` runs, then it prints the Moon position.
#[test]
fn readme_sunrise_block_16() {
    use ricemath_sky::moon_position;
    println!("{:?}", moon_position(2_460_389.5));
}

/// Given a latitude and a height, when `geocentric_observer` runs, then it prints both components.
#[test]
fn readme_sunrise_block_17() {
    use ricemath_sky::geocentric_observer;
    println!("{:?}", geocentric_observer(0.9, 100.0));
}

/// Given a near body and an observer, when `topocentric_equatorial` runs, then it prints RA and declination.
#[test]
fn readme_sunrise_block_18() {
    use ricemath_sky::topocentric_equatorial;
    println!(
        "{:?}",
        topocentric_equatorial(1.0, 0.1, 384_400.0, 0.9, 100.0, 2.0)
    );
}

/// Given an apparent altitude, when `refraction_from_apparent` runs, then it prints the correction.
#[test]
fn readme_sunrise_block_19() {
    use ricemath_sky::refraction_from_apparent;
    println!("{:?}", refraction_from_apparent(0.1, 1010.0, 10.0));
}

/// Given a true altitude, when `refraction_from_true` runs, then it prints the correction.
#[test]
fn readme_sunrise_block_20() {
    use ricemath_sky::refraction_from_true;
    println!("{:?}", refraction_from_true(0.1, 1010.0, 10.0));
}

/// Given a fixed star, when `rise_transit_set` runs, then it prints the events of the day.
#[test]
fn readme_sunrise_block_21() {
    use ricemath_sky::{BodyState, rise_transit_set};
    let star = |_jd_tt: f64| {
        Ok(BodyState {
            right_ascension: 1.0,
            declination: 0.2,
            standard_altitude: 0.0,
        })
    };
    println!("{:?}", rise_transit_set(2_460_389.5, 69.2, 0.9, 0.0, star));
}

/// Given Greenwich, when `sun_rise_set` runs, then it prints sunrise, noon and sunset.
#[test]
fn readme_sunrise_block_22() {
    use ricemath_sky::sun_rise_set;
    println!("{:?}", sun_rise_set(2_460_389.5, 69.2, 0.9, 0.0));
}

/// Given Greenwich, when `twilight` runs, then it prints dawn, noon and dusk.
#[test]
fn readme_sunrise_block_23() {
    use ricemath_sky::{Twilight, twilight};
    println!(
        "{:?}",
        twilight(2_460_389.5, 69.2, 0.9, 0.0, Twilight::Civil)
    );
}

/// Given Greenwich, when `moon_rise_set` runs, then it prints moonrise, transit and moonset.
#[test]
fn readme_sunrise_block_24() {
    use ricemath_sky::moon_rise_set;
    println!("{:?}", moon_rise_set(2_460_389.5, 69.2, 0.9, 0.0));
}

/// Given an elongation and two distances, when `phase_angle` runs, then it prints the angle.
#[test]
fn readme_sunrise_block_25() {
    use ricemath_sky::phase_angle;
    println!("{:?}", phase_angle(2.0, 149_597_870.7, 384_400.0));
}

/// Given a phase angle, when `illuminated_fraction` runs, then it prints the lit fraction.
#[test]
fn readme_sunrise_block_26() {
    use ricemath_sky::illuminated_fraction;
    println!("{:?}", illuminated_fraction(1.0));
}

/// Given Sun and Moon positions, when `bright_limb_angle` runs, then it prints the angle.
#[test]
fn readme_sunrise_block_27() {
    use ricemath_sky::bright_limb_angle;
    println!("{:?}", bright_limb_angle(1.0, 0.1, 1.5, 0.2));
}

/// Given a TT day, when `moon_illumination` runs, then it prints the three values.
#[test]
fn readme_sunrise_block_28() {
    use ricemath_sky::moon_illumination;
    println!("{:?}", moon_illumination(2_460_389.5));
}

/// Given a TT day, when `next_moon_quarter` runs, then it prints the next quarter.
#[test]
fn readme_sunrise_block_29() {
    use ricemath_sky::next_moon_quarter;
    println!("{:?}", next_moon_quarter(2_460_389.5));
}

/// Given README examples, when each one runs, then its printed text equals the block after it.
#[test]
fn readme_examples_print_their_shown_result() {
    let readme = include_str!("../README.md");
    let runs: [fn(); 29] = [
        readme_sunrise_block_2,
        readme_sunrise_block_3,
        readme_sunrise_block_4,
        readme_sunrise_block_5,
        readme_sunrise_block_6,
        readme_sunrise_block_7,
        readme_sunrise_block_8,
        readme_sunrise_block_9,
        readme_sunrise_block_10,
        readme_sunrise_block_11,
        readme_sunrise_block_12,
        readme_sunrise_block_13,
        readme_sunrise_block_14,
        readme_sunrise_block_15,
        readme_sunrise_block_16,
        readme_sunrise_block_17,
        readme_sunrise_block_18,
        readme_sunrise_block_19,
        readme_sunrise_block_20,
        readme_sunrise_block_21,
        readme_sunrise_block_22,
        readme_sunrise_block_23,
        readme_sunrise_block_24,
        readme_sunrise_block_25,
        readme_sunrise_block_26,
        readme_sunrise_block_27,
        readme_sunrise_block_28,
        readme_sunrise_block_29,
        readme_sunrise_block_30,
    ];
    let mut blocks = example_blocks(readme).into_iter().skip(1);
    let mut report: Vec<String> = Vec::new();
    for (index, run) in runs.iter().enumerate() {
        let after = blocks.next().unwrap().split_once("```\n").unwrap().1;
        let after = after.trim_start().strip_prefix("```text\n").unwrap();
        let shown = dedent(after.split_once("```").unwrap().0);
        let shown = shown.as_str();
        SHOWN.with(|text| text.borrow_mut().clear());
        run();
        let printed = SHOWN.with(|text| text.borrow().clone());
        if printed != shown {
            report.push(format!("block {}:\n{printed}", index + 2));
        }
    }
    assert!(
        report.is_empty(),
        "README output differs from the run:\n{}",
        report.join("\n")
    );
}

/// Given the public functions, when README is read, then each has a section with all its parts.
#[test]
fn readme_has_a_full_section_for_each_function() {
    let readme = include_str!("../README.md");
    let root = include_str!("../src/lib.rs");
    for export in root.split("pub use ").skip(1) {
        let names = export
            .split(';')
            .next()
            .unwrap()
            .split_once("::")
            .unwrap()
            .1;
        for name in names.split(|c: char| !c.is_alphanumeric() && c != '_') {
            if !name.chars().next().is_some_and(char::is_lowercase) || is_generated(name) {
                continue;
            }
            let heading = format!("\n### `{name}`\n");
            let section = readme.split_once(&heading).expect(name).1;
            let section = section.split("\n### ").next().unwrap();
            let section = section.split("\n## ").next().unwrap();
            for part in [
                "- **In plain words:**",
                "- **Call:**",
                "- **Inputs:**",
                "- **Result:**",
                "- **Errors:**",
                "- **Example:**",
                "- **Method:**",
            ] {
                assert!(section.contains(part), "{name}: {part}");
            }
            assert!(
                readme.contains(&format!("](#{name})")),
                "{name}: index link"
            );
        }
    }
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
        for (index, example) in example_blocks(&page).into_iter().enumerate() {
            let name = format!("{prefix}_block_{}", index + 1);
            let body = dedent(example.split_once("```").unwrap().0);
            let body = body.as_str();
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

/// The text after each Rust fence of a page. A block that starts with `pub fn` shows a call form, not an example.
fn example_blocks(page: &str) -> Vec<&str> {
    page.split("```rust\n")
        .skip(1)
        .filter(|block| !block.trim_start().starts_with("pub fn "))
        .collect()
}

/// Remove the two spaces of indent from every line when the first line has them (a block in a list).
fn dedent(block: &str) -> String {
    let nested = block.starts_with("  ");
    block
        .lines()
        .map(|line| {
            if nested {
                line.strip_prefix("  ").unwrap_or(line)
            } else {
                line
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + if block.ends_with('\n') { "\n" } else { "" }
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
            if target.starts_with("https://") {
                continue;
            }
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

/// Given the README section on uncertainty, when run, then it prints the shown lines.
#[test]
fn readme_sunrise_block_30() {
    use ricemath_sky::time::{delta_t, delta_t_u};
    use ricemath_sky::uncertain::Measured;
    let plain = delta_t(2000.0).unwrap();
    let year = Measured::new(2000.0, 0.1).unwrap();
    let measured = delta_t_u(year).unwrap();
    println!("{plain}");
    println!("{} +/- {}", measured.value, measured.std_dev);
}

/// Given the plain example of the uncertainty guide, when run, then it gives the plain result.
#[test]
fn numbers_with_an_uncertainty_block_1() {
    use ricemath_sky::time::delta_t;
    let dt = delta_t(2000.0).unwrap();
    println!("{dt}");
}

/// Given the uncertain example of the uncertainty guide, when run, then the value is the plain result.
#[test]
fn numbers_with_an_uncertainty_block_2() {
    use ricemath_sky::time::delta_t_u;
    use ricemath_sky::uncertain::Measured;
    let year = Measured::new(2000.0, 0.1).unwrap();
    let dt = delta_t_u(year).unwrap();
    println!("{}", dt.value);
    println!("{}", dt.std_dev);
}

/// Given the `_propagate` example of the uncertainty guide, when run, then it gives one slope for each input.
#[test]
fn numbers_with_an_uncertainty_block_3() {
    use ricemath_sky::time::tt_from_ut1_propagate;
    let r = tt_from_ut1_propagate([2_451_545.0, 69.0], [1e-6, 1.0], None).unwrap();
    println!("{}", r.gradient.len());
}
