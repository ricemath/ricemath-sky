//! The fixture reader and the replay helper, shared by every test file (`mod common;`).
//!
//! [`replay`] runs one function over all its rows of `tests/fixtures/values.tsv`;
//! [`replay_events`] does the same for a function whose value may be absent (an event that
//! does not happen gives `Ok(None)`). The rules of the routes O and X are written in the header
//! of the fixture file and in the doc of [`replay_events`]. The helper collects every failed
//! check and panics at the end with the text `failed rows` and the list.
//! `tests/replay_guard.rs` proves that the helper rejects wrong results.
//!
//! A function under test is given as a closure `|variant, args|`: `variant` is the text of the
//! column `variant` (`-`, or the field of a result such as `right_ascension`, `rise`,
//! `civil/set`) and `args` holds the numeric arguments `a1` .. `a7` of the row (those that are
//! not `-`) in the order of the signature. Integer arguments (a year, a month) are given as
//! `f64` and turned back by [`int`] and [`uint`]. Examples:
//! `|_, a| julian_day(common::int(a[0]), common::uint(a[1]), a[2])`,
//! `|v, a| ecliptic_to_equatorial(a[0], a[1], a[2]).map(|q| common::pick(v, &[("right_ascension", q.right_ascension), ("declination", q.declination)]))`.
//!
//! Every item here is used by the test [`helpers_are_live`], so no test file needs a lint
//! exception for the items it does not use.

use core::f64::consts::{PI, TAU};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use ricemath_sky::Error;

/// The fixture file: the column names and the data rows (the header lines `#` are skipped).
pub(crate) struct Table {
    pub(crate) columns: Vec<String>,
    pub(crate) rows: Vec<Vec<String>>,
}

impl Table {
    /// Reads `tests/fixtures/values.tsv`.
    pub(crate) fn read() -> Self {
        let path: PathBuf = [
            env!("CARGO_MANIFEST_DIR"),
            "tests",
            "fixtures",
            "values.tsv",
        ]
        .iter()
        .collect();
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<String> = lines
            .next()
            .unwrap_or_else(|| panic!("values.tsv: no column line"))
            .split('\t')
            .map(str::to_string)
            .collect();
        let rows: Vec<Vec<String>> = lines
            .map(|l| {
                let f: Vec<String> = l.split('\t').map(str::to_string).collect();
                assert_eq!(f.len(), columns.len(), "values.tsv: bad row {l:?}");
                f
            })
            .collect();
        Self { columns, rows }
    }

    /// The index of a column.
    pub(crate) fn col(&self, column: &str) -> usize {
        self.columns
            .iter()
            .position(|c| c == column)
            .unwrap_or_else(|| panic!("values.tsv: no column {column}"))
    }
}

/// A number field (`nan`, `inf`, `-inf` and shortest round-trip decimal text).
pub(crate) fn num(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
}

/// An optional number field (`-` is none).
pub(crate) fn opt(field: &str) -> Option<f64> {
    (field != "-").then(|| num(field))
}

/// An integer argument given as `f64` (a year): the value must be a whole number in the
/// range of `i32`.
pub(crate) fn int(v: f64) -> i32 {
    let s = format!("{v}");
    s.parse()
        .unwrap_or_else(|e| panic!("not an integer argument {v}: {e}"))
}

/// A non-negative integer argument given as `f64` (a month).
pub(crate) fn uint(v: f64) -> u32 {
    let s = format!("{v}");
    s.parse()
        .unwrap_or_else(|e| panic!("not an unsigned integer argument {v}: {e}"))
}

/// The value of the field that `variant` names (its part after the last `/`) among the
/// `(name, value)` pairs of a result.
pub(crate) fn pick(variant: &str, fields: &[(&str, f64)]) -> f64 {
    let name = variant.rsplit('/').next().unwrap_or(variant);
    fields.iter().find(|(n, _)| *n == name).map_or_else(
        || panic!("no field {name} in the result (variant {variant})"),
        |(_, v)| *v,
    )
}

/// The difference `y - o`, reduced to `(-pi, pi]` when `period` is `tau`.
pub(crate) fn diff(y: f64, o: f64, period: &str) -> f64 {
    let d = y - o;
    if period == "tau" {
        let r = d.rem_euclid(TAU);
        if r > PI {
            r - TAU
        } else {
            r
        }
    } else {
        d
    }
}

/// `err <= bound` (false for NaN): the form of every bound check of the helper.
pub(crate) fn within(err: f64, bound: f64) -> bool {
    err <= bound
}

