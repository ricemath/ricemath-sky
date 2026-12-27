//! Offline contract checks: release-ci.yml tests the unpacked crate package on every system.

use std::{fs, path::PathBuf};

fn read(relative: &str) -> Result<String, std::io::Error> {
    fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(relative),
    )
}

/// Text of one job: from its `  name:` line to the next blank line before a job. Empty when missing.
fn job<'a>(source: &'a str, name: &str) -> &'a str {
    let head = format!("\n  {name}:\n");
    let Some(start) = source.find(&head) else {
        return "";
    };
    let rest = &source[start + 1..];
    let end = rest.find("\n\n  ").unwrap_or(rest.len());
    &rest[..end]
}

#[test]
fn each_job_tests_the_unpacked_package() -> Result<(), std::io::Error> {
    // Given the workflow, when each job is read, then it packages, unpacks and tests the crate.
    let source = read(".github/workflows/release-ci.yml")?;
    for name in ["native", "musl", "emulated"] {
        let text = job(&source, name);
        assert!(
            text.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}"
        );
        assert!(text.contains("tar -xzf"), "{name}");
        assert!(
            text.contains("package-test") || name == "emulated",
            "{name}"
        );
        assert!(
            text.contains("$LIB_CRATE") || text.contains("${LIB_CRATE}"),
            "{name}"
        );
    }
    assert!(job(&source, "emulated").contains("cross test --release --target"));
    assert!(job(&source, "emulated").contains("CROSS_CONFIG"));
    Ok(())
}

#[test]
fn every_c_package_test_is_run_or_named_as_an_exception() -> Result<(), std::io::Error> {
    // Given C integration test files, when the release workflow is read, then each is covered or excepted.
    let source = read(".github/workflows/release-ci.yml")?;
    let test_files = test_files_from("tests")?;

    let exceptions = exception_names(&source);
    for name in ["native", "musl", "emulated"] {
        let text = job(&source, name);
        let covered = if name == "emulated" {
            text.contains("cross test --release --locked -p \"$LIB_CAPI_PACKAGE\"")
                && text.contains("cross build --release --locked -p \"$LIB_CAPI_PACKAGE\"")
        } else {
            text.contains("cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"")
                && text.contains("cargo build --release --locked -p \"$LIB_CAPI_PACKAGE\"")
        };
        assert!(covered, "{name} does not run the C package test suite");
    }
    let native = job(&source, "native");
    assert!(native.contains("target_dir=\"${CARGO_TARGET_DIR:-target}\""));
    assert!(native.contains("$target_dir/release/lib${LIB_CAPI_FILE}.a"));
    assert!(native.contains("$env:CARGO_TARGET_DIR"));
    assert!(native.contains("Join-Path $targetDir \"release\\$($env:LIB_CAPI_FILE).lib\""));
    assert!(
        exceptions
            .iter()
            .all(|(name, reason)| { test_files.contains(name) && !reason.trim().is_empty() }),
        "exception entries must name an existing Rust test file and give a reason"
    );
    let old_workflow = source
        .replace(
            "cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"",
            "cargo build --release --locked -p \"$LIB_CAPI_PACKAGE\"",
        )
        .replace(
            "cross test --release --locked -p \"$LIB_CAPI_PACKAGE\"",
            "cargo build --release --locked -p \"$LIB_CAPI_PACKAGE\"",
        );
    assert!(!c_test_files_are_covered(&old_workflow, &test_files));
    Ok(())
}

fn exception_names(source: &str) -> Vec<(String, String)> {
    let Some(start) = source.find("c_test_exceptions:\n") else {
        return Vec::new();
    };
    source[start..]
        .lines()
        .skip(1)
        .take_while(|line| line.starts_with("    - "))
        .filter_map(|line| {
            let entry = line.trim().strip_prefix("- ")?;
            let (name, reason) = entry.split_once(": ")?;
            Some((name.to_owned(), reason.to_owned()))
        })
        .collect()
}

fn test_files_from(directory: &str) -> Result<Vec<String>, std::io::Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut files = fs::read_dir(root.join(directory))?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "rs"))
        .filter_map(|path| {
            path.file_name()
                .map(|name| name.to_string_lossy().into_owned())
        })
        .collect::<Vec<_>>();
    files.sort();
    Ok(files)
}

fn c_test_files_are_covered(source: &str, files: &[String]) -> bool {
    let covered = ["native", "musl", "emulated"].iter().all(|name| {
        let text = job(source, name);
        if *name == "emulated" {
            text.contains("cross test --release --locked -p \"$LIB_CAPI_PACKAGE\"")
                && text.contains("cross build --release --locked -p \"$LIB_CAPI_PACKAGE\"")
        } else {
            text.contains("cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"")
                && text.contains("cargo build --release --locked -p \"$LIB_CAPI_PACKAGE\"")
        }
    });
    let exceptions = exception_names(source);
    files.iter().all(|file| {
        covered
            || exceptions
                .iter()
                .any(|(name, reason)| name == file && !reason.trim().is_empty())
    })
}

#[test]
fn native_and_alpine_check_one_crate_file_and_windows_uses_cygpath() -> Result<(), std::io::Error> {
    // Given the workflow, when the native and Alpine jobs are read, then each checks for one .crate file.
    let source = read(".github/workflows/release-ci.yml")?;
    for name in ["native", "musl"] {
        assert!(
            job(&source, name).contains("expected exactly one .crate file"),
            "{name}"
        );
    }
    let native = job(&source, "native");
    assert!(native.contains("RUNNER_OS\" = Windows"));
    assert!(native.contains("cygpath -u"));
    Ok(())
}

#[test]
fn cross_configuration_has_the_native_runner_for_two_targets() -> Result<(), std::io::Error> {
    // Given .github/cross.toml, when read, then the two QEMU targets use the native runner.
    let text = read(".github/cross.toml")?;
    for target in ["s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu"] {
        let at = text
            .find(&format!("[target.{target}]"))
            .unwrap_or(text.len());
        assert!(
            text[at..]
                .lines()
                .nth(1)
                .is_some_and(|l| l == "runner = \"native\""),
            "{target}"
        );
    }
    Ok(())
}
