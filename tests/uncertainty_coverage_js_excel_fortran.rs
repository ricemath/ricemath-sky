//! Coverage check: every function of the C header with a `_u` or `_propagate` form (the `_f32`
//! form counts with its f64 form) has a measured form in `wasm/` (JavaScript), in `excel/`
//! (a `_u` custom function) and in `fortran/` (a `sky_<name>_m` subroutine), or is in a skip list
//! with a reason. It reads the header and the three folders only.
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// Functions without a JavaScript measured form, each with its reason.
const NO_JS_FORM: &[(&str, &str)] = &[];
/// Functions without an Excel `_u` function, each with its reason.
const NO_EXCEL_FORM: &[(&str, &str)] = &[];
/// Functions without a Fortran measured form, each with its reason.
const NO_FORTRAN_FORM: &[(&str, &str)] = &[];

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).expect(path)
}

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

/// One message per function that `has` does not accept and that is not in `skip`.
fn missing(
    funcs: &BTreeSet<String>,
    has: impl Fn(&str) -> bool,
    skip: &[(&str, &str)],
    folder: &str,
) -> Vec<String> {
    funcs
        .iter()
        .filter(|f| !skip.iter().any(|(n, _)| n == f) && !has(f))
        .map(|f| format!("{folder} has no measured form of {f}"))
        .collect()
}

fn header() -> BTreeSet<String> {
    let mut all = header_functions(&read("capi/include/ricemath_sky_uncertain.h"));
    all.extend(header_functions(&read("capi/include/ricemath_sky.h")));
    assert!(all.len() >= 40, "the header lists {} functions", all.len());
    all
}

fn js_has(table: &str) -> impl Fn(&str) -> bool + '_ {
    move |f| table.contains(&format!("\n  {f}: {{ pre: "))
}

fn excel_has(text: &str) -> impl Fn(&str) -> bool + '_ {
    move |f| text.contains(&format!("export function {f}_u("))
}

fn fortran_has(text: &str) -> impl Fn(&str) -> bool + '_ {
    move |f| text.contains(&format!("subroutine sky_{f}_m("))
}

#[test]
fn every_header_function_has_a_javascript_form() {
    let table = read("wasm/js/measured-table.js");
    let miss = missing(&header(), js_has(&table), NO_JS_FORM, "wasm/");
    assert!(miss.is_empty(), "{miss:#?}");
}

#[test]
fn every_header_function_has_an_excel_form() {
    let text = read("excel/src/functions_u.ts");
    let miss = missing(&header(), excel_has(&text), NO_EXCEL_FORM, "excel/");
    assert!(miss.is_empty(), "{miss:#?}");
}

#[test]
fn every_header_function_has_a_fortran_form() {
    let text = read("fortran/src/ricemath_sky.f90");
    let miss = missing(&header(), fortran_has(&text), NO_FORTRAN_FORM, "fortran/");
    assert!(miss.is_empty(), "{miss:#?}");
}

#[test]
fn a_folder_without_one_function_fails_and_names_it() {
    let funcs = header();
    let js = read("wasm/js/measured-table.js").replace("\n  next_moon_node: {", "\n  x_node: {");
    let excel = read("excel/src/functions_u.ts").replace("next_lunar_eclipse_u(", "x_eclipse_u(");
    let fortran = read("fortran/src/ricemath_sky.f90").replace("sky_nutation_m(", "sky_x_m(");
    assert_eq!(
        missing(&funcs, js_has(&js), NO_JS_FORM, "wasm/"),
        ["wasm/ has no measured form of next_moon_node"]
    );
    assert_eq!(
        missing(&funcs, excel_has(&excel), NO_EXCEL_FORM, "excel/"),
        ["excel/ has no measured form of next_lunar_eclipse"]
    );
    assert_eq!(
        missing(&funcs, fortran_has(&fortran), NO_FORTRAN_FORM, "fortran/"),
        ["fortran/ has no measured form of nutation"]
    );
}

#[test]
fn every_skip_has_a_reason() {
    for (name, reason) in NO_JS_FORM
        .iter()
        .chain(NO_EXCEL_FORM)
        .chain(NO_FORTRAN_FORM)
    {
        assert!(reason.len() > 20, "{name}: the reason is too short");
    }
}
