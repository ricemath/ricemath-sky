//! Checks the release section of version 0.1.2 in CHANGELOG.md.
//!
//! Given CHANGELOG.md, when it is read, then the 0.1.2 section, the dates of the other
//! 0.1.2 packages, the single Unreleased heading and the kept entries are present.

use std::fs;
use std::path::Path;
use std::process::Command;

fn changelog() -> String {
    let out = Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", "CHANGELOG.md"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs");
    assert!(
        out.status.success(),
        "tools/parts.py --show CHANGELOG.md failed"
    );
    String::from_utf8(out.stdout).expect("utf-8")
}

fn section_of<'a>(text: &'a str, heading_prefix: &str) -> &'a str {
    let start = text
        .find(heading_prefix)
        .unwrap_or_else(|| panic!("missing heading {heading_prefix}"));
    let rest = &text[start..];
    let body_start = rest.find('\n').map_or(rest.len(), |i| i + 1);
    let body = &rest[body_start..];
    match body.find("\n## ") {
        Some(end) => &body[..end],
        None => body,
    }
}

const HEADING_0_1_2: &str =
    "## Rust crate `ricemath-sky` 0.1.2 and Python package `pyrmathsky` 0.1.2 (2026-12-14)";

#[test]
fn heading_0_1_2_is_present_with_its_entries() {
    let text = changelog();
    assert!(text.contains(HEADING_0_1_2), "0.1.2 heading missing");
    let body = section_of(&text, HEADING_0_1_2);
    assert!(body.contains("- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example."));
    assert!(body.contains("- No change to the functions or their results."));
}

#[test]
fn heading_0_1_2_sits_between_unreleased_and_0_1_1() {
    let text = changelog();
    let unreleased = text.find("## Unreleased").expect("Unreleased heading");
    let h012 = text.find(HEADING_0_1_2).expect("0.1.2 heading");
    let h011 = text
        .find("## JavaScript and TypeScript package `@ricemath/sky` 0.1.1")
        .expect("0.1.1 heading");
    assert!(unreleased < h012 && h012 < h011, "section order wrong");
}

#[test]
fn other_package_dates_are_in_the_0_1_2_section() {
    let text = changelog();
    let body = section_of(&text, HEADING_0_1_2);
    for line in [
        "- JavaScript and TypeScript (npm) 0.1.2: 2026-12-17",
        "- Go 0.1.2: 2026-12-17",
        "- Perl (CPAN) 0.1.2: 2026-12-17",
        "- C library archives 0.1.2: 2026-12-17",
    ] {
        assert!(body.contains(line), "missing date line: {line}");
    }
}

#[test]
fn there_is_one_unreleased_heading() {
    let text = changelog();
    let count = text
        .lines()
        .filter(|l| l.starts_with("## Unreleased"))
        .count();
    assert_eq!(count, 1, "expected one Unreleased heading");
}

#[test]
fn duplicate_entry_is_gone_from_unreleased_and_kept_in_release() {
    let text = changelog();
    let dup = "Plain-language pages for every function: `docs/pages/functions.md`.";
    assert_eq!(
        text.matches(dup).count(),
        0,
        "duplicate still in Unreleased"
    );
    let body = section_of(&text, HEADING_0_1_2);
    assert!(body.contains("- New pages. Each function has a section in plain words"));
}

#[test]
fn other_unreleased_entries_are_kept() {
    let text = changelog();
    let unreleased_start = text.find("## Unreleased").expect("Unreleased heading");
    let unreleased_end = text.find(HEADING_0_1_2).expect("0.1.2 heading");
    let unreleased = &text[unreleased_start..unreleased_end];
    for marker in [
        "- C#: numbers with an uncertainty",
        "- Rust: numbers with an uncertainty for `sun_position`",
        "- Java: the shared types for numbers with an uncertainty",
        "- C library: a static and a shared library with a header file",
        "- Ada: the gate builds and runs the AUnit tests",
    ] {
        assert!(unreleased.contains(marker), "lost entry: {marker}");
    }
    // Every frame entry and every task's entry must survive the join exactly once.
    // Comparing their text also detects a lost entry replaced by an unrelated one.
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("CHANGELOG.d");
    let frame = fs::read_to_string(folder.join("_frame.md")).expect("changelog frame");
    let mut expected: Vec<String> = section_of(&frame, "## Unreleased")
        .lines()
        .filter(|line| line.starts_with("- "))
        .map(str::to_owned)
        .collect();
    for entry in fs::read_dir(&folder).expect("changelog parts") {
        let path = entry.expect("changelog part").path();
        if path.is_file() && path.file_name().expect("part name") != "_frame.md" {
            let part = fs::read_to_string(&path).expect("changelog part text");
            expected.extend(
                part.lines()
                    .filter(|line| line.starts_with("- "))
                    .map(str::to_owned),
            );
        }
    }
    let mut actual: Vec<&str> = unreleased
        .lines()
        .filter(|line| line.starts_with("- "))
        .collect();
    expected.sort();
    actual.sort_unstable();
    assert_eq!(
        actual, expected,
        "Unreleased entries differ from their sources"
    );
}
