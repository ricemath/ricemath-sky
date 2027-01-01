//! Number-form boundary failures preserve caller outputs.
use ricemath_sky_capi::{
    RmRatio, rm_sky_delta_t_i64, rm_sky_delta_t_ratio, rm_sky_jd_from_unix_f32,
    rm_sky_tt_from_ut1_i64, rm_sky_tt_from_ut1_ratio,
};

fn missing_forms(index: &str, header: &str, examples: &str, gaps: &str) -> Vec<String> {
    let mut missing = Vec::new();
    for row in index.lines().skip(1) {
        let cells: Vec<_> = row.split('\t').collect();
        let [_, name, _, single, _, ratio, integer, ..] = cells.as_slice() else {
            missing.push("malformed shared index row".into());
            continue;
        };
        let name = *name;
        for (availability, suffix) in [(*single, "f32"), (*ratio, "ratio"), (*integer, "i64")] {
            let form = format!("{name}_{suffix}");
            let declared = header.contains(&format!("int32_t rm_sky_{form}("));
            if availability == "-" {
                assert!(!declared, "{form} is excluded by the shared list");
            } else if declared {
                if !examples.contains(&format!("fn {form}_example()")) {
                    missing.push(format!("{form}: no example test"));
                }
            } else if !gaps.lines().any(|line| {
                [name, form.as_str()]
                    .iter()
                    .any(|item| line.starts_with(&format!("- `{item}`: ")))
                    && line
                        .split_once(": ")
                        .is_some_and(|(_, reason)| !reason.is_empty())
            }) {
                missing.push(format!("{form}: no declaration or omission reason"));
            }
        }
    }
    missing
}

#[test]
fn indexed_forms_have_declarations_examples_or_documented_reasons() {
    // Given the shared index, when coverage runs, then each available C form has
    // an example test, or the linked omissions page gives the reason it is absent.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let read = |path| std::fs::read_to_string(root.join(path)).unwrap();
    let index = read("docs/number-forms.tsv");
    let header = read("capi/include/ricemath_sky.h");
    let examples = read("capi/tests/number_forms_generated.rs");
    let gaps = read("docs/c-number-form-gaps.md");
    for page in [read("docs/c-api.md"), read("capi/README.md")] {
        assert_eq!(page.matches("\n## Number types\n").count(), 1);
        assert!(!page.contains("no single-precision (`float`) function"));
        assert!(page.contains("c-number-form-gaps.md)"));
    }
    assert!(read("capi/README.md").contains("(../docs/c-number-form-gaps.md)"));
    let missing = missing_forms(&index, &header, &examples, &gaps);
    assert!(missing.is_empty(), "{}", missing.join("\n"));

    // A missing export or example must make the coverage check fail.
    for (header, examples) in [
        (
            header.replace("int32_t rm_sky_delta_t_f32(", "int32_t absent("),
            examples.clone(),
        ),
        (
            header,
            examples.replace("fn delta_t_f32_example()", "fn absent()"),
        ),
    ] {
        let missing = missing_forms(&index, &header, &examples, &gaps);
        assert!(missing.iter().any(|item| item.starts_with("delta_t_f32:")));
    }
}

#[test]
fn rounded_integer_and_invalid_denominator_are_refused() {
    let mut out = 17.0;
    // SAFETY: output is writable and detail is null.
    let code =
        unsafe { rm_sky_delta_t_i64(9_007_199_254_740_993, &raw mut out, core::ptr::null_mut()) };
    assert_eq!(code, 257);
    assert_eq!(out, 17.0);
    // SAFETY: output is writable and detail is null.
    let code = unsafe {
        rm_sky_delta_t_ratio(
            RmRatio { num: 1, den: 0 },
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 257);
    assert_eq!(out, 17.0);
    // SAFETY: output is writable and detail is null.
    let code = unsafe {
        rm_sky_delta_t_ratio(
            RmRatio {
                num: 9_007_199_254_740_993,
                den: 1,
            },
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 257);
}

#[test]
fn exact_integer_and_ratio_results_fit_the_c_struct_or_fail() {
    let mut out = RmRatio { num: 0, den: 1 };
    // SAFETY: output is writable and detail is null.
    let code = unsafe {
        rm_sky_tt_from_ut1_i64(
            9_007_199_254_740_993,
            0,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!(out.num, 9_007_199_254_740_993);
    assert_eq!(out.den, 1);
    // SAFETY: output is writable and detail is null.
    let code = unsafe {
        rm_sky_tt_from_ut1_ratio(
            RmRatio {
                num: i64::MAX,
                den: 1,
            },
            RmRatio { num: 86400, den: 1 },
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 2);
    assert_eq!(out.num, 9_007_199_254_740_993);
}

#[test]
fn input_above_single_precision_range_is_an_error() {
    let mut out = 17.0;
    // SAFETY: output is writable and detail is null.
    let code =
        unsafe { rm_sky_jd_from_unix_f32(f32::INFINITY, &raw mut out, core::ptr::null_mut()) };
    assert_ne!(code, 0);
    assert_eq!(out, 17.0);
}
