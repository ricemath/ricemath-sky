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
    let tests_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut test_files = fs::read_dir(tests_dir)?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension().is_some_and(|extension| extension == "rs")
                && path.file_name().is_some_and(|name| name != "tool_present.rs")
        })
        .filter_map(|path| path.file_name().map(|name| name.to_string_lossy().into_owned()))
        .collect::<Vec<_>>();
    test_files.sort();

    let exception_start = source.find("  c_test_exceptions:\n");
    let exceptions = exception_start.map_or("", |start| {
        let tail = &source[start..];
        tail.lines().take_while(|line| line.starts_with("  ")).collect::<Vec<_>>().join("\n")
    });
    let has_all_tests_command = ["native", "musl", "emulated"].iter().all(|name| {
        job(&source, name).contains("cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"")
            || job(&source, name).contains("cross test --release --locked -p \"$LIB_CAPI_PACKAGE\"")
    });
    assert!(has_all_tests_command, "each platform job must run all C package tests");
    for file in test_files {
        assert!(
            source.contains("cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"")
                || source.contains("cross test --release --locked -p \"$LIB_CAPI_PACKAGE\""),
            "C test file {file} is not covered by the workflow"
        );
        assert!(
            exceptions.is_empty() || exceptions.contains(&file),
            "unexpected partial exception list"
        );
    }
    Ok(())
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
