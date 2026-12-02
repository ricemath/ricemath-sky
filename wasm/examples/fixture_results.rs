//! Runs every row of `tests/fixtures/values.tsv` through `call` and prints the bits of the results.
use core::cell::Cell;
use ricemath_sky_capi::RmSkyErrorDetail;
use ricemath_sky_wasm::{FUNCTION_NAMES, call, set_host_stand_in};
use std::io::Write;
use std::process::ExitCode;

const TABLE: &str = include_str!("../../tests/fixtures/values.tsv");

std::thread_local! {
    static STATE: Cell<[f64; 3]> = const { Cell::new([0.0; 3]) };
}

fn stand_in(_handle: u32, _jd_tt: f64, state: &mut [f64; 3]) -> i32 {
    *state = STATE.with(Cell::get);
    0
}

fn hex(values: &[f64]) -> String {
    let parts: Vec<String> = values
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect();
    parts.join(",")
}

fn text(field: &[core::ffi::c_char]) -> String {
    let bytes: Vec<u8> = field
        .iter()
        .map(|c| c.to_ne_bytes()[0])
        .take_while(|b| *b != 0)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

struct Columns {
    function: usize,
    variant: usize,
    a1: usize,
    error: usize,
}

/// The arguments of `call` (without the handle) and the values shown in the output.
fn build_args(name: &str, variant: &str, a: &[Option<f64>]) -> (Vec<f64>, Vec<f64>) {
    let mut args: Vec<f64> = a.iter().take(4).flatten().copied().collect();
    if name == "rise_transit_set" {
        let extra: Vec<f64> = a.iter().skip(4).map(|v| v.unwrap_or(0.0)).collect();
        if let [x, y, z] = extra.as_slice() {
            STATE.with(|s| s.set([*x, *y, *z]));
        }
        let mut shown = args.clone();
        shown.extend_from_slice(&extra);
        args.push(1.0);
        return (args, shown);
    }
    if name == "twilight" {
        args.push(match variant.split('/').next() {
            Some("civil") => 0.0,
            Some("nautical") => 1.0,
            _ => 2.0,
        });
    } else {
        args = a.iter().flatten().copied().collect();
    }
    let shown = args.clone();
    (args, shown)
}

fn outcome_ok(error: &str, variant: &str, code: i32, results: &[f64], field: &str) -> bool {
    match error {
        "-" => code == 0,
        "Absent" => {
            let flag = match variant.rsplit('/').next() {
                Some("rise") => 3,
                Some("transit") => 4,
                _ => 5,
            };
            code == 0 && results.get(flag).is_some_and(|v| *v == 0.0)
        }
        "NoValue" => code & 255 == 2,
        e => e
            .strip_prefix("InvalidInput:")
            .is_some_and(|n| code & 255 == 1 && field == n),
    }
}

/// Runs one row; returns the output line and whether the outcome matched.
fn run_row(c: &Columns, f: &[&str], id: &str) -> Option<(String, bool)> {
    let get = |i: usize| f.get(i).copied().unwrap_or("-");
    let (name, variant, error) = (get(c.function), get(c.variant), get(c.error));
    let a: Vec<Option<f64>> = (0..7)
        .map(|i| get(c.a1 + i))
        .map(|s| {
            if s == "-" {
                None
            } else {
                s.parse::<f64>().ok()
            }
        })
        .collect();
    let (args, shown) = build_args(name, variant, &a);
    let number = FUNCTION_NAMES
        .iter()
        .position(|n| n.to_str().is_ok_and(|s| s == name))?;
    let mut results = Vec::new();
    let mut detail = RmSkyErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    };
    let code = call(
        u32::try_from(number).ok()?,
        &args,
        &mut results,
        &mut detail,
    );
    let field = text(&detail.field);
    let ok = outcome_ok(error, variant, code, &results, &field);
    let (res, fld) = if code == 0 {
        (hex(&results), "-".to_string())
    } else if field.is_empty() {
        ("-".to_string(), "-".to_string())
    } else {
        ("-".to_string(), field)
    };
    Some((
        format!("R\t{name}\t{id}\t{}\t{code}\t{res}\t{fld}", hex(&shown)),
        ok,
    ))
}

fn main() -> ExitCode {
    let mut lines = TABLE
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.starts_with('#'));
    let Some((_, header)) = lines.next() else {
        return ExitCode::FAILURE;
    };
    let names: Vec<&str> = header.split('\t').collect();
    let col = |n: &str| names.iter().position(|x| *x == n);
    let (Some(function), Some(variant), Some(a1), Some(error)) =
        (col("function"), col("variant"), col("a1"), col("error"))
    else {
        return ExitCode::FAILURE;
    };
    let columns = Columns {
        function,
        variant,
        a1,
        error,
    };
    set_host_stand_in(Some(stand_in));
    let mut out = std::io::stdout().lock();
    let mut err = std::io::stderr().lock();
    let mut failed = false;
    let mut count = 0usize;
    for (index, line) in lines.filter(|(_, l)| !l.is_empty()) {
        let fields: Vec<&str> = line.split('\t').collect();
        let id = format!("values.tsv:{}", index + 1);
        let Some((text, ok)) = run_row(&columns, &fields, &id) else {
            failed = true;
            let _ = writeln!(err, "FAIL unknown function at {id}");
            continue;
        };
        if !ok {
            failed = true;
            let _ = writeln!(err, "FAIL {text}");
        }
        if writeln!(out, "{text}").is_err() {
            return ExitCode::FAILURE;
        }
        count += 1;
    }
    if writeln!(out, "END {count}").is_err() || failed {
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
