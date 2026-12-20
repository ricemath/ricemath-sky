//! Prints native result bits; `--perl` includes every fixture family.
use core::cell::Cell;
use ricemath_sky::Error;
use ricemath_sky::planet_events::{
    Apsis, Orbit, SkyPosition, TransitQuery, next_apsis_kepler, next_apsis_search,
    planet_transit_search,
};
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

fn empty_detail() -> RmSkyErrorDetail {
    RmSkyErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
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
fn run_row(c: &Columns, f: &[&str], id: &str, details: bool) -> Option<(String, bool)> {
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
    let mut detail = empty_detail();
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
        format!(
            "R\t{name}\t{id}\t{}\t{code}\t{res}\t{fld}{}",
            hex(&shown),
            if details {
                format!(
                    "\t{}\t{}\t{}\t{}\t{}\t{:016x}\t{:016x}",
                    text(&detail.reason),
                    detail.set,
                    detail.expected,
                    detail.found,
                    detail.index,
                    detail.expected_value.to_bits(),
                    detail.found_value.to_bits()
                )
            } else {
                String::new()
            }
        ),
        ok,
    ))
}

// Supplemental binding inputs are not oracle fixtures: the native output is replayed
// under WebAssembly to check the ABI and platform bit parity of the appended functions.
fn appended_results(out: &mut impl Write) -> std::io::Result<usize> {
    let mut count = 0;
    for (name, args) in [
        ("equatorial_to_ecliptic", vec![1.2, -0.3, 0.409]),
        ("horizontal_to_equatorial", vec![1.2, -0.3, 0.5]),
        ("parallactic_angle", vec![1.2, -0.3, 0.5]),
        (
            "precess_equatorial",
            vec![1.2, -0.3, 2_451_545.0, 2_452_779.5],
        ),
        ("equatorial_to_galactic", vec![1.2, -0.3]),
        ("galactic_to_equatorial", vec![1.2, -0.3]),
        ("day_of_week", vec![2_451_545.0]),
        ("jd_from_unix", vec![1_234_567_890.125]),
        ("unix_from_jd", vec![2_451_545.125]),
        ("equation_of_time", vec![2_451_545.0]),
        ("sun_hour_angle", vec![2_451_545.0, 63.8, 0.7]),
        ("sun_horizontal", vec![2_451_545.0, 63.8, -0.4, 0.7]),
        (
            "moon_topocentric",
            vec![2_451_545.0, 63.8, -0.4, 0.7, 123.0],
        ),
        ("moon_horizontal", vec![2_451_545.0, 63.8, -0.4, 0.7, 123.0]),
        ("next_moon_apsis", vec![2_451_545.0]),
        ("next_moon_node", vec![2_451_545.0]),
        ("next_lunar_eclipse", vec![2_451_545.0]),
        ("next_solar_eclipse", vec![2_451_545.0]),
        ("next_solar_longitude", vec![2_451_545.0, 0.7]),
        ("day_of_year", vec![2024.0, 3.0, 1.0]),
        ("gregorian_easter", vec![2024.0]),
        ("equinox_solstice", vec![2024.0, 2.0]),
        ("lunar_shadow_radii", vec![2_451_545.0]),
    ] {
        let Some(number) = FUNCTION_NAMES
            .iter()
            .position(|n| n.to_str() == Ok(name))
            .and_then(|n| u32::try_from(n).ok())
        else {
            return Err(std::io::Error::other("missing appended function"));
        };
        let mut bad = args.clone();
        if let Some(first) = bad.first_mut() {
            *first = f64::NAN;
        }
        for (variant, a) in [("valid", args), ("invalid", bad)] {
            let mut result = Vec::new();
            let mut detail = empty_detail();
            let code = call(number, &a, &mut result, &mut detail);
            if (variant == "valid") != (code == 0) {
                return Err(std::io::Error::other("unexpected appended outcome"));
            }
            let field = text(&detail.field);
            writeln!(
                out,
                "R\t{name}\tbinding:{variant}\t{}\t{code}\t{}\t{}",
                hex(&a),
                if code == 0 { hex(&result) } else { "-".into() },
                if field.is_empty() { "-" } else { &field }
            )?;
            count += 1;
        }
    }
    Ok(count)
}

const FIXTURE_TABLES: [(&str, &str); 10] = [
    ("values.tsv", TABLE),
    (
        "calendar.tsv",
        include_str!("../../tests/data/calendar.tsv"),
    ),
    (
        "frame_inverses.tsv",
        include_str!("../../tests/data/frame_inverses.tsv"),
    ),
    (
        "lunar_eclipse.tsv",
        include_str!("../../tests/data/lunar_eclipse.tsv"),
    ),
    (
        "moon_apsides.tsv",
        include_str!("../../tests/data/moon_apsides.tsv"),
    ),
    (
        "moon_local.tsv",
        include_str!("../../tests/data/moon_local.tsv"),
    ),
    (
        "precession.tsv",
        include_str!("../../tests/data/precession.tsv"),
    ),
    ("seasons.tsv", include_str!("../../tests/data/seasons.tsv")),
    (
        "solar_eclipse.tsv",
        include_str!("../../tests/data/solar_eclipse.tsv"),
    ),
    (
        "sun_local.tsv",
        include_str!("../../tests/data/sun_local.tsv"),
    ),
];

