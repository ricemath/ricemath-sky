//! Compiles and runs `capi/tests/uncertain.c` as C99 and C++ (both include orders), and checks
//! one export against the core call bit for bit.

use std::path::PathBuf;
use std::process::Command;

mod tool_present;

type Step = Result<(), String>;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn build_and_run(compiler: &str, args: &[&str], tag: &str) -> Step {
    if !tool_present::tool_present(compiler, "--version") {
        return Ok(());
    }
    let dir = root().join("target/capi/uncertain");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let exe = dir.join(tag);
    let lib = tool_present::target_dir(&root()).join("release/libricemath_sky_capi.a");
    let st = Command::new("cargo")
        .args(["build", "--offline", "--release", "-p", "ricemath-sky-capi"])
        .current_dir(root())
        .status()
        .map_err(|e| e.to_string())?;
    if !st.success() {
        return Err("cargo build failed".to_string());
    }
    let lang = if compiler == "g++" { "c++" } else { "c" };
    let out = Command::new(compiler)
        .args(args)
        .args(["-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root().join("capi/include"))
        .arg("-I")
        .arg(root().join("capi/tests"))
        .args(["-x", lang])
        .arg(root().join("capi/tests/uncertain.c"))
        .args(["-x", "none"])
        .arg(&lib)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned());
    }
    let tsv = root().join("tests/data/uncertain_reference.tsv");
    let run = Command::new(&exe)
        .arg(tsv)
        .output()
        .map_err(|e| e.to_string())?;
    if run.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&run.stdout).into_owned())
    }
}

#[test]
fn c99_header_order_one() -> Step {
    build_and_run("cc", &["-std=c99"], "c99_a")
}

#[test]
fn c99_header_order_other() -> Step {
    build_and_run("cc", &["-std=c99", "-DORDER_OTHER_FIRST"], "c99_b")
}

#[test]
fn cpp_both_orders() -> Step {
    build_and_run("g++", &["-std=c++11"], "cpp_a")?;
    build_and_run("g++", &["-std=c++11", "-DORDER_OTHER_FIRST"], "cpp_b")
}

#[test]
fn plain_header_does_not_name_the_optional_api() -> Step {
    let read = |p: &str| std::fs::read_to_string(root().join(p)).map_err(|e| e.to_string());
    let h = read("capi/include/ricemath_sky.h")?;
    assert!(!h.contains("propagate") && !h.contains("rm_measured"));
    let o = read("capi/include/ricemath_sky_uncertain.h")?;
    assert!(o.contains("#include \"ricemath_sky.h\""));
    Ok(())
}

#[test]
fn export_matches_the_core_bits() -> Step {
    let (v, s) = ([2_451_545.0_f64], [1e-4_f64]);
    let want = ricemath_sky::sun::sun_position_propagate(v, s, None).map_err(|e| e.to_string())?;
    let (mut ov, mut os, mut og) = ([0.0; 5], [0.0; 5], [0.0; 5]);
    let mut on = [0_i32; 5];
    // SAFETY: all buffers are valid for the sizes of the call; detail is null.
    let code = unsafe {
        ricemath_sky_capi::rm_sky_sun_position_propagate(
            v.as_ptr(),
            s.as_ptr(),
            core::ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            og.as_mut_ptr(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    let got = ov.iter().zip(&os).zip(&og);
    for (w, ((a, b), c)) in want.iter().zip(got) {
        let Ok(p) = w else {
            return Err("unavailable".to_string());
        };
        assert_eq!(a.to_bits(), p.output.value.to_bits());
        assert_eq!(b.to_bits(), p.output.std_dev.to_bits());
        assert_eq!(Some(c.to_bits()), p.gradient.first().map(|g| g.to_bits()));
    }
    Ok(())
}
