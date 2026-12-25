//! Coverage check: every function of the C header that has a `_u` or a `_propagate` form (the
//! `_f32` form counts with its f64 form) has a `Measured` overload of the same name in `ada/src/`,
//! or is in `NO_ADA_FORM` with a reason. Reads the header and `ada/src/*.ads` at run time.
//! Scope: docs/uncertainty-scope.md.
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Functions that cannot have an Ada uncertainty form, each with its reason (none today).
const NO_ADA_FORM: &[(&str, &str)] = &[];

/// Function names (snake case, no `_f32`) that have a `_u` or `_propagate` form in the header.
fn header_functions(header: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for tok in header.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        let Some(rest) = tok.strip_prefix("rm_sky_") else {
            continue;
        };
        let base = rest
            .strip_suffix("_propagate")
            .or_else(|| rest.strip_suffix("_u"));
        if let Some(b) = base {
            out.insert(b.strip_suffix("_f32").unwrap_or(b).to_string());
        }
    }
    out
}

/// Lower-case names of Ada functions (in the `.ads` files of `dir`) that take a `Measured`.
fn ada_measured(dir: &Path) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for e in fs::read_dir(dir).expect("read ada dir") {
        let p = e.unwrap().path();
        if p.extension().is_none_or(|x| x != "ads") {
            continue;
        }
        let text: String = fs::read_to_string(&p)
            .unwrap()
            .lines()
            .map(|l| l.split("--").next().unwrap_or(""))
            .collect::<Vec<_>>()
            .join(" ");
        let lower = text.to_lowercase();
        let mut at = 0;
        while let Some(i) = lower[at..].find("function ") {
            let start = at + i + "function ".len();
            let name: String = lower[start..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            let end = lower[start..]
                .find(" return")
                .map_or(lower.len(), |j| start + j);
            if lower[start..end].contains("measured") {
                out.insert(name);
            }
            at = start;
        }
    }
    out
}

/// Returns one message per missing form.
fn check(header: &Path, adadir: &Path, skip: &[(&str, &str)]) -> Vec<String> {
    let funcs = header_functions(&fs::read_to_string(header).expect("read header"));
    let have = ada_measured(adadir);
    funcs
        .iter()
        .filter(|f| !skip.iter().any(|(n, _)| n == f))
        .filter(|f| !have.contains(*f))
        .map(|f| format!("{f}: no Ada Measured form"))
        .collect()
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn header() -> PathBuf {
    root().join("capi/include/ricemath_sky_uncertain.h")
}

#[test]
fn every_header_function_has_ada_form() {
    let missing = check(&header(), &root().join("ada/src"), NO_ADA_FORM);
    assert!(missing.is_empty(), "missing Ada forms: {missing:#?}");
}

#[test]
fn reasoned_list_has_real_reasons() {
    for (name, reason) in NO_ADA_FORM {
        let r = reason.trim().to_lowercase();
        assert!(!name.is_empty() && !r.is_empty(), "empty entry");
        assert!(!r.contains("not written yet"), "{name}: bad reason");
    }
}

#[test]
fn removed_form_is_reported() {
    let tmp = std::env::temp_dir().join(format!("ada_cov_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    for e in fs::read_dir(root().join("ada/src")).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "ads") {
            // drop one form in the copy: rename Delta_T so no overload keeps its name
            let text = fs::read_to_string(&p)
                .unwrap()
                .replace("function Delta_T", "function Delta_T_Gone");
            fs::write(tmp.join(p.file_name().unwrap()), text).unwrap();
        }
    }
    let missing = check(&header(), &tmp, NO_ADA_FORM);
    let _ = fs::remove_dir_all(&tmp);
    assert_eq!(missing, vec!["delta_t: no Ada Measured form".to_string()]);
}

#[test]
fn user_page_lists_every_ada_uncertainty_form() {
    let page = fs::read_to_string(root().join("docs/pages/ada-uncertainty.md")).expect("page");
    for f in header_functions(&fs::read_to_string(header()).unwrap()) {
        let heading = format!("## {f}\n");
        assert!(page.contains(&heading), "page lacks {f}");
        let sect = page
            .split("## ")
            .find(|s| s.starts_with(&format!("{f}\n")))
            .unwrap();
        assert!(sect.contains("-- plain call"), "{f}: no plain example");
        assert!(
            sect.contains("-- with an uncertainty"),
            "{f}: no uncertainty example"
        );
    }
}
