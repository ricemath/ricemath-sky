//! Runnable README examples and coverage of the root function index.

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
        (include_str!("../docs/guide/gregorian-date-julian-day-and-time-scales.md"),
         "gregorian_date_julian_day_and_time_scales_block_1"),
        (include_str!("../docs/guide/celestial-coordinates-and-sidereal-time.md"),
         "celestial_coordinates_and_sidereal_time_block_1"),
        (include_str!("../docs/guide/sun-and-moon-positions.md"),
         "sun_and_moon_positions_block_1"),
        (include_str!("../docs/guide/topocentric-parallax-and-atmospheric-refraction.md"),
         "topocentric_parallax_and_atmospheric_refraction_block_1"),
    ] {
        for heading in ["## Compute", "## Inputs", "## Handle errors", "## Accuracy", "## Pitfalls", "## Related"] {
            assert!(page.contains(heading), "{name}: {heading}");
        }
        assert!(page.lines().count() <= 70, "{name}");
        let body = page.split_once("```rust\n").unwrap().1.split_once("```").unwrap().0;
        assert_eq!(page.matches("```rust").count(), 1);
        let test = tests.split_once(&format!("fn {name}() {{\n")).unwrap().1;
        let test_body = test.split_once("\n}").unwrap().0;
        let unindented = test_body.lines().map(|line| line.strip_prefix("    ").unwrap_or(line))
            .collect::<Vec<_>>().join("\n");
        assert_eq!(body.trim_end(), unindented, "{name}: example drift");
    }
}
