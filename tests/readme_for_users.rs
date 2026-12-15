//! README.md is the crate page on crates.io: it must speak to users of the crate.

const README: &str = include_str!("../README.md");

/// Given README.md, when its start is read, then the Languages line and the description come before Install.
#[test]
fn readme_starts_with_name_languages_and_description() {
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-sky"));
    assert_eq!(lines.next(), Some(""));
    assert!(
        lines
            .next()
            .is_some_and(|line| line.starts_with("**Languages:** "))
    );
    let install = README.find("\n## Install\n").expect("Install");
    let description = README
        .find("`ricemath-sky` is a library of astronomy math.")
        .expect("description");
    let languages = README.find("**Languages:** ").expect("Languages");
    assert!(languages < description && description < install);
}

/// Given README.md, when the headings are read, then they follow the order of the page plan.
#[test]
fn readme_sections_are_in_order() {
    let mut remaining = README;
    for heading in [
        "\n## Install\n",
        "\n## Quick start\n",
        "\n## Functions\n",
        "\n## Errors\n",
        "\n## Number types\n",
        "\n## Accuracy\n",
        "\n## Sources\n",
        "\n## Release notes\n",
        "\n## Help\n",
    ] {
        let found = remaining.split_once(heading);
        assert!(found.is_some(), "missing or out of order: {heading}");
        remaining = found.map_or("", |parts| parts.1);
    }
    assert!(
        remaining.contains("cargo add ricemath-sky") || README.contains("cargo add ricemath-sky")
    );
    assert!(README.ends_with("<!-- user-page -->\n"));
}

/// Given README.md, when searched, then it has no text about the work on the repository.
#[test]
fn readme_has_no_work_text() {
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "{text}");
    }
}

/// Given README.md, when searched, then it has release notes with dates, the footer and no progress table.
#[test]
fn readme_has_release_notes_footer_and_no_progress_table() {
    let notes = README
        .split_once("\n## Release notes\n")
        .and_then(|parts| parts.1.split("\n## ").next())
        .expect("release notes");
    assert!(notes.contains("0.1.2 (2026-12-14)"));
    assert!(notes.contains("0.1.1 (2026-12-08)"));
    assert!(notes.contains("0.1.0 (2026-12-08)"));
    assert!(
        notes.find("0.1.2").unwrap() < notes.find("0.1.1").unwrap()
            && notes.find("0.1.1").unwrap() < notes.find("0.1.0").unwrap(),
        "newest first"
    );
    for text in [
        "justanyone.com",
        "Copyright (c) 2026 Kevin J. Rice",
        "MIT licence",
        "Apache Licence 2.0",
    ] {
        assert!(README.contains(text), "{text}");
    }
    for text in [
        "## Other languages",
        "not yet published",
        "Status: ",
        "route O",
        "route X",
        "fixture",
    ] {
        assert!(!README.contains(text), "{text}");
    }
}

/// Given README.md, when links are read, then each is absolute or points inside the page.
#[test]
fn readme_links_are_absolute_or_anchors() {
    for link in README.split("](").skip(1) {
        let target = link.split(')').next().unwrap_or_default();
        assert!(
            target.starts_with("https://") || target.starts_with('#'),
            "{target}"
        );
    }
}