const EVENT_TIME: f64 = 2_451_600.25;

/// Plain arithmetic only, so that a host callback gives the same bits.
fn event_distance(jd_tt: f64) -> f64 {
    let x = (jd_tt - EVENT_TIME) * 0.001;
    1.0 + x * x
}

/// The transit row of `planet_event_rows`: fixed Sun, planet moving across its disc.
fn transit_row() -> std::io::Result<EventRow> {
    let query = TransitQuery {
        jd_tt_start: EVENT_TIME - 10.0,
        jd_tt_end: EVENT_TIME + 10.0,
        sun_radius_km: 696_000.0,
        planet_radius_km: 6_052.0,
    };
    let sun = |_| {
        Ok(SkyPosition {
            right_ascension: 0.0,
            declination: 0.0,
            distance: 1.0,
        })
    };
    let planet = |jd_tt: f64| {
        Ok(SkyPosition {
            right_ascension: (jd_tt - EVENT_TIME) * 0.001,
            declination: 0.001,
            distance: 0.3,
        })
    };
    let transit = planet_transit_search(&query, sun, planet)
        .map_err(|e| std::io::Error::other(e.to_string()))?
        .ok_or_else(|| std::io::Error::other("no transit"))?;
    let inner = transit
        .interior
        .ok_or_else(|| std::io::Error::other("no interior contacts"))?;
    Ok((
        "planet_transit_search",
        vec![
            query.jd_tt_start,
            query.jd_tt_end,
            query.sun_radius_km,
            query.planet_radius_km,
        ],
        vec![
            1.0,
            1.0,
            transit.exterior_ingress,
            inner.0,
            transit.greatest,
            inner.1,
            transit.exterior_egress,
            transit.min_separation,
        ],
    ))
}

