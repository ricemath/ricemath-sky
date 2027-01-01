//! Public API names are covered by contract tests and validation data or written omission reasons.
//! A name that is not there needs a line `// not here: NAME: REASON` in the test, or a row in `docs/validation-gaps.tsv`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// The start of each function name of the C header.
const PREFIX: &str = "rm_sky_";
/// Endings of a second form of a function. The plain function has the test.
const FORMS: [&str; 8] = [
    "_f32_u",
    "_u",
    "_propagate",
    "_f32",
    "_batch",
    "_exact",
    "_ratio",
    "_i64",
];

fn read(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    fs::read_to_string(path).unwrap_or_default()
}

/// The text of each file in a folder.
fn read_folder(name: &str) -> String {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(|file| fs::read_to_string(file.ok()?.path()).ok())
        .collect()
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric() && c != '_')
}

/// The plain functions of the C header and of the register of the sources; empty in the crate package.
fn plain_functions() -> BTreeSet<String> {
    let header = read_folder("capi/include");
    let register =
        read("docs/bibliography/functions.toml") + &read_folder("docs/bibliography/functions.d");
    let exports = header
        .split(PREFIX)
        .skip(1)
        .filter_map(|rest| rest.split_once('(').map(|(name, _)| name));
    let entries = register
        .lines()
        .filter_map(|line| line.strip_prefix("[\"")?.strip_suffix("\"]"));
    let all: BTreeSet<&str> = exports
        .chain(entries)
        .map(|name| name.rsplit("::").next().unwrap_or(name))
        .filter(|name| words(name).count() == 1)
        .collect();
    let second = |name: &str| {
        FORMS.iter().any(|form| {
            name.strip_suffix(form)
                .is_some_and(|base| all.contains(base))
        })
    };
    all.iter()
        .filter(|name| !second(name))
        .map(ToString::to_string)
        .collect()
}

fn missing(text: &str) -> Vec<String> {
    let there: BTreeSet<&str> = words(text).collect();
    plain_functions()
        .into_iter()
        .filter(|name| !there.contains(name.as_str()))
        .collect()
}

#[test]
fn each_function_has_a_pin_an_edge_test_and_a_place_in_the_report() {
    let report = read("docs/validation-report.json") + &read("docs/validation-gaps.tsv");
    let pins = read("tests/plain_api_unchanged.rs") + &read("tests/data/plain_api.txt");
    for (what, text) in [
        ("tests/plain_api_unchanged.rs", pins),
        ("tests/edge_inputs.rs", read("tests/edge_inputs.rs")),
        ("the validation report", report),
    ] {
        let lost = missing(&text);
        assert!(lost.is_empty(), "{what} lacks {lost:?}");
    }
}

#[test]
fn a_function_that_is_absent_is_named() {
    let all = plain_functions();
    let Some(first) = all.first() else {
        return;
    };
    let rest: Vec<String> = all.iter().skip(1).cloned().collect();
    assert_eq!(missing(&rest.join(" ")), core::slice::from_ref(first));
}

/// Public functions defined in public Rust modules, including uncertainty forms and constructors.
fn rust_functions() -> BTreeSet<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let lib = fs::read_to_string(root.join("src/lib.rs")).unwrap();
    let mut functions = BTreeSet::new();
    for module in lib
        .lines()
        .filter_map(|line| line.strip_prefix("pub mod ")?.strip_suffix(';'))
    {
        let source = fs::read_to_string(root.join(format!("src/{module}.rs"))).unwrap();
        for line in source.lines() {
            let declaration = line.trim_start();
            let name = declaration
                .strip_prefix("pub fn ")
                .or_else(|| declaration.strip_prefix("pub const fn "));
            if let Some(name) = name.filter(|name| !name.starts_with('$')) {
                let name = name.split(['(', '<']).next().unwrap();
                assert!(
                    functions.insert(name.to_owned()),
                    "duplicate function: {name}"
                );
            }
        }
        // These macros declare the two public names in their third and fourth arguments.
        for template in ["pair1!(", "pair2!(", "events_pair!("] {
            for call in source.split(template).skip(1) {
                for name in call.split(',').skip(2).take(2).map(str::trim) {
                    assert!(
                        functions.insert(name.to_owned()),
                        "duplicate function: {name}"
                    );
                }
            }
        }
    }
    assert!(
        !functions.is_empty(),
        "public Rust function inventory is empty"
    );
    functions
}

/// Parse the actual report keys, rather than names mentioned elsewhere in its text.
fn report_names(report: &str) -> BTreeSet<String> {
    report
        .split("\"name\":\"")
        .skip(1)
        .map(|entry| entry.split('"').next().unwrap().to_owned())
        .collect()
}

/// Every gap row has one function name and a written, nonempty reason.
fn gap_reasons(text: &str) -> BTreeMap<String, String> {
    let mut gaps = BTreeMap::new();
    for line in text
        .lines()
        .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
    {
        let (name, reason) = line.split_once('\t').unwrap();
        assert!(!name.trim().is_empty(), "gap name is empty");
        assert!(!reason.trim().is_empty(), "{name}: gap reason is empty");
        assert!(
            gaps.insert(name.to_owned(), reason.to_owned()).is_none(),
            "duplicate gap: {name}"
        );
    }
    gaps
}

/// Given every public Rust function, when the report is checked, then each has data or a reason.
#[test]
fn validation_report_covers_public_rust_functions_or_explains_omissions() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        eprintln!("SKIP: validation-report coverage requires the repository tools folder");
        return;
    }
    let report = fs::read_to_string(root.join("docs/validation-report.json")).unwrap();
    let gaps = fs::read_to_string(root.join("docs/validation-gaps.tsv")).unwrap();
    let reported = report_names(&report);
    assert!(
        !reported.is_empty(),
        "validation report has no function entries"
    );
    let reasons = gap_reasons(&gaps);
    let functions = rust_functions();
    let missing: Vec<_> = functions
        .iter()
        .filter(|name| !reported.contains(*name) && !reasons.contains_key(*name))
        .collect();
    assert!(
        missing.is_empty(),
        "absent from validation report without a written reason: {missing:?}"
    );
    for name in functions {
        assert!(
            !(reported.contains(&name) && reasons.contains_key(&name)),
            "{name}: reported function has a stale omission reason"
        );
    }
}

/// Given a name in explanatory prose, when report keys are read, then it does not count as data.
#[test]
fn report_coverage_uses_function_keys() {
    let names = report_names(r#"[{"name":"delta_t","note":"julian_day"}]"#);
    assert!(names.contains("delta_t"));
    assert!(!names.contains("julian_day"));
}

/// Given a gap without a reason, when parsed, then the coverage check rejects it.
#[test]
#[should_panic(expected = "gap reason is empty")]
fn report_gap_requires_a_reason() {
    gap_reasons("delta_t\t  ");
}

/// Given direct and macro-generated declarations, when inventoried, then both forms are present.
#[test]
fn report_inventory_includes_uncertainty_and_constructor_functions() {
    let functions = rust_functions();
    for name in [
        "delta_t",
        "delta_t_u",
        "delta_t_propagate",
        "nutation_u",
        "sun_rise_set_u",
        "sun_position_propagate",
        "new_u",
    ] {
        assert!(functions.contains(name), "inventory lacks {name}");
    }
}

/// Given duplicate omission rows, when parsed, then the coverage check rejects them.
#[test]
#[should_panic(expected = "duplicate gap")]
fn report_gap_rejects_duplicate_names() {
    gap_reasons("delta_t\treason\ndelta_t\tanother reason");
}