/// Panics with the list of failures, if there is one.
pub(crate) fn finish(failures: &[String]) {
    assert!(
        failures.is_empty(),
        "values.tsv: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// The numeric arguments of a row, in the order of the signature: `a1` .. `a7` (each one only
/// when its field is not `-`).
pub(crate) fn args(t: &Table, r: &[String]) -> Vec<f64> {
    ["a1", "a2", "a3", "a4", "a5", "a6", "a7"]
        .iter()
        .filter_map(|c| opt(&r[t.col(c)]))
        .collect()
}

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Report {
    /// The rows of the function.
    pub(crate) rows: usize,
    /// The rows that must give an error (`NoValue` or `InvalidInput`).
    pub(crate) error_rows: usize,
    /// The rows that must give `Ok(None)` (an absent event).
    pub(crate) absent_rows: usize,
    /// The rows with a route X value.
    pub(crate) x_rows: usize,
    /// The largest route O error in units of the tolerance of its row (at most 1).
    pub(crate) worst: f64,
}

/// Replays every row of `function` through `f(variant, args)` (a function with a value in
/// every valid row). See [`replay_events`] for the rules.
pub(crate) fn replay<F: Fn(&str, &[f64]) -> Result<f64, Error>>(function: &str, f: F) -> Report {
    replay_events(function, |v, a| f(v, a).map(Some))
}

/// Replays every row of `function` through `f(variant, args)`.
///
/// - Column `error`: `NoValue` must give `Error::NoValue`; `InvalidInput:<name>` must give
///   `Error::InvalidInput` with that name; `Absent` must give `Ok(None)`.
/// - Route O, other rows: `|y - o| <= tol` (a row with tol 0 must give exactly `o`); with
///   `period` `tau` the difference is first reduced to `(-pi, pi]`.
/// - Route X: `|y - x| <= tol + |x - o|` where the row has an `x`.
pub(crate) fn replay_events<F: Fn(&str, &[f64]) -> Result<Option<f64>, Error>>(
    function: &str,
    f: F,
) -> Report {
    let t = Table::read();
    let (cf, cv, ce, co, ct, cp, cx) = (
        t.col("function"),
        t.col("variant"),
        t.col("error"),
        t.col("o"),
        t.col("tol"),
        t.col("period"),
        t.col("x"),
    );
    let mut report = Report::default();
    let mut failures = Vec::new();
    for r in t.rows.iter().filter(|r| r[cf] == function) {
        report.rows += 1;
        let a = args(&t, r);
        let at = format!("{function} variant={} args={a:?}", r[cv]);
        let got = f(&r[cv], &a);
        let error = r[ce].as_str();
        if error == "Absent" {
            report.absent_rows += 1;
            if !matches!(got, Ok(None)) {
                failures.push(format!("{at}: expected no event, got {got:?}"));
            }
            continue;
        }
        if error != "-" {
            report.error_rows += 1;
            let ok = match error.strip_prefix("InvalidInput:") {
                Some(want) => matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                None => matches!(got, Err(Error::NoValue { .. })),
            };
            if !ok {
                failures.push(format!("{at}: expected {error}, got {got:?}"));
            }
            continue;
        }
        let o = num(&r[co]);
        let y = match got {
            Ok(Some(y)) => y,
            other => {
                failures.push(format!("{at}: expected {o:e}, got {other:?}"));
                continue;
            }
        };
        let tol = num(&r[ct]);
        let err = diff(y, o, &r[cp]).abs();
        if tol > 0.0 {
            report.worst = report.worst.max(err / tol);
        }
        if !within(err, tol) {
            failures.push(format!(
                "{at}: route O: got {y:e}, oracle {o:e}, error {err:e}, bound {tol:e}"
            ));
        }
        if let Some(x) = opt(&r[cx]) {
            report.x_rows += 1;
            let dx = diff(y, x, &r[cp]).abs();
            if !within(dx, tol + diff(x, o, &r[cp]).abs()) {
                failures.push(format!("{at}: route X: got {y:e}, numpy {x:e}"));
            }
        }
    }
    assert!(report.rows > 0, "values.tsv: no rows of {function}");
    finish(&failures);
    eprintln!("values.tsv {function}: {report:?}");
    report
}

/// The rows of each function of the fixture file.
pub(crate) fn row_counts() -> HashMap<String, usize> {
    let t = Table::read();
    let cf = t.col("function");
    let mut counts = HashMap::new();
    for r in &t.rows {
        *counts.entry(r[cf].clone()).or_insert(0) += 1;
    }
    counts
}

/// Keeps every helper of this module in use in every test file (no dead-code exception).
#[test]
fn helpers_are_live() {
    let counts = row_counts();
    assert!(counts.contains_key("julian_day"));
    assert_eq!(int(-4713.0), -4713);
    assert_eq!(uint(12.0), 12);
    assert!((pick("civil/rise", &[("set", 1.0), ("rise", 2.0)]) - 2.0).abs() < 1e-300);
    assert!(diff(0.1, TAU - 0.1, "tau") > 0.0);
    assert!(within(0.0, 0.0) && !within(f64::NAN, 1.0));
    let r = replay("tt_from_ut1", |_, a| {
        ricemath_sky::time::tt_from_ut1(a[0], a[1])
    });
    assert!(r.rows > 0 && r.error_rows > 0 && r.absent_rows == 0 && r.x_rows == 0);
    assert!(r.worst <= 1.0);
}
