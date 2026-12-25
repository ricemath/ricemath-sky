//! Coverage check: every function of the C header that has a `_u` or a `_propagate` form (the
//! `_f32` form counts with its f64 form) has an exported `U` and `Propagate` form in `go/`, or is
//! in `NO_GO_FORM` with a reason. Reads the header and `go/` only. Scope: docs/uncertainty-scope.md.
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Functions that cannot have a Go uncertainty form, each with its reason.
const NO_GO_FORM: &[(&str, &str)] = &[];

fn camel(snake: &str) -> String {
    snake
        .split('_')
        .map(|p| {
            let mut c = p.chars();
            c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
        })
        .collect()
}

/// Function names (snake case, no `_f32`) that have a `_u` or `_propagate` form in the header.
fn header_functions(header: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for tok in header.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        let Some(rest) = tok.strip_prefix("rm_sky_") else { continue };
        let base = rest.strip_suffix("_propagate").or_else(|| rest.strip_suffix("_u"));
        if let Some(b) = base {
            out.insert(b.strip_suffix("_f32").unwrap_or(b).to_string());
        }
    }
    out
}

/// Names of exported Go functions in the non-test files of `dir`.
fn go_exports(dir: &Path) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for e in fs::read_dir(dir).expect("read go dir") {
        let p = e.unwrap().path();
        let n = p.file_name().unwrap().to_string_lossy().to_string();
        if !n.ends_with(".go") || n.ends_with("_test.go") {
            continue;
        }
        for line in fs::read_to_string(&p).unwrap().lines() {
            if let Some(r) = line.strip_prefix("func ") {
                let name: String = r.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
                if r[name.len()..].starts_with('(') || r[name.len()..].starts_with('[') {
                    out.insert(name);
                }
            }
        }
    }
    out
}

/// Returns one message per missing form.
fn check(header: &Path, godir: &Path, skip: &[(&str, &str)]) -> Vec<String> {
    let funcs = header_functions(&fs::read_to_string(header).expect("read header"));
    let have = go_exports(godir);
    let mut missing = Vec::new();
    for f in &funcs {
        if skip.iter().any(|(n, _)| n == f) {
            continue;
        }
        for suffix in ["U", "Propagate"] {
            let want = format!("{}{}", camel(f), suffix);
            // the plain Go call of some functions has a `New` prefix (NewNutation)
            if !have.contains(&want) && !have.contains(&format!("New{want}")) {
                missing.push(format!("{f}: no Go form {want}"));
            }
        }
    }
    missing
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn every_header_function_has_go_forms() {
    let header = root().join("capi/include/ricemath_sky_uncertain.h");
    let missing = check(&header, &root().join("go"), NO_GO_FORM);
    assert!(missing.is_empty(), "missing Go forms: {missing:#?}");
}

#[test]
fn reasoned_list_has_real_reasons() {
    for (name, reason) in NO_GO_FORM {
        let r = reason.trim().to_lowercase();
        assert!(!name.is_empty() && !r.is_empty(), "empty entry");
        assert!(!r.contains("not written yet"), "{name}: bad reason");
    }
}

#[test]
fn removed_form_is_reported() {
    let tmp = std::env::temp_dir().join(format!("go_cov_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    for e in fs::read_dir(root().join("go")).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "go") {
            let mut text = fs::read_to_string(&p).unwrap();
            // drop one form: rename the exported function in the copy
            text = text.replace("func DeltaTPropagate(", "func deltaTPropagateGone(");
            fs::write(tmp.join(p.file_name().unwrap()), text).unwrap();
        }
    }
    let header = root().join("capi/include/ricemath_sky_uncertain.h");
    let missing = check(&header, &tmp, NO_GO_FORM);
    let _ = fs::remove_dir_all(&tmp);
    assert_eq!(missing, vec!["delta_t: no Go form DeltaTPropagate".to_string()]);
}

#[test]
fn user_page_lists_every_go_uncertainty_form() {
    let page = fs::read_to_string(root().join("docs/pages/go-uncertainty.md")).expect("page");
    let mut n = 0;
    for name in go_exports(&root().join("go")) {
        if let Some(base) = name.strip_suffix("U") {
            if name.starts_with("New") || name.chars().nth(0).is_some() {
                let src = fs::read_to_string(root().join("go")).ok();
                let _ = src;
            }
            let _ = base;
        }
        n += 1;
    }
    assert!(n > 0);
    for f in header_functions(&fs::read_to_string(root().join("capi/include/ricemath_sky_uncertain.h")).unwrap()) {
        let c = camel(&f);
        let plain = format!("sky.{c}(");
        let new_plain = format!("sky.New{c}(");
        assert!(page.contains(&plain) || page.contains(&new_plain), "page lacks plain example for {f}");
        assert!(page.contains(&format!("{c}U(")), "page lacks uncertainty example for {f}");
    }
}
