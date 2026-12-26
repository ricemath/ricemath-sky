//! Given/When/Then checks of the source register (`tools/bibliography.py`).
use std::{path::PathBuf, process::Command};

fn run(args: &[&str]) -> Option<std::process::Output> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    Command::new("python3")
        .arg("-I")
        .args(args.iter().map(|a| root.join(a)))
        .current_dir(&root)
        .output()
        .ok()
}

#[test]
fn each_failure_of_the_check_is_proved_on_a_small_sample() {
    // Given the sample tests of tests/bibliography/, when they run, then each failure is named.
    let Some(out) = run(&["tests/bibliography/test_bibliography.py"]) else {
        println!("SKIP: python3 cannot start");
        return;
    };
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn the_register_of_this_repository_passes_the_check() {
    // Given the register and the written files of this repository, when the check runs, then it passes.
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let Ok(checked) = Command::new("python3")
        .args(["-I", "tools/bibliography.py", "--check"])
        .current_dir(&root)
        .output()
    else {
        println!("SKIP: python3 cannot start");
        return;
    };
    assert!(
        checked.status.success(),
        "{}",
        String::from_utf8_lossy(&checked.stdout)
    );
}
