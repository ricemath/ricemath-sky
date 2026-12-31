//! Given/When/Then checks that the release workflows run to their end.
//! The workflow text is read as data at run time. Without the `.github/` folder (unpacked crate
//! file) each test prints a message and passes.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn workflows() -> Option<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if dir.is_dir() {
        Some(dir)
    } else {
        println!("no .github/workflows folder here: skipped");
        None
    }
}

fn read(dir: &Path, name: &str) -> String {
    fs::read_to_string(dir.join(name)).unwrap_or_else(|_| panic!("read {name}"))
}

fn all_files(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .expect("read workflows")
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| {
            Path::new(n)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("yml"))
        })
        .collect();
    names.sort();
    names
}

/// Splits the text after `jobs:` into job blocks (key at two spaces of indent).
fn jobs(text: &str) -> Vec<(String, String)> {
    let Some(at) = text.find("\njobs:") else {
        return Vec::new();
    };
    let mut out: Vec<(String, String)> = Vec::new();
    for line in text[at + 1..].lines().skip(1) {
        if line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':') {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        }
        if let Some((_, body)) = out.last_mut() {
            body.push_str(line);
            body.push('\n');
        }
    }
    out
}

fn lib_names(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while let Some(p) = text[i..].find("LIB_") {
        let start = i + p;
        let mut end = start + 4;
        while end < bytes.len()
            && (bytes[end].is_ascii_uppercase()
                || bytes[end] == b'_'
                || bytes[end].is_ascii_digit())
        {
            end += 1;
        }
        let before_ok =
            start == 0 || !(bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_');
        if before_ok && end > start + 4 {
            out.push(text[start..end].to_string());
        }
        i = end;
    }
    out
}

/// Names used as `LIB_X` but not defined as a `LIB_X:` key or `LIB_X=` assignment.
fn undefined_libs(text: &str) -> Vec<String> {
    let mut bad: Vec<String> = lib_names(text)
        .into_iter()
        .filter(|n| !text.contains(&format!("{n}:")) && !text.contains(&format!("{n}=")))
        .collect();
    bad.sort();
    bad.dedup();
    bad
}

#[test]
fn every_lib_name_is_defined() {
    let Some(dir) = workflows() else { return };
    for name in all_files(&dir) {
        let bad = undefined_libs(&read(&dir, &name));
        assert!(bad.is_empty(), "{name}: undefined {bad:?}");
    }
}

#[test]
fn undefined_lib_name_is_named() {
    let text = "env:\n  LIB_A: x\njobs:\n  a:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    assert_eq!(undefined_libs(text), vec!["LIB_B".to_string()]);
}

#[test]
fn cpanm_and_pytest_are_installed_before_use() {
    let Some(dir) = workflows() else { return };
    for name in all_files(&dir) {
        for (job, body) in jobs(&read(&dir, &name)) {
            if let Some(first) = body.find("cpanm --") {
                let before = &body[..first];
                assert!(
                    before.contains("install -y cpanminus"),
                    "{name}/{job}: cpanm not installed"
                );
                assert!(
                    before.contains("PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\""),
                    "{name}/{job}: no PERL5LIB"
                );
            }
            for (at, _) in body.match_indices("pytest ") {
                let line_start = body[..at].rfind('\n').map_or(0, |n| n + 1);
                let line = &body[line_start..body[at..].find('\n').map_or(body.len(), |n| at + n)];
                if line.contains("pip install") {
                    continue;
                }
                assert!(
                    body[..at].contains("pip install") && body[..at].contains("pytest"),
                    "{name}/{job}: pytest not installed"
                );
            }
        }
    }
}

#[test]
fn java_jobs_have_setup_java() {
    let Some(dir) = workflows() else { return };
    for name in all_files(&dir) {
        for (job, body) in jobs(&read(&dir, &name)) {
            let uses_java = body.lines().any(|l| {
                let t = l.trim();
                t.starts_with("javac ") || t.starts_with("java ") || t.starts_with("mvn ")
            });
            if uses_java {
                let setup = body
                    .find("actions/setup-java@")
                    .unwrap_or_else(|| panic!("{name}/{job}: no setup-java"));
                let first = ["javac ", "java ", "mvn "]
                    .iter()
                    .filter_map(|k| body.find(&format!("          {k}")))
                    .min()
                    .unwrap();
                assert!(setup < first, "{name}/{job}: setup-java after use");
            }
        }
    }
    let maven = read(&dir, "maven.yml");
    assert!(
        !maven.contains("JAVA_HOME_"),
        "named JAVA_HOME with architecture"
    );
}

/// Takes the `run:` text of the step with the given name.
fn step_run(text: &str, step: &str) -> String {
    let at = text.find(&format!("- name: {step}")).expect("step");
    let rest = &text[at..];
    let run = rest.find("run: |\n").expect("run") + 7;
    rest[run..]
        .lines()
        .take_while(|l| l.starts_with("          ") || l.is_empty())
        .map(|l| l.trim_start_matches("          "))
        .collect::<Vec<_>>()
        .join("\n")
}

fn run_verify(script: &str, tag: &str) -> bool {
    let tmp = std::env::temp_dir().join(format!(
        "sky-cpan-{}-{}",
        std::process::id(),
        tag.replace('/', "_")
    ));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(tmp.join("dist")).unwrap();
    fs::write(tmp.join("dist/Math-RiceMath-Sky-v0.2.0.tar.gz"), "").unwrap();
    let ok = Command::new("bash")
        .arg("-c")
        .arg(script)
        .current_dir(&tmp)
        .env("GITHUB_REF_NAME", tag)
        .status()
        .is_ok_and(|s| s.success());
    let _ = fs::remove_dir_all(&tmp);
    ok
}

#[test]
fn cpan_tag_check_compares_both_sides_without_v() {
    let Some(dir) = workflows() else { return };
    if Command::new("bash").arg("-c").arg("true").status().is_err() {
        println!("no bash: skipped");
        return;
    }
    let script = step_run(
        &read(&dir, "cpan.yml"),
        "Verify tag and distribution versions",
    );
    assert!(run_verify(&script, "v0.2.0"));
    assert!(run_verify(&script, "perl-v0.2.0"));
    assert!(!run_verify(&script, "v0.2.1"));
}
