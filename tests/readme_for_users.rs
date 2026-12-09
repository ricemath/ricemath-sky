//! README.md is the crate page on crates.io: it must speak to users of the crate.

const README: &str = include_str!("../README.md");

/// Given README.md, when read, then it starts with the name, a description and the install steps.
#[test]
fn readme_starts_with_name_description_and_install() {
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-sky"));
    assert_eq!(lines.next(), Some(""));
    assert!(
        lines
            .next()
            .is_some_and(|line| line.starts_with("`ricemath-sky` calculates "))
    );
    let mut remaining = README;
    for text in [
        "\n## Install\n",
        "cargo add ricemath-sky",
        "\n## Example\n",
        "\n## Citations and licence\n",
    ] {
        let found = remaining.split_once(text);
        assert!(found.is_some(), "missing or out of order: {text}");
        remaining = found.map_or("", |parts| parts.1);
    }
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

/// Given README.md, when read, then each language has a header, a status and its document link.
#[test]
fn readme_lists_other_languages_after_the_example() {
    let Some((before, languages)) = README.split_once("\n## Other languages\n") else {
        assert!(!README.contains("## Other languages"));
        return;
    };
    assert!(before.contains("\n## Example\n"));
    let mut remaining = languages.split("\n## ").next().unwrap_or_default();
    for (title, document) in [
        ("Python", "docs/python.md"),
        ("C", "docs/c-api.md"),
        ("WebAssembly and JavaScript", "docs/wasm.md"),
        ("Go", "docs/go.md"),
        ("Perl", "docs/perl.md"),
        ("Excel (Office add-in)", "docs/excel.md"),
        ("Excel (XLL add-in)", "docs/excel-xll.md"),
        ("MATLAB and Octave", "docs/matlab.md"),
    ] {
        let found = remaining.split_once(&format!("\n### {title}\n"));
        assert!(found.is_some(), "missing or out of order: {title}");
        remaining = found.map_or("", |parts| parts.1);
        let section = remaining.split("\n### ").next().unwrap_or_default();
        let released = title == "WebAssembly and JavaScript"
            && section.contains("\nStatus: complete, published on npm.\n");
        assert!(
            released
                || section.contains("\nStatus: complete, not yet published.\n")
                || section.contains("\nStatus: partial.\n"),
            "{title}: status"
        );
        assert!(
            section.contains(&format!("]({document})")),
            "{title}: {document}"
        );
    }
}
