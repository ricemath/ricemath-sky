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
