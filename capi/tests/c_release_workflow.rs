//! Offline contract checks for the C archive release workflow.

use std::{fs, path::PathBuf};

const RELEASE_IF: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
];

fn read(relative: &str) -> Result<String, std::io::Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    fs::read_to_string(root.join(relative))
}

fn pinned_actions(source: &str) -> bool {
    let mut count = 0;
    for line in source.lines() {
        let line = line.trim().trim_start_matches("- ");
        if let Some(action) = line.strip_prefix("uses:") {
            count += 1;
            let Some((_, revision)) = action.trim().split_once('@') else {
                return false;
            };
            let Some(sha) = revision.split_whitespace().next() else {
                return false;
            };
            if sha.len() != 40 || !sha.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return false;
            }
        }
    }
    count >= 4
}

fn tag_release_only(source: &str) -> bool {
    let Some((build, release)) = source.split_once("\n  release:\n") else {
        return false;
    };
    let condition = release.lines().find(|line| line.starts_with("    if:"));
    condition == Some(RELEASE_IF)
        && release.contains("    needs: build\n")
        && !build.contains("gh release")
        && release.contains("gh release view")
        && release.contains("gh release create")
        && release.contains("gh release upload")
}

#[test]
fn workflow_builds_five_targets_and_releases_only_tag_pushes() -> Result<(), std::io::Error> {
    // Given the workflow, when inspected, then all archive and release contracts hold.
    let source = read(".github/workflows/c-release.yml")?;
    assert!(source.contains("    tags: ['v*', 'c-v*']\n"));
    assert!(source.contains("  workflow_dispatch:\n"));
    assert!(source.contains("permissions:\n  contents: read\n"));
    assert!(source.contains("      contents: write\n"));
    assert!(source.contains("      fail-fast: false\n"));
    assert!(pinned_actions(&source));
    assert!(tag_release_only(&source));
    for target in TARGETS {
        assert!(source.contains(target), "missing target {target}");
    }
    for required in [
        "cargo build --offline --locked --release",
        "-p \"$LIB_CAPI_PACKAGE\"",
        "LIB_CAPI_PACKAGE: ricemath-sky-capi",
        "LIB_CAPI_FILE: ricemath_sky_capi",
        "LIB_HEADER: ricemath_sky.h",
        "capi/include/\"$LIB_HEADER\"",
        "${LIB_CAPI_FILE}.dll.lib",
        "$STATIC",
        "LICENSE-MIT",
        "LICENSE-APACHE",
        "NOTICE",
        "sha256sum -c",
        "SHA256SUMS.txt",
        "--clobber",
        "secrets.GITHUB_TOKEN",
        "GITHUB_REF_NAME#c-",
        "capi/Cargo.toml",
    ] {
        assert!(source.contains(required), "missing contract: {required}");
    }
    Ok(())
}

#[test]
fn workflow_check_rejects_manual_release_and_unpinned_actions() -> Result<(), std::io::Error> {
    // Given unsafe mutations, when checked, then manual releases and missing pins fail.
    let source = read(".github/workflows/c-release.yml")?;
    assert!(tag_release_only(&source));
    for condition in [
        "    if: github.event_name == 'workflow_dispatch'",
        "    if: startsWith(github.ref, 'refs/tags/v')",
        "    if: github.event_name == 'push' || github.event_name == 'workflow_dispatch'",
        "",
    ] {
        assert!(!tag_release_only(&source.replace(RELEASE_IF, condition)));
    }
    assert!(pinned_actions(&source));
    for line in source.lines().filter(|line| line.contains("uses:")) {
        let Some((action, _)) = line.split_once('@') else {
            return Err(std::io::Error::other("action has no revision"));
        };
        assert!(!pinned_actions(
            &source.replace(line, &format!("{action}@v1"))
        ));
        assert!(!pinned_actions(&source.replace(line, action)));
    }
    Ok(())
}

#[test]
fn docs_explain_prebuilt_archives_and_checksum_verification() -> Result<(), std::io::Error> {
    // Given the C guide, when read, then archive names, targets and verification are stated.
    let docs = read("docs/c-api.md")?;
    for required in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-sky/releases",
        "ricemath-sky-capi-<version>-<target>",
        ".tar.gz",
        ".zip",
        "sha256sum -c SHA256SUMS.txt",
    ] {
        assert!(docs.contains(required), "missing documentation: {required}");
    }
    for target in TARGETS {
        assert!(docs.contains(target), "missing documented target {target}");
    }
    Ok(())
}

#[test]
fn nuget_workflow_publishes_only_on_a_version_tag_with_pinned_actions() -> Result<(), std::io::Error>
{
    // Given nuget.yml, when read, then only a v* tag publishes, every action has a full commit id,
    // and no `uses:` line names a workflow of another repository.
    let source = read(".github/workflows/nuget.yml")?;
    assert!(source.contains("    tags: ['v*']\n"));
    assert!(source.contains("  workflow_dispatch:\n"));
    assert!(source.contains("    environment: nuget\n"));
    assert!(source.contains(
        "    if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')\n"
    ));
    assert_eq!(source.matches("dotnet nuget push").count(), 1);
    assert_eq!(source.matches("--skip-duplicate").count(), 1);
    for line in source.lines().filter(|line| {
        line.trim_start()
            .trim_start_matches("- ")
            .starts_with("uses:")
    }) {
        let reference = line.split("uses:").nth(1).unwrap_or("").trim();
        let (name, rest) = reference.split_once('@').unwrap_or((reference, ""));
        let commit: String = rest.chars().take_while(char::is_ascii_hexdigit).collect();
        assert_eq!(commit.len(), 40, "action without a full commit id: {line}");
        assert!(
            !name.contains(".github/workflows/"),
            "reusable workflow: {line}"
        );
        assert!(
            !name.starts_with("ricemath/"),
            "own repository workflow: {line}"
        );
    }
    Ok(())
}
