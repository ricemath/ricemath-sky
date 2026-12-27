//! Given/When/Then checks that every wheel the release workflow builds carries the licence files.
//! The workflow text is read as data; the staging script and the checker are run on temporary folders.
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const STAGE: &str = "tools/python/stage_licences.sh";
const CHECK: &str = "check_wheel_licences.py";

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read_wheels_yml() -> String {
    fs::read_to_string(repo().join(".github/workflows/wheels.yml")).expect("read wheels.yml")
}

/// Splits the text of `jobs:` into (job text) blocks; a job key sits at two spaces of indent.
fn jobs(text: &str) -> Vec<String> {
    let body = &text[text.find("\njobs:").expect("jobs: section") + 1..];
    let mut out: Vec<String> = Vec::new();
    for line in body.lines().skip(1) {
        let is_key =
            line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':');
        if is_key {
            out.push(String::new());
        }
        if let Some(job) = out.last_mut() {
            job.push_str(line);
            job.push('\n');
        }
    }
    out
}

/// Splits a job into steps; a step starts with `      - ` (six spaces, dash).
fn steps(job: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in job.lines() {
        if line.starts_with("      - ") {
            out.push(String::new());
        }
        if let Some(step) = out.last_mut() {
            step.push_str(line);
            step.push('\n');
        }
    }
    out
}

/// Returns each rule the workflow text breaks; an empty list means the text passes.
fn violations(text: &str) -> Vec<String> {
    let mut bad = Vec::new();
    for job in jobs(text) {
        let name = job.lines().next().unwrap_or("").trim().to_string();
        let job_steps = steps(&job);
        if job.contains("build_sdist.sh") && job.contains(STAGE) {
            bad.push(format!(
                "{name}: the source package job must not call {STAGE}"
            ));
        }
        if job.contains("maturin build") {
            for step in job_steps.iter().filter(|s| s.contains("maturin build")) {
                match (step.find(STAGE), step.find("maturin build")) {
                    (Some(s), Some(m)) if s < m => {}
                    _ => bad.push(format!(
                        "{name}: a step runs maturin build without {STAGE} before it"
                    )),
                }
            }
            let upload = job_steps.iter().position(|s| s.contains("upload-artifact"));
            let check = job_steps.iter().position(|s| s.contains(CHECK));
            match (check, upload) {
                (Some(c), Some(u)) if c < u => {}
                _ => bad.push(format!("{name}: no {CHECK} call before the upload")),
            }
        }
    }
    bad
}

#[test]
fn every_maturin_build_step_stages_the_licence_files_and_every_wheel_job_checks_them() {
    // Given the release workflow, when its jobs are read, then each step that runs maturin build
    // calls the staging script first, and each wheel job runs the checker before its upload.
    let found = violations(&read_wheels_yml());
    assert!(
        found.is_empty(),
        "wheels.yml breaks the licence rules: {found:?}"
    );
    assert!(
        read_wheels_yml().matches("maturin build").count() >= 3,
        "expected the three maturin build steps of the wheel jobs"
    );
}

#[test]
fn a_changed_copy_without_the_staging_call_is_refused() {
    // Given a copy of wheels.yml whose staging call is replaced by true,
    // when the rules are checked, then the copy is refused.
    let copy = read_wheels_yml().replace("bash tools/python/stage_licences.sh", "true");
    assert!(
        !violations(&copy).is_empty(),
        "a copy with no staging call must be refused"
    );
}

#[test]
fn a_changed_copy_without_the_wheel_check_is_refused() {
    // Given a copy of wheels.yml with the wheel check removed,
    // when the rules are checked, then the copy is refused.
    let copy = read_wheels_yml().replace(
        "python3 -I tools/python/check_wheel_licences.py wheelhouse",
        "echo skipped",
    );
    assert!(
        !violations(&copy).is_empty(),
        "a copy with no wheel check must be refused"
    );
}

#[test]
fn checker_passes_wheels_with_root_copies_and_refuses_a_missing_or_changed_file() {
    // Given three wheels: one with the root files (CRLF line ends), one missing NOTICE, one with a changed LICENSE-MIT,
    // when the checker runs on the folder of each,
    // then the good wheel passes and the other two are refused.
    let python3 = Command::new("python3").arg("--version").output();
    if !python3.as_ref().is_ok_and(|out| out.status.success()) {
        println!("SKIP: python3 cannot start");
        return;
    }
    let root = repo();
    let dir = std::env::temp_dir().join(format!("wheel-licences-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let script = r#"
import pathlib, sys, zipfile
root, out = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
names = ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]
def make(folder, wheel, skip=None, change=None):
    folder.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(folder / wheel, "w") as z:
        z.writestr("pyrmathsky/__init__.py", "x = 1\n")
        for n in names:
            if n == skip:
                continue
            data = (root / n).read_bytes().replace(b"\n", b"\r\n")
            if n == change:
                data = b"changed\r\n"
            z.writestr("pyrmathsky-0.1.2.dist-info/licenses/" + n, data)
make(out / "good", "pyrmathsky-0.1.2-py3-none-any.whl")
make(out / "missing", "pyrmathsky-0.1.2-py3-none-any.whl", skip="NOTICE")
make(out / "changed", "pyrmathsky-0.1.2-py3-none-any.whl", change="LICENSE-MIT")
"#;
    let made = Command::new("python3")
        .args(["-I", "-c", script])
        .arg(&root)
        .arg(&dir)
        .status()
        .expect("start python3");
    assert!(made.success(), "making the test wheels failed");
    let check = root.join("tools/python").join(CHECK);
    let run = |sub: &str| {
        Command::new("python3")
            .args(["-I"])
            .arg(&check)
            .arg(dir.join(sub))
            .status()
            .expect("start checker")
    };
    let good = run("good");
    let missing = run("missing");
    let changed = run("changed");
    let _ = fs::remove_dir_all(&dir);
    assert!(
        good.success(),
        "the checker must pass a wheel with the root copies"
    );
    assert!(
        !missing.success(),
        "the checker must refuse a wheel with NOTICE missing"
    );
    assert!(
        !changed.success(),
        "the checker must refuse a wheel with a changed LICENSE-MIT"
    );
}

#[test]
fn staging_script_stops_when_a_root_licence_file_is_missing() {
    // Given the staging script with the repository copied to a temporary folder without NOTICE,
    // when it runs, then it exits non-zero and writes no copy into python/.
    if Command::new("bash").arg("--version").output().is_err() {
        println!("SKIP: bash cannot start");
        return;
    }
    let dir = std::env::temp_dir().join(format!("stage-licences-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("tools/python")).expect("create tools/python");
    fs::create_dir_all(dir.join("python")).expect("create python");
    fs::copy(repo().join(STAGE), dir.join(STAGE)).expect("copy script");
    fs::copy(repo().join("LICENSE-MIT"), dir.join("LICENSE-MIT")).expect("copy MIT");
    fs::copy(repo().join("LICENSE-APACHE"), dir.join("LICENSE-APACHE")).expect("copy APACHE");
    let status = Command::new("bash")
        .arg(dir.join(STAGE))
        .status()
        .expect("start staging script");
    let copied = dir.join("python/LICENSE-MIT").exists();
    let _ = fs::remove_dir_all(&dir);
    assert!(
        !status.success(),
        "the script must stop when NOTICE is missing in the root"
    );
    assert!(
        !copied,
        "the script must not copy any file when one is missing"
    );
}
