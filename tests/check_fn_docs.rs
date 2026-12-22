//! Given/When/Then checks of the public-function documentation gate.
use std::{fs, path::PathBuf, process::Command};

fn check(name: &str, source: &str) -> std::process::Output {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let scratch = root
        .join("target/fn-docs-check")
        .join(std::process::id().to_string());
    fs::create_dir_all(&scratch).unwrap();
    let path = scratch.join(format!("{name}.rs"));
    fs::write(&path, source).unwrap();
    let output = Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/lint/check_fn_docs.py"))
        .arg(&path)
        .output()
        .unwrap();
    fs::remove_file(path).unwrap();
    output
}

const DOCS: &str = "/// # Usage\n/// # Examples\n/// # See also\n";

#[test]
fn missing_sections_fail_with_location_and_each_heading_is_checked() {
    if std::process::Command::new("python3")
        .arg("--version")
        .output()
        .is_err()
    {
        println!("SKIP: python3 cannot start");
        return;
    }
    // Given an undocumented public function, when checked, then all missing sections are named.
    let output = check("missing", "pub fn missing() {}\n");
    let error = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(error.contains("missing.rs:1:"), "{error}");
    for section in ["# Usage", "# Examples", "# See also"] {
        assert!(error.contains(section), "{error}");
    }

    // Given one absent heading, when checked, then that heading alone is reported missing.
    for (index, section) in ["# Usage", "# Examples", "# See also"].iter().enumerate() {
        let docs = DOCS.replace(&format!("/// {section}\n"), "");
        let output = check(
            &format!("section_{index}"),
            &format!("{docs}pub fn f() {{}}"),
        );
        let error = String::from_utf8(output.stderr).unwrap();
        assert_eq!(output.status.code(), Some(1));
        assert!(error.contains(&format!("missing {section}")), "{error}");
    }
}

#[test]
fn result_requires_errors_after_multiline_signature() {
    if std::process::Command::new("python3")
        .arg("--version")
        .output()
        .is_err()
    {
        println!("SKIP: python3 cannot start");
        return;
    }
    // Given a Result return, when Errors is absent/present, then the check fails/passes.
    let signature = "#[must_use]\npub fn f<T>(\n x: T,\n)\n -> core::result::Result<T, E>\nwhere T: Copy\n{ loop {} }";
    let output = check("result_missing", &format!("{DOCS}{signature}"));
    let error = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(error.contains("missing # Errors"), "{error}");
    assert!(
        check("result_ok", &format!("{DOCS}/// # Errors\n{signature}"))
            .status
            .success()
    );
}

#[test]
fn functions_without_result_returns_pass_without_errors() {
    if std::process::Command::new("python3")
        .arg("--version")
        .output()
        .is_err()
    {
        println!("SKIP: python3 cannot start");
        return;
    }
    // Given private helpers and complete docs, when checked, then no Errors heading is required.
    let source = format!("fn a() {{}}\npub(crate) fn b() {{}}\n{DOCS}pub fn c() {{}}\n");
    assert!(check("private", &source).status.success());

    // Given a callback returning Result, when the function returns unit, then Errors is optional.
    let source = format!("{DOCS}pub fn f(callback: fn() -> Result<(), E>) {{}}\n");
    assert!(check("callback", &source).status.success());
}

#[test]
fn unrelated_docs_and_example_headings_do_not_count() {
    if std::process::Command::new("python3")
        .arg("--version")
        .output()
        .is_err()
    {
        println!("SKIP: python3 cannot start");
        return;
    }
    // Given unrelated or fenced headings, when checked, then missing real headings still fail.
    for (index, source) in [
        format!("{DOCS}struct Other;\npub fn f() {{}}"),
        "/// ```text\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\npub fn f() {}".into(),
    ]
    .iter()
    .enumerate()
    {
        assert_eq!(
            check(&format!("unrelated_{index}"), source).status.code(),
            Some(1)
        );
    }
}

#[test]
fn crate_documentation_passes() {
    if std::process::Command::new("python3")
        .arg("--version")
        .output()
        .is_err()
    {
        println!("SKIP: python3 cannot start");
        return;
    }
    // Given the crate, when the gate checker scans src recursively, then it succeeds.
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn comments_and_strings_are_not_public_functions() {
    if std::process::Command::new("python3")
        .arg("--version")
        .output()
        .is_err()
    {
        println!("SKIP: python3 cannot start");
        return;
    }
    // Given function-like text in comments and strings, when checked, then it is ignored.
    let source = r##"
/*
pub fn block_comment() {}
*/
const EXAMPLE: &str = r#"
pub fn raw_string() {}
"#;
const OTHER: &str = "
pub fn ordinary_string() {}
";
/// ```ignore
/// pub fn doc_example() {}
/// ```
struct Documented;
"##;
    assert!(check("non_code", source).status.success());
}
