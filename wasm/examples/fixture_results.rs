//! Runs every row of `tests/fixtures/values.tsv` through `call` and prints the bits of the results.
use ricemath_sky_capi::RmSkyErrorDetail;
use ricemath_sky_wasm::{FUNCTION_NAMES, call, set_host_stand_in};
use std::cell::Cell;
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
    let (Some(c_fn), Some(c_var), Some(c_a1), Some(c_err)) =
        (col("function"), col("variant"), col("a1"), col("error"))
    else {
        return ExitCode::FAILURE;
    };
    set_host_stand_in(Some(stand_in));
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    let mut failed = false;
    let mut count = 0usize;
    for (index, line) in lines {
        if line.is_empty() {
            continue;
        }
        let f: Vec<&str> = line.split('\t').collect();
        let get = |i: usize| f.get(i).copied().unwrap_or("-");
        let name = get(c_fn);
        let id = format!("values.tsv:{}", index + 1);
        let a: Vec<Option<f64>> = (0..7)
            .map(|i| get(c_a1 + i))
            .map(|s| {
                if s == "-" {
                    None
                } else {
                    s.parse::<f64>().ok()
                }
            })
            .collect();
        let mut args: Vec<f64> = a.iter().take(4).flatten().copied().collect();
        let mut shown;
        if name == "rise_transit_set" {
            let extra: Vec<f64> = a.iter().skip(4).map(|v| v.unwrap_or(0.0)).collect();
            if let [x, y, z] = extra.as_slice() {
                STATE.with(|s| s.set([*x, *y, *z]));
            }
            shown = args.clone();
            shown.extend_from_slice(&extra);
            args.push(1.0);
        } else {
            if name == "twilight" {
                let kind = match get(c_var).split('/').next() {
                    Some("civil") => 0.0,
                    Some("nautical") => 1.0,
                    _ => 2.0,
                };
                args.push(kind);
            } else {
                args = a.iter().flatten().copied().collect();
            }
            shown = args.clone();
        }
        let Some(number) = FUNCTION_NAMES
            .iter()
            .position(|n| n.to_str().is_ok_and(|s| s == name))
        else {
            eprintln!("unknown function {name} {id}");
            failed = true;
            continue;
        };
        let mut results = Vec::new();
        let mut detail: RmSkyErrorDetail = RmSkyErrorDetail {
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
            u32::try_from(number).unwrap_or(u32::MAX),
            &args,
            &mut results,
            &mut detail,
        );
        let field = text(&detail.field);
        let error = get(c_err);
        let ok = match error {
            "-" => code == 0,
            "Absent" => {
                let variant = get(c_var).rsplit('/').next().unwrap_or("");
                let flag = match variant {
                    "rise" => 3,
                    "transit" => 4,
                    _ => 5,
                };
                code == 0 && results.get(flag).is_some_and(|v| *v == 0.0)
            }
            "NoValue" => code & 255 == 2,
            e => e
                .strip_prefix("InvalidInput:")
                .is_some_and(|n| code & 255 == 1 && field == n),
        };
        if !ok {
            eprintln!("FAIL {name} {id} error={error} code={code} field={field}");
            failed = true;
        }
        let (res, fld) = if code == 0 {
            (hex(&results), "-".to_string())
        } else {
            (
                "-".to_string(),
                if field.is_empty() {
                    "-".to_string()
                } else {
                    field
                },
            )
        };
        if writeln!(
            out,
            "R\t{name}\t{id}\t{}\t{code}\t{res}\t{fld}",
            hex(&shown)
        )
        .is_err()
        {
            return ExitCode::FAILURE;
        }
        count += 1;
    }
    if writeln!(out, "END {count}").is_err() {
        return ExitCode::FAILURE;
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
