//! Offline contract checks: release-ci.yml tests the unpacked crate package on every system.

use std::{fs, path::PathBuf};

fn read(relative: &str) -> Result<String, std::io::Error> {
    fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(relative),
    )
}

/// Text of one job: from its `  name:` line to the next job line or the end.
fn job<'a>(source: &'a str, name: &str) -> &'a str {
    let head = format!("\n  {name}:\n");
    let start = source.find(&head).expect("job is in the workflow") + 1;
    let rest = &source[start..];
    let end = rest[head.len() - 1..]
        .find("\n  ")
        .and_then(|_| {
            rest.match_indices("\n\n  ")
                .map(|(at, _)| at)
                .find(|at| *at > 0)
        })
        .unwrap_or(rest.len());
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
            .expect("target table");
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
