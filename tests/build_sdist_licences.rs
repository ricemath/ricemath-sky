//! Given/When/Then checks for the source package build script (`tools/python/build_sdist.sh`)
//! and for the workflow jobs that build the source package.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const NAMES: [&str; 3] = ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"];

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn maturin_available() -> bool {
    Command::new("maturin").arg("--version").output().is_ok()
}

#[test]
fn script_builds_with_copies_present_and_restores_them() {
    if !maturin_available() || Command::new("tar").arg("--version").output().is_err() {
        println!("SKIP: maturin or tar cannot start");
        return;
    }
    let root = repo();
    let python = root.join("python");
    // Given the three copies are in python/ (as the gate copies them), when the script runs,
    // then it exits 0, the archive has each file once at its root, and the copies are back.
    if NAMES.iter().any(|n| python.join(n).exists()) {
        println!("SKIP: python/ already holds a licence copy; the test does not touch it");
        return;
    }
    let out = std::env::temp_dir().join(format!("sdist-licence-{}", std::process::id()));
    let _ = fs::remove_dir_all(&out);
    for n in NAMES {
        fs::copy(root.join(n), python.join(n)).expect("copy licence file into python/");
    }
    let status = Command::new("bash")
        .arg(root.join("tools/python/build_sdist.sh"))
        .arg(&out)
        .status()
        .expect("start build_sdist.sh");
    let restored: Vec<bool> = NAMES.iter().map(|n| python.join(n).exists()).collect();
    for n in NAMES {
        let _ = fs::remove_file(python.join(n));
    }
    assert!(
        status.success(),
        "build_sdist.sh failed with the copies present"
    );
    assert_eq!(
        restored,
        vec![true, true, true],
        "copies must be back in python/ after the script"
    );

    let archives: Vec<PathBuf> = fs::read_dir(&out)
        .expect("read output folder")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "gz"))
        .collect();
    assert_eq!(archives.len(), 1, "expected one source package in {out:?}");
    let listing = Command::new("tar")
        .arg("-tzf")
        .arg(&archives[0])
        .output()
        .expect("list the archive");
    let names = String::from_utf8_lossy(&listing.stdout);
    let top = names
        .lines()
        .next()
        .unwrap_or("")
        .split('/')
        .next()
        .unwrap_or("")
        .to_string();
    for n in NAMES {
        let entry = format!("{top}/{n}");
        let count = names.lines().filter(|l| *l == entry).count();
        assert_eq!(count, 1, "{entry} must be in the archive exactly once");
    }
    let _ = fs::remove_dir_all(&out);
    script_restores_copies_after_a_failure();
}

// Run from the success test, not as its own test: both write into python/, and tests run in parallel.
fn script_restores_copies_after_a_failure() {
    // Given the copies are in python/ and the build tool fails, when the script runs,
    // then it exits non-zero and the copies are back in python/.
    let root = repo();
    let python = root.join("python");
    assert!(
        !NAMES.iter().any(|n| python.join(n).exists()),
        "python/ must hold no licence copy at start"
    );
    let out = std::env::temp_dir().join(format!("sdist-fail-{}", std::process::id()));
    for n in NAMES {
        fs::copy(root.join(n), python.join(n)).expect("copy licence file into python/");
    }
    let status = Command::new("bash")
        .arg(root.join("tools/python/build_sdist.sh"))
        .arg(&out)
        .env("MATURIN", "false")
        .status()
        .expect("start build_sdist.sh");
    let restored = NAMES.iter().all(|n| python.join(n).exists());
    for n in NAMES {
        let _ = fs::remove_file(python.join(n));
    }
    let _ = fs::remove_dir_all(&out);
    assert!(!status.success(), "a failing build must fail the script");
    assert!(
        restored,
        "copies must be back in python/ after a failed build"
    );
}

#[test]
fn no_workflow_job_runs_maturin_sdist_directly() {
    // Given the workflow files, when they are read, then no job runs `maturin sdist` itself;
    // the source package is built by tools/python/build_sdist.sh.
    let dir = repo().join(".github/workflows");
    if !dir.is_dir() {
        // The unpacked crate package has no .github/ folder; the check runs in the repository.
        println!("SKIP: no .github/workflows in this copy of the crate");
        return;
    }
    let mut checked = 0;
    for entry in fs::read_dir(&dir).expect("read workflows") {
        let path: PathBuf = entry.expect("entry").path();
        if path.extension().is_none_or(|x| x != "yml") {
            continue;
        }
        checked += 1;
        let text = fs::read_to_string(&path).expect("read workflow");
        for (i, line) in text.lines().enumerate() {
            assert!(
                !line.contains("maturin sdist"),
                "{}:{} runs maturin sdist directly; use tools/python/build_sdist.sh",
                display(&path),
                i + 1
            );
        }
    }
    assert!(checked > 0, "no workflow files found");
    let wheels = fs::read_to_string(dir.join("wheels.yml")).expect("read wheels.yml");
    assert!(
        wheels.contains("tools/python/build_sdist.sh"),
        "wheels.yml must call the script"
    );
    assert!(
        !wheels.contains("cp LICENSE-MIT LICENSE-APACHE NOTICE python/"),
        "wheels.yml must not copy licence files into python/ before the script"
    );
}

fn display(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}
