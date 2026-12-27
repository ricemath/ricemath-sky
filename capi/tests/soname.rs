//! Linux check: the shared library carries the short SONAME, and a program linked with its full path
//! records only the short name, so it finds the library where it is installed.
#![cfg(target_os = "linux")]

use core::error::Error;
use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

type TestResult = Result<(), Box<dyn Error>>;

const LIB_FILE: &str = "libricemath_sky_capi.so";

/// The built shared library sits in the profile folder, an ancestor of the test executable.
fn built_library() -> Result<PathBuf, Box<dyn Error>> {
    let exe = env::current_exe()?;
    exe.ancestors()
        .map(|dir| dir.join(LIB_FILE))
        .find(|candidate| candidate.is_file())
        .ok_or_else(|| format!("no {LIB_FILE} above {}", exe.display()).into())
}

fn readelf_dynamic(path: &Path) -> Result<String, Box<dyn Error>> {
    let out = Command::new("readelf").arg("-d").arg(path).output()?;
    if !out.status.success() {
        return Err(format!("readelf -d failed for {}", path.display()).into());
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn needed_names(dynamic: &str) -> Vec<String> {
    dynamic
        .lines()
        .filter(|l| l.contains("(NEEDED)"))
        .filter_map(|l| {
            let start = l.find('[')? + 1;
            let end = l.rfind(']')?;
            Some(l[start..end].to_string())
        })
        .collect()
}

#[test]
fn shared_library_has_short_soname() -> TestResult {
    let lib = built_library()?;
    let dynamic = readelf_dynamic(&lib)?;
    let soname = dynamic
        .lines()
        .find_map(|l| {
            let start = l.find("Library soname: [")? + "Library soname: [".len();
            let end = l[start..].find(']')? + start;
            Some(l[start..end].to_string())
        })
        .ok_or("the library has no SONAME")?;
    assert_eq!(soname, LIB_FILE);
    Ok(())
}

#[test]
fn program_linked_by_full_path_needs_only_short_name() -> TestResult {
    let lib = built_library()?;
    let out_dir = env::temp_dir().join(format!("capi-soname-{}", std::process::id()));
    std::fs::create_dir_all(&out_dir)?;
    let exe = out_dir.join("smoke-by-full-path");
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let status = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic"])
        .arg("-I")
        .arg(manifest.join("include"))
        .arg(manifest.join("tests").join("smoke.c"))
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&exe)
        .status()?;
    if !status.success() {
        return Err("linking by full path failed".into());
    }

    let needed = needed_names(&readelf_dynamic(&exe)?);
    assert!(
        needed.iter().any(|n| n == LIB_FILE),
        "NEEDED list {needed:?} lacks {LIB_FILE}"
    );
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "NEEDED list {needed:?} holds a path"
    );
    Ok(())
}
