//! Says if this processor has the level of a C archive.
//! Usage: `cpu <baseline|x86-64-v3|x86-64-v4>`. Exit 0: the level is present. Exit 3: it is not.

use std::process::ExitCode;

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn has_v3() -> bool {
    std::arch::is_x86_feature_detected!("avx")
        && std::arch::is_x86_feature_detected!("avx2")
        && std::arch::is_x86_feature_detected!("bmi1")
        && std::arch::is_x86_feature_detected!("bmi2")
        && std::arch::is_x86_feature_detected!("f16c")
        && std::arch::is_x86_feature_detected!("fma")
        && std::arch::is_x86_feature_detected!("lzcnt")
        && std::arch::is_x86_feature_detected!("movbe")
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn has_v4() -> bool {
    has_v3()
        && std::arch::is_x86_feature_detected!("avx512f")
        && std::arch::is_x86_feature_detected!("avx512bw")
        && std::arch::is_x86_feature_detected!("avx512cd")
        && std::arch::is_x86_feature_detected!("avx512dq")
        && std::arch::is_x86_feature_detected!("avx512vl")
}

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
fn has_v3() -> bool {
    false
}

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
fn has_v4() -> bool {
    false
}

fn main() -> ExitCode {
    let level = std::env::args().nth(1).unwrap_or_default();
    let present = match level.as_str() {
        "baseline" => true,
        "x86-64-v3" => has_v3(),
        "x86-64-v4" => has_v4(),
        _ => {
            eprintln!("unknown level: {level}");
            return ExitCode::from(2);
        }
    };
    if present {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(3)
    }
}
