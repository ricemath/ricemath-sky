//! Each example of docs/c-api.md is compiled and run. Its output must match the block after it.
//!
//! A `c` block that has `int main(` is a whole program. Any other `c` block defines
//! `static void example(void)`: this test adds the header lines and calls it. The block
//! that follows is the output, in a block with the language `text` or `output`.
//! Set `C_PAGE_PRINT=1` to print the real output of each example, to paste it into the page.

#![cfg_attr(
    not(all(unix, not(target_env = "musl"))),
    allow(dead_code, unused_imports)
)]

use std::path::{Path, PathBuf};
use std::process::Command;

mod tool_present;

/// Return the text of the page.
fn page() -> String {
    std::fs::read_to_string(root().join("docs/c-api.md")).unwrap_or_default()
}

/// A pair of blocks from the page: a C source and its expected output.
#[derive(Debug)]
struct Pair {
    source: String,
    expected: String,
}

/// Return the blocks of the page as (language, text), in order.
fn blocks(page: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut current: Option<(String, String)> = None;
    let mut indent = 0;
    for line in page.lines() {
        let text = line.trim_start();
        match current.as_mut() {
            None => {
                if let Some(lang) = text.strip_prefix("```") {
                    indent = line.len() - text.len();
                    current = Some((lang.trim().to_string(), String::new()));
                }
            }
            Some(block) => {
                if text == "```" {
                    out.extend(current.take());
                } else {
                    block.1.push_str(line.get(indent..).unwrap_or(text));
                    block.1.push('\n');
                }
            }
        }
    }
    out
}

/// Return each `c` block that is directly followed by an output block.
fn pairs(page: &str) -> Vec<Pair> {
    let all = blocks(page);
    let mut out = Vec::new();
    for (index, block) in all.iter().enumerate() {
        let next = all.get(index + 1);
        if let (("c", source), Some((lang, expected))) = ((block.0.as_str(), &block.1), next)
            && (lang == "text" || lang == "output")
        {
            out.push(Pair {
                source: source.clone(),
                expected: expected.clone(),
            });
        }
    }
    out
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Return the path of the static library, built if it is missing.
fn static_library() -> Result<PathBuf, String> {
    let path = root().join("target/release/libricemath_sky_capi.a");
    if !path.is_file() {
        let status = Command::new("cargo")
            .args(["build", "--offline", "--release", "-p", "ricemath-sky-capi"])
            .current_dir(root())
            .status()
            .map_err(|e| e.to_string())?;
        if !status.success() {
            return Err("cargo build of the C library failed".to_string());
        }
    }
    Ok(path)
}

/// Compile one C file with the page rules, run it and return what it prints.
#[cfg(all(unix, not(target_env = "musl")))]
fn compile_and_run(dir: &Path, name: &str, source: &str) -> Result<String, String> {
    let c_file = dir.join(format!("{name}.c"));
    let exe = dir.join(name);
    std::fs::write(&c_file, source).map_err(|e| e.to_string())?;
    let library = static_library()?;
    let compiled = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root().join("capi/include"))
        .arg(&c_file)
        .arg(library)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .output()
        .map_err(|e| e.to_string())?;
    if !compiled.status.success() {
        return Err(format!(
            "{name}: compile failed:\n{}",
            String::from_utf8_lossy(&compiled.stderr)
        ));
    }
    let ran = Command::new(&exe).output().map_err(|e| e.to_string())?;
    if !ran.status.success() {
        return Err(format!("{name}: the program failed"));
    }
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// Run every pair and return the first difference as an error.
#[cfg(all(unix, not(target_env = "musl")))]
fn run_all() -> Result<usize, String> {
    let dir = root().join("target/capi/page-examples");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let all = pairs(&page());
    let mut count = 0;
    for (index, pair) in all.iter().enumerate() {
        let source = if pair.source.contains("int main(") {
            pair.source.clone()
        } else {
            format!(
                "#include \"ricemath_sky.h\"\n#include <stdio.h>\n\n{}\nint main(void) {{\n    example();\n    return 0;\n}}\n",
                pair.source
            )
        };
        let actual = compile_and_run(&dir, &format!("example_{index}"), &source)?;
        if actual.trim_end() != pair.expected.trim_end() {
            return Err(format!(
                "example {index} differs.\nPage:\n{}\nActual:\n{actual}\nSource:\n{}",
                pair.expected, pair.source
            ));
        }
        count += 1;
    }
    Ok(count)
}

/// Given docs/c-api.md, when each example is compiled and run, then its output is the block after it.
#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn page_examples_print_the_text_on_the_page() {
    if !tool_present::tool_present("cc", "--version") {
        return;
    }
    let result = run_all();
    assert!(
        result.as_ref().is_ok_and(|count| *count >= 28),
        "{result:?}"
    );
}

/// Given docs/c-api.md, when it is searched, then each of the 27 library functions has a section.
#[test]
fn page_has_a_section_for_each_function() {
    let names = [
        "julian_day",
        "calendar_date",
        "delta_t",
        "tt_from_ut1",
        "ut1_from_tt",
        "mean_obliquity",
        "nutation",
        "ecliptic_to_equatorial",
        "equatorial_to_horizontal",
        "greenwich_mean_sidereal_time",
        "greenwich_apparent_sidereal_time",
        "angular_separation",
        "sun_position",
        "moon_position",
        "geocentric_observer",
        "topocentric_equatorial",
        "refraction_from_apparent",
        "refraction_from_true",
        "rise_transit_set",
        "sun_rise_set",
        "twilight",
        "moon_rise_set",
        "phase_angle",
        "illuminated_fraction",
        "bright_limb_angle",
        "moon_illumination",
        "next_moon_quarter",
    ];
    let page = page();
    for name in names {
        let start = page.find(&format!("\n### `{name}`\n"));
        assert!(start.is_some(), "{name}: no section");
        let section = start.and_then(|s| page.get(s + 1..)).unwrap_or_default();
        let section = section.split("\n### ").next().unwrap_or_default();
        let section = section.split("\n## ").next().unwrap_or_default();
        for part in [
            "- **In plain words:**",
            "- **Call:**",
            "- **Inputs:**",
            "- **Result:**",
            "- **Errors:**",
            "- **Example:**",
            "- **Method:**",
        ] {
            assert!(section.contains(part), "{name}: missing {part}");
        }
        assert!(
            section.contains(&format!("rm_sky_{name}(")),
            "{name}: call does not use the C name"
        );
    }
}
