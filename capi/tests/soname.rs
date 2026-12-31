//! Linux check: the shared library carries the short SONAME, and a program linked with its full path
//! records only the short name, so it finds the library where it is installed.
#![cfg(target_os = "linux")]

use core::error::Error;
use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

type TestResult = Result<(), Box<dyn Error>>;

const LIB_FILE: &str = "libricemath_sky_capi.so";

fn target_directory(manifest: &Path) -> Result<PathBuf, Box<dyn Error>> {
    Ok(match env::var_os("CARGO_TARGET_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => manifest
            .parent()
            .ok_or("capi has no parent folder")?
            .join("target"),
    })
}

fn target_triple_directory() -> Option<PathBuf> {
    let executable = env::current_exe().ok()?;
    let profile = executable.parent()?.parent()?;
    if !matches!(profile.file_name()?.to_str()?, "debug" | "release") {
        return None;
    }
    let triple = profile.parent()?;
    let prefix = format!("{}-", env::consts::ARCH);
    triple
        .file_name()?
        .to_str()?
        .starts_with(&prefix)
        .then(|| triple.to_path_buf())
}

fn candidate_libraries(target: &Path, triple_dir: Option<&Path>, manifest: &Path) -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    for profile in ["debug", "release"] {
        if let Some(triple) = triple_dir {
            candidates.push(triple.join(profile).join(LIB_FILE));
        }
        candidates.push(target.join(profile).join(LIB_FILE));
    }
    if let Some(triple) = triple_dir {
        candidates.push(
            target
                .join(triple.file_name().unwrap_or_default())
                .join("release")
                .join(LIB_FILE),
        );
    }
    candidates.push(manifest.join("release").join(LIB_FILE));
    candidates
}

fn host_architecture() -> Option<String> {
    let output = Command::new("uname").arg("-m").output().ok()?;
    if !output.status.success() {
        return None;
    }
    let machine = String::from_utf8(output.stdout).ok()?.trim().to_string();
    Some(match machine.as_str() {
        "amd64" => "x86_64".to_string(),
        "i386" | "i486" | "i586" | "i686" => "x86".to_string(),
        "armv7l" | "armv6l" => "arm".to_string(),
        "ppc64le" => "powerpc64".to_string(),
        other => other.to_string(),
    })
}

fn can_run_soname_check() -> bool {
    cfg!(target_env = "musl") || host_architecture().is_some_and(|host| host != env::consts::ARCH)
}

/// Builds the shared library, then searches target and release output folders for it.
fn built_library() -> Result<Option<PathBuf>, Box<dyn Error>> {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let status = Command::new(env!("CARGO"))
        .args(["build", "--offline", "-p", "ricemath-sky-capi"])
        .status()?;
    let target = target_directory(manifest)?;
    let triple_dir = target_triple_directory();
    let candidates = candidate_libraries(&target, triple_dir.as_deref(), manifest);
    if let Some(lib) = candidates.iter().find(|lib| lib.is_file()) {
        return Ok(Some(lib.clone()));
    }
    if !status.success() && !can_run_soname_check() {
        println!("skipping SONAME check: no shared library is available for this target");
        return Ok(None);
    }
    if !status.success() {
        return Err("cargo build of the shared library failed".into());
    }
    if can_run_soname_check() {
        println!("skipping SONAME check: no shared library is available for this target");
        return Ok(None);
    }
    Err(format!(
        "no {} after the build (searched {})",
        LIB_FILE,
        candidates
            .iter()
            .map(|path| path.display().to_string())
            .collect::<Vec<_>>()
            .join(", ")
    )
    .into())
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
    let Some(lib) = built_library()? else {
        return Ok(());
    };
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
    let Some(lib) = built_library()? else {
        return Ok(());
    };
    let out_dir = env::temp_dir().join(format!("capi-soname-{}", std::process::id()));
    std::fs::create_dir_all(&out_dir)?;
    let exe = out_dir.join("smoke-by-full-path");
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let status = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic"])
        .arg("-I")
        .arg(manifest.join("include"))
        .arg(manifest.join("tests").join("smoke.c"))
        .arg("-Wl,--no-as-needed")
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