/// A function name, its arguments and its results.
type EventRow = (&'static str, Vec<f64>, Vec<f64>);

/// Rows of the planet events, computed by the Rust crate; the fixture tables hold none.
/// `matlab/tests/test_replay.m` rebuilds the callbacks of the two callback rows.
fn planet_event_rows(out: &mut impl Write) -> std::io::Result<usize> {
    let failed = |e: Error| std::io::Error::other(e.to_string());
    let orbit = Orbit {
        epoch_jd_tt: EVENT_TIME,
        mean_anomaly: 0.5,
        mean_motion: 0.07,
        semi_major_axis: 0.387,
        eccentricity: 0.2056,
    };
    let start = EVENT_TIME + 1.0;
    let mut rows = Vec::new();
    for (apsis, code) in [(Apsis::Perihelion, 0.0), (Apsis::Aphelion, 1.0)] {
        let event = next_apsis_kepler(start, apsis, &orbit).map_err(failed)?;
        let args = [start, code, EVENT_TIME, 0.5, 0.07, 0.387, 0.2056];
        rows.push((
            "next_apsis_kepler",
            args.to_vec(),
            vec![event.jd_tt, event.distance],
        ));
    }
    let before = EVENT_TIME - 40.0;
    let event = next_apsis_search(before, Apsis::Perihelion, 10.0, |jd_tt| {
        Ok(event_distance(jd_tt))
    })
    .map_err(failed)?;
    rows.push((
        "next_apsis_search",
        vec![before, 0.0, 10.0],
        vec![event.jd_tt, event.distance],
    ));
    rows.push(transit_row()?);
    for (index, (name, args, results)) in rows.iter().enumerate() {
        writeln!(
            out,
            "R\t{name}\tplanet_events:{index}\t{}\t0\t{}\t-",
            hex(args),
            hex(results)
        )?;
    }
    Ok(rows.len())
}

// A separate stream preserves the seven-column contract used by older bindings.
fn fixture_results(out: &mut impl Write, details: bool) -> std::io::Result<usize> {
    let columns = Columns {
        function: 0,
        variant: 1,
        a1: 2,
        error: 9,
    };
    let mut count = if details { planet_event_rows(out)? } else { 0 };
    for (name, table) in FIXTURE_TABLES {
        let mut header = Vec::new();
        for (line, row) in table.lines().enumerate() {
            if let Some(text) = row.strip_prefix("# function\t") {
                header = core::iter::once("function")
                    .chain(text.split('\t'))
                    .collect();
            }
            if row.starts_with('#') || row.is_empty() {
                continue;
            }
            if row.starts_with("function\t") {
                header = row.split('\t').collect();
                continue;
            }
            let cells: Vec<&str> = row.split('\t').collect();
            let get = |key: &str| {
                header
                    .iter()
                    .position(|v| *v == key)
                    .and_then(|i| cells.get(i))
                    .copied()
                    .unwrap_or("-")
            };
            let mut fields = vec![get("function"), get("variant")];
            let mut keys = ["a1", "a2", "a3", "a4", "a5", "a6", "a7"];
            if name == "calendar.tsv" {
                keys[..3].copy_from_slice(&["a", "b", "c"]);
            } else if name == "moon_local.tsv" {
                let local = ["jd_ut1", "delta_t", "latitude", "longitude", "height_m"];
                keys[..5].copy_from_slice(&local);
            }
            fields.extend(keys.map(get));
            let error = if name == "moon_local.tsv" && get("error") != "-" {
                format!("InvalidInput:{}", get("error"))
            } else {
                get("error").to_string()
            };
            fields.push(&error);
            let id = format!("{name}:{}", line + 1);
            let Some((text, ok)) = run_row(&columns, &fields, &id, details) else {
                return Err(std::io::Error::other(format!("unknown function at {id}")));
            };
            if !ok {
                return Err(std::io::Error::other(format!("unexpected outcome {text}")));
            }
            writeln!(out, "{text}")?;
            count += 1;
        }
    }
    Ok(count)
}

/// Oracle inputs plus native result bits, isolated from older scalar replay consumers.
fn constellation_results(out: &mut impl Write) -> std::io::Result<usize> {
    let mut count = 0;
    for line in include_str!("../../tests/fixtures/constellations.tsv")
        .lines()
        .filter(|l| l.starts_with("constellation_at"))
    {
        let f: Vec<&str> = line.split('\t').collect();
        let [name, case, ra, dec, jd, boundaries, error, matched] = f.as_slice() else {
            return Err(std::io::Error::other(
                "invalid constellation fixture columns",
            ));
        };
        if boundaries.starts_with("NULL:") {
            continue;
        } // No pointer inputs in Excel.
        let number = |s: &str| s.parse::<f64>().map_err(std::io::Error::other);
        let mut args = vec![number(ra)?, number(dec)?];
        if *name == "constellation_at" {
            args.push(number(jd)?);
        }
        if *boundaries != "-" {
            for row in boundaries.split(';') {
                let r: Vec<&str> = row.split(',').collect();
                let [low, high, dec, label] = r.as_slice() else {
                    return Err(std::io::Error::other("invalid boundary fixture columns"));
                };
                args.extend([number(low)?, number(high)?, number(dec)?]);
                let bytes = label.as_bytes();
                let label = bytes.iter().fold(0_u32, |v, b| (v << 8) | u32::from(*b));
                args.push(f64::from(label));
            }
        }
        let id = FUNCTION_NAMES
            .iter()
            .position(|n| n.to_str() == Ok(*name))
            .and_then(|n| u32::try_from(n).ok())
            .ok_or_else(|| std::io::Error::other("missing constellation handler"))?;
        let mut result = Vec::new();
        let mut detail = empty_detail();
        let code = call(id, &args, &mut result, &mut detail);
        let field = text(&detail.field);
        if !outcome_ok(error, "", code, &result, &field) {
            return Err(std::io::Error::other(format!(
                "unexpected constellation outcome: {case}"
            )));
        }
        if code == 0 {
            let label = matched.bytes().fold(0_u32, |v, b| (v << 8) | u32::from(b));
            let expected = if *matched == "-" {
                vec![0.0, 0.0]
            } else {
                vec![1.0, f64::from(label)]
            };
            if result != expected {
                return Err(std::io::Error::other("oracle label differs"));
            }
        }
        writeln!(
            out,
            "R\t{}\tconstellations.tsv:{}\t{}\t{code}\t{}\t{}",
            name,
            case,
            hex(&args),
            if code == 0 { hex(&result) } else { "-".into() },
            if field.is_empty() { "-" } else { &field }
        )?;
        count += 1;
    }
    Ok(count)
}

fn excel_results(with_scalar: bool) -> ExitCode {
    set_host_stand_in(Some(stand_in));
    let mut out = std::io::stdout().lock();
    let result = (|| {
        let base = if with_scalar {
            fixture_results(&mut out, false)?
        } else {
            0
        };
        let count = base + constellation_results(&mut out)?;
        writeln!(out, "END {count}")
    })();
    if result.is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn main() -> ExitCode {
    let mode = std::env::args().nth(1);
    if matches!(mode.as_deref(), Some("--constellations" | "--excel")) {
        return excel_results(mode.as_deref() == Some("--excel"));
    }
    if matches!(mode.as_deref(), Some("--matlab" | "--perl")) {
        set_host_stand_in(Some(stand_in));
        let mut out = std::io::stdout().lock();
        return match fixture_results(&mut out, mode.as_deref() == Some("--matlab")) {
            Ok(count) if writeln!(out, "END {count}").is_ok() => ExitCode::SUCCESS,
            result => {
                let _ = writeln!(
                    std::io::stderr().lock(),
                    "native fixture stream: {result:?}"
                );
                ExitCode::FAILURE
            }
        };
    }
    if std::env::args().nth(1).as_deref() == Some("--appended") {
        let mut out = std::io::stdout().lock();
        return match appended_results(&mut out) {
            Ok(count) if writeln!(out, "END {count}").is_ok() => ExitCode::SUCCESS,
            _ => ExitCode::FAILURE,
        };
    }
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
        let Some((text, ok)) = run_row(&columns, &fields, &id, false) else {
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
