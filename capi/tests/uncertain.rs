//! Compiles and runs `capi/tests/uncertain.c` as C99 and C++ (both include orders), and checks
#![expect(clippy::unwrap_used, reason = "a test panics on a failed step")]
//! one export against the core call bit for bit.

use std::path::PathBuf;
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn build_and_run(compiler: &str, args: &[&str], tag: &str) {
    let dir = root().join("target/capi/uncertain");
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join(tag);
    let lib = root().join("target/release/libricemath_sky_capi.a");
    let st = Command::new("cargo")
        .args(["build", "--offline", "--release", "-p", "ricemath-sky-capi"])
        .current_dir(root())
        .status()
        .unwrap();
    assert!(st.success());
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
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let run = Command::new(&exe).output().unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stdout)
    );
}

#[test]
fn c99_header_order_one() {
    build_and_run("cc", &["-std=c99"], "c99_a");
}

#[test]
fn c99_header_order_other() {
    build_and_run("cc", &["-std=c99", "-DORDER_OTHER_FIRST"], "c99_b");
}

#[test]
fn cpp_both_orders() {
    build_and_run("g++", &["-std=c++11"], "cpp_a");
    build_and_run("g++", &["-std=c++11", "-DORDER_OTHER_FIRST"], "cpp_b");
}

#[test]
fn plain_header_does_not_name_the_optional_api() {
    let h = std::fs::read_to_string(root().join("capi/include/ricemath_sky.h")).unwrap();
    assert!(!h.contains("propagate") && !h.contains("rm_measured"));
    let o = std::fs::read_to_string(root().join("capi/include/ricemath_sky_uncertain.h")).unwrap();
    assert!(o.contains("#include \"ricemath_sky.h\""));
}

#[test]
fn export_matches_the_core_bits() {
    let (v, s) = ([2_451_545.0_f64], [1e-4_f64]);
    let want = ricemath_sky::sun::sun_position_propagate(v, s, None).unwrap();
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
    for k in 0..5 {
        let p = want[k].as_ref().unwrap();
        assert_eq!(ov[k].to_bits(), p.output.value.to_bits());
        assert_eq!(os[k].to_bits(), p.output.std_dev.to_bits());
        assert_eq!(og[k].to_bits(), p.gradient[0].to_bits());
    }
}
