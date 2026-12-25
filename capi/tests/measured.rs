//! Compiles and runs `capi/tests/measured.c` as C99, and checks that each measured declaration
//! has an export and a pair (double and single precision).

#![cfg_attr(
    not(all(unix, not(target_env = "musl"))),
    allow(dead_code, unused_imports)
)]

use std::path::PathBuf;
use std::process::Command;

mod tool_present;

type Step = Result<(), String>;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn c99_measured_program() -> Step {
    if !tool_present::tool_present("cc", "--version") {
        return Ok(());
    }
    let dir = root().join("target/capi/measured");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let exe = dir.join("measured");
    let st = Command::new("cargo")
        .args(["build", "--offline", "--release", "-p", "ricemath-sky-capi"])
        .current_dir(root())
        .status()
        .map_err(|e| e.to_string())?;
    if !st.success() {
        return Err("cargo build failed".to_string());
    }
    let lib = root().join("target/release/libricemath_sky_capi.a");
    let out = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root().join("capi/include"))
        .arg(root().join("capi/tests/measured.c"))
        .arg(&lib)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned());
    }
    let run = Command::new(&exe).output().map_err(|e| e.to_string())?;
    if run.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&run.stdout).into_owned())
    }
}

#[test]
fn every_measured_declaration_has_both_precisions_and_an_export() -> Step {
    let h = std::fs::read_to_string(root().join("capi/include/ricemath_sky_uncertain.h"))
        .map_err(|e| e.to_string())?;
    let src = std::fs::read_to_string(root().join("capi/src/uncertain_u.rs"))
        .map_err(|e| e.to_string())?;
    let mut count = 0;
    for line in h
        .lines()
        .filter(|l| l.starts_with("int32_t rm_sky_") && l.contains("_u("))
    {
        let name = line["int32_t ".len()..].split('(').next().unwrap_or("");
        assert!(src.contains(name), "no export for {name}");
        let base = name.trim_end_matches("_u").trim_end_matches("_f32");
        assert!(
            h.contains(&format!("int32_t {base}_u(")),
            "missing {base}_u"
        );
        assert!(
            h.contains(&format!("int32_t {base}_f32_u(")),
            "missing {base}_f32_u"
        );
        count += 1;
    }
    assert!(count == 72, "only {count} measured declarations");
    Ok(())
}

#[test]
fn plain_header_has_no_measured_names() -> Step {
    let h = std::fs::read_to_string(root().join("capi/include/ricemath_sky.h"))
        .map_err(|e| e.to_string())?;
    assert!(!h.contains("_u(") && !h.contains("rm_measured"));
    Ok(())
}
