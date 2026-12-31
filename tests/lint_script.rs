#![cfg(unix)]
//! tools/lint.sh: language choice, exit status and missing tools, with a false linter and a temporary git repository.
//! When the folder tools/ is absent (the unpacked crate file) each test prints one line and ends.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The script text, or None when the folder tools/ is not there.
fn script() -> Option<String> {
    let dir = root().join("tools");
    if !dir.is_dir() {
        println!("tools/ is absent: lint script test skipped");
        return None;
    }
    Some(fs::read_to_string(dir.join("lint.sh")).expect("tools/lint.sh is missing"))
}

fn run(dir: &Path, args: &[&str], envs: &[(&str, &str)]) -> Output {
    Command::new("git")
        .args(args)
        .current_dir(dir)
        .envs(envs.iter().copied())
        .output()
        .expect("git runs")
}

struct Fixture {
    dir: PathBuf,
    bin: PathBuf,
}

fn fixture(name: &str, tool_status: i32, with_tool: bool) -> Option<Fixture> {
    let text = script()?;
    let dir = std::env::temp_dir().join(format!("lint_script_{}_{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("tools")).unwrap();
    fs::create_dir_all(dir.join("capi/include")).unwrap();
    fs::create_dir_all(dir.join("fortran/src")).unwrap();
    fs::write(dir.join("tools/lint.sh"), text).unwrap();
    fs::write(dir.join("capi/include/a.h"), "int a(void);\n").unwrap();
    fs::write(dir.join("fortran/src/a.f90"), "module a\nend module a\n").unwrap();
    let bin = dir.join("fakebin");
    fs::create_dir_all(&bin).unwrap();
    // A false linter for every tool that the script calls for capi and fortran.
    if with_tool {
        for tool in ["cc", "c++", "gfortran"] {
            let path = bin.join(tool);
            fs::write(
                &path,
                format!("#!/bin/sh\necho \"{tool} $*\" >> \"$0.log\"\nexit {tool_status}\n"),
            )
            .unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        }
    }
    let envs = [
        ("GIT_AUTHOR_NAME", "t"),
        ("GIT_AUTHOR_EMAIL", "t@t"),
        ("GIT_COMMITTER_NAME", "t"),
        ("GIT_COMMITTER_EMAIL", "t@t"),
    ];
    run(&dir, &["init", "-q"], &envs);
    run(&dir, &["add", "-A"], &envs);
    run(&dir, &["commit", "-q", "-m", "first"], &envs);
    // No shared branch exists in a new repository: make the first commit the shared one.
    run(
        &dir,
        &["update-ref", "refs/remotes/origin/main", "HEAD"],
        &envs,
    );
    Some(Fixture { dir, bin })
}

fn lint(f: &Fixture, args: &[&str]) -> Output {
    let path = format!("{}:/usr/bin:/bin", f.bin.display());
    Command::new("sh")
        .arg(f.dir.join("tools/lint.sh"))
        .args(args)
        .current_dir(&f.dir)
        .env("PATH", path)
        .env("HOME", f.dir.join("home"))
        .output()
        .expect("sh runs")
}

fn text(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

#[test]
fn clean_branch_names_no_language() {
    let Some(f) = fixture("clean", 0, true) else {
        return;
    };
    let o = lint(&f, &[]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(!text(&o).contains("lint:"), "{}", text(&o));
    let _ = fs::remove_dir_all(&f.dir);
}

#[test]
fn new_file_lints_only_its_language() {
    let Some(f) = fixture("newfile", 0, true) else {
        return;
    };
    fs::write(f.dir.join("fortran/src/b.f90"), "module b\nend module b\n").unwrap();
    let o = lint(&f, &[]);
    let t = text(&o);
    assert!(o.status.success(), "{t}");
    assert!(t.contains("lint: fortran is done"), "{t}");
    assert!(!t.contains("capi"), "{t}");
    let _ = fs::remove_dir_all(&f.dir);
}

#[test]
fn finding_exits_1_and_names_the_language() {
    let Some(f) = fixture("finding", 1, true) else {
        return;
    };
    let o = lint(&f, &["capi"]);
    let t = text(&o);
    assert_eq!(o.status.code(), Some(1), "{t}");
    assert!(t.contains("lint: capi has findings"), "{t}");
    let _ = fs::remove_dir_all(&f.dir);
}

#[test]
fn missing_tool_fails() {
    let Some(f) = fixture("missing", 0, false) else {
        return;
    };
    // With no false linter on the PATH and an empty PATH apart from the shell tools, the compiler is not found.
    let only = f.dir.join("only");
    fs::create_dir_all(&only).unwrap();
    for tool in [
        "git", "mktemp", "sort", "cut", "grep", "rm", "dirname", "touch", "cat", "sed",
    ] {
        let _ = std::os::unix::fs::symlink(format!("/usr/bin/{tool}"), only.join(tool));
    }
    let o = Command::new("/bin/sh")
        .arg(f.dir.join("tools/lint.sh"))
        .arg("capi")
        .current_dir(&f.dir)
        .env("PATH", &only)
        .env("HOME", f.dir.join("home"))
        .output()
        .expect("sh runs");
    assert!(!o.status.success(), "{}", text(&o));
    let _ = fs::remove_dir_all(&f.dir);
}
