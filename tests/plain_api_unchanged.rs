//! Pins the plain (no uncertainty) API: every public signature of `src/`, every function of
//! `capi/include/ricemath_sky.h`, and the result bits (f64 and f32) of the public scalar
//! functions at three normal points. A new function is allowed; a changed or missing pinned
//! line fails the test and names the function.
//!
//! Write the data again (the test never writes it):
//! `cargo test --offline --test plain_api_unchanged -- --ignored --exact print_plain_api --nocapture 2>/dev/null | grep '^@' | cut -c2- > tests/data/plain_api.txt`

use std::fs;
use std::path::Path;

use ricemath_sky::Error;
use ricemath_sky::frames::{
    angular_separation, ecliptic_to_equatorial, equatorial_to_ecliptic, equatorial_to_galactic,
    equatorial_to_horizontal, galactic_to_equatorial, greenwich_apparent_sidereal_time,
    greenwich_mean_sidereal_time, horizontal_to_equatorial, mean_obliquity, nutation,
    parallactic_angle, precess_equatorial,
};
use ricemath_sky::illumination::{bright_limb_angle, illuminated_fraction, phase_angle};
use ricemath_sky::moon::{moon_horizontal, moon_position, moon_topocentric};
use ricemath_sky::parallax::{geocentric_observer, topocentric_equatorial};
use ricemath_sky::phases::moon_illumination;
use ricemath_sky::refraction::{refraction_from_apparent, refraction_from_true};
use ricemath_sky::sun::{equation_of_time, sun_horizontal, sun_hour_angle, sun_position};
use ricemath_sky::sun_events::next_solar_longitude;
use ricemath_sky::time::{
    calendar_date, delta_t, jd_from_unix, tt_from_ut1, unix_from_jd, ut1_from_tt,
};

type Out = Result<Vec<f64>, Error>;
type Call = (&'static str, Vec<Vec<f64>>, fn(&[f64]) -> Out);

fn f32_bits(v: f64) -> u32 {
    // 1074 fractional digits represent every finite binary64 value exactly in decimal.
    // Parsing that exact value rounds directly to binary32 without a narrowing cast.
    format!("{v:.1074}")
        .parse::<f32>()
        .expect("finite scalar result as f32")
        .to_bits()
}

fn ang3(n: usize) -> Vec<Vec<f64>> {
    let base = [
        [0.7, 0.3, 0.4, 0.2],
        [2.1, -0.5, 0.9, 0.6],
        [4.2, 0.8, -0.3, 1.0],
    ];
    base.iter()
        .map(|r| r.iter().take(n).copied().collect())
        .collect()
}

fn t3() -> Vec<Vec<f64>> {
    vec![vec![2_451_545.0], vec![2_459_000.25], vec![2_440_000.75]]
}

fn obs() -> Vec<Vec<f64>> {
    vec![
        vec![2_451_545.0, 64.0, 0.8, 0.3, 100.0],
        vec![2_459_000.25, 69.0, -0.6, 2.0, 0.0],
        vec![2_440_000.75, 40.0, 0.4, -1.5, 500.0],
    ]
}

fn dt3() -> Vec<Vec<f64>> {
    vec![
        vec![2_451_545.0, 64.0],
        vec![2_459_000.25, 69.0],
        vec![2_440_000.75, 40.0],
    ]
}

fn refr3() -> Vec<Vec<f64>> {
    vec![
        vec![0.5, 1010.0, 10.0],
        vec![0.1, 900.0, -5.0],
        vec![1.2, 1013.25, 25.0],
    ]
}

fn eq2(e: ricemath_sky::Equatorial) -> Vec<f64> {
    vec![e.right_ascension, e.declination]
}

fn hz2(h: ricemath_sky::Horizontal) -> Vec<f64> {
    vec![h.azimuth, h.altitude]
}

/// The pinned scalar calls: name, three points (lists of arguments), and the call.
fn calls() -> Vec<Call> {
    let mut v = calls_frames();
    v.extend(calls_sky());
    v.extend(calls_sun());
    v
}

fn calls_frames() -> Vec<Call> {
    vec![
        ("mean_obliquity", t3(), |a| Ok(vec![mean_obliquity(a[0])?])),
        ("nutation", t3(), |a| {
            nutation(a[0]).map(|n| vec![n.longitude, n.obliquity])
        }),
        ("ecliptic_to_equatorial", ang3(3), |a| {
            ecliptic_to_equatorial(a[0], a[1], a[2]).map(eq2)
        }),
        ("equatorial_to_ecliptic", ang3(3), |a| {
            equatorial_to_ecliptic(a[0], a[1], a[2]).map(|e| vec![e.longitude, e.latitude])
        }),
        ("equatorial_to_horizontal", ang3(3), |a| {
            equatorial_to_horizontal(a[0], a[1], a[2]).map(hz2)
        }),
        ("horizontal_to_equatorial", ang3(3), |a| {
            horizontal_to_equatorial(a[0], a[1], a[2]).map(|h| vec![h.hour_angle, h.declination])
        }),
        ("parallactic_angle", ang3(3), |a| {
            Ok(vec![parallactic_angle(a[0], a[1], a[2])?])
        }),
        ("greenwich_mean_sidereal_time", t3(), |a| {
            Ok(vec![greenwich_mean_sidereal_time(a[0])?])
        }),
        (
            "greenwich_apparent_sidereal_time",
            vec![
                vec![2_451_545.0, 2_451_545.000_7],
                vec![2_459_000.25, 2_459_000.250_7],
                vec![2_440_000.75, 2_440_000.750_7],
            ],
            |a| Ok(vec![greenwich_apparent_sidereal_time(a[0], a[1])?]),
        ),
        ("angular_separation", ang3(4), |a| {
            Ok(vec![angular_separation(a[0], a[1], a[2], a[3])?])
        }),
        (
            "precess_equatorial",
            vec![
                vec![0.7, 0.3, 2_451_545.0, 2_459_000.5],
                vec![2.1, -0.5, 2_459_000.5, 2_451_545.0],
                vec![4.2, 0.8, 2_440_000.5, 2_470_000.5],
            ],
            |a| precess_equatorial(a[0], a[1], a[2], a[3]).map(eq2),
        ),
        ("equatorial_to_galactic", ang3(2), |a| {
            equatorial_to_galactic(a[0], a[1]).map(|g| vec![g.longitude, g.latitude])
        }),
        ("galactic_to_equatorial", ang3(2), |a| {
            galactic_to_equatorial(a[0], a[1]).map(eq2)
        }),
    ]
}

fn calls_sky() -> Vec<Call> {
    vec![
        (
            "phase_angle",
            vec![
                vec![0.5, 1.496e8, 384_400.0],
                vec![1.5, 1.4e8, 370_000.0],
                vec![2.8, 1.52e8, 400_000.0],
            ],
            |a| Ok(vec![phase_angle(a[0], a[1], a[2])?]),
        ),
        (
            "illuminated_fraction",
            vec![vec![0.3], vec![1.2], vec![2.9]],
            |a| Ok(vec![illuminated_fraction(a[0])?]),
        ),
        ("bright_limb_angle", ang3(4), |a| {
            Ok(vec![bright_limb_angle(a[0], a[1], a[2], a[3])?])
        }),
        ("moon_position", t3(), |a| {
            moon_position(a[0]).map(|m| {
                vec![
                    m.longitude,
                    m.latitude,
                    m.distance,
                    m.parallax,
                    m.apparent_longitude,
                    m.right_ascension,
                    m.declination,
                ]
            })
        }),
        ("moon_topocentric", obs(), |a| {
            moon_topocentric(a[0], a[1], a[2], a[3], a[4]).map(eq2)
        }),
        ("moon_horizontal", obs(), |a| {
            moon_horizontal(a[0], a[1], a[2], a[3], a[4]).map(hz2)
        }),
        (
            "geocentric_observer",
            vec![vec![0.0, 0.0], vec![0.8, 1000.0], vec![-1.2, 4000.0]],
            |a| geocentric_observer(a[0], a[1]).map(|o| vec![o.rho_sin, o.rho_cos]),
        ),
        (
            "topocentric_equatorial",
            vec![
                vec![0.7, 0.3, 384_400.0, 0.8, 100.0, 1.1],
                vec![2.1, -0.5, 370_000.0, -0.6, 0.0, 3.0],
                vec![4.2, 0.8, 400_000.0, 0.4, 500.0, 5.0],
            ],
            |a| topocentric_equatorial(a[0], a[1], a[2], a[3], a[4], a[5]).map(eq2),
        ),
        ("refraction_from_apparent", refr3(), |a| {
            Ok(vec![refraction_from_apparent(a[0], a[1], a[2])?])
        }),
        ("refraction_from_true", refr3(), |a| {
            Ok(vec![refraction_from_true(a[0], a[1], a[2])?])
        }),
    ]
}

fn calls_sun() -> Vec<Call> {
    vec![
        ("sun_position", t3(), |a| {
            sun_position(a[0]).map(|s| {
                vec![
                    s.true_longitude,
                    s.apparent_longitude,
                    s.distance,
                    s.right_ascension,
                    s.declination,
                ]
            })
        }),
        ("equation_of_time", t3(), |a| {
            Ok(vec![equation_of_time(a[0])?])
        }),
        (
            "sun_hour_angle",
            obs().iter().map(|o| vec![o[0], o[1], o[3]]).collect(),
            |a| Ok(vec![sun_hour_angle(a[0], a[1], a[2])?]),
        ),
        (
            "sun_horizontal",
            obs().iter().map(|o| o[..4].to_vec()).collect(),
            |a| sun_horizontal(a[0], a[1], a[2], a[3]).map(hz2),
        ),
        (
            "next_solar_longitude",
            vec![
                vec![2_451_545.0, 0.5],
                vec![2_459_000.25, 3.0],
                vec![2_440_000.75, 6.0],
            ],
            |a| Ok(vec![next_solar_longitude(a[0], a[1])?]),
        ),
        ("moon_illumination", t3(), |a| {
            moon_illumination(a[0])
                .map(|m| vec![m.elongation, m.phase_angle, m.illuminated_fraction])
        }),
        (
            "delta_t",
            vec![vec![1900.5], vec![1990.25], vec![2020.0]],
            |a| Ok(vec![delta_t(a[0])?]),
        ),
        ("tt_from_ut1", dt3(), |a| Ok(vec![tt_from_ut1(a[0], a[1])?])),
        ("ut1_from_tt", dt3(), |a| Ok(vec![ut1_from_tt(a[0], a[1])?])),
        (
            "jd_from_unix",
            vec![vec![0.0], vec![1.6e9], vec![-1.0e9]],
            |a| Ok(vec![jd_from_unix(a[0])?]),
        ),
        ("unix_from_jd", t3(), |a| Ok(vec![unix_from_jd(a[0])?])),
        ("calendar_date", t3(), |a| {
            calendar_date(a[0]).map(|c| vec![f64::from(c.year), f64::from(c.month), c.day])
        }),
    ]
}

fn hex64(v: &[f64]) -> String {
    v.iter()
        .map(|x| format!("{:016x}", x.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}

/// One line per call point: `R name point args => f64 bits | f32 bits`.
fn result_lines() -> Vec<String> {
    let mut lines = Vec::new();
    for (name, points, f) in calls() {
        for (i, p) in points.iter().enumerate() {
            let r = f(p).unwrap_or_else(|e| panic!("{name} point {i} failed: {e:?}"));
            let narrow: Vec<String> = r.iter().map(|v| format!("{:08x}", f32_bits(*v))).collect();
            lines.push(format!(
                "R {name} {i} {} => {} | {}",
                hex64(p),
                hex64(&r),
                narrow.join(",")
            ));
        }
    }
    lines
}

fn squeeze(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace("( ", "(")
        .replace(", )", ")")
}

/// One line per public function of `src/`: `S module signature`, white space squeezed.
fn signature_lines() -> Vec<String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files: Vec<_> = fs::read_dir(dir)
        .expect("read src")
        .map(|e| e.expect("entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .collect();
    files.sort();
    let mut lines = Vec::new();
    for path in files {
        let module = path
            .file_stem()
            .expect("stem")
            .to_string_lossy()
            .into_owned();
        let text = fs::read_to_string(&path).expect("read source");
        let mut sig = String::new();
        let mut open = false;
        for t in text.lines().map(str::trim) {
            if !open && (t.starts_with("pub fn ") || t.starts_with("pub const fn ")) {
                open = true;
            }
            if open {
                sig.push(' ');
                sig.push_str(t);
                if t.ends_with('{') || t.ends_with(';') {
                    open = false;
                    let s = squeeze(sig.trim().trim_end_matches('{'));
                    lines.push(format!("S {module} {s}"));
                    sig.clear();
                }
            }
        }
    }
    lines
}

/// One line per declaration of the C header that names an `rm_sky_` function.
fn header_lines() -> Vec<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("capi/include/ricemath_sky.h");
    let text = fs::read_to_string(path).expect("read header");
    let mut lines = Vec::new();
    let mut decl = String::new();
    for t in text.lines().map(str::trim) {
        if decl.is_empty() && t.starts_with("typedef") {
            continue;
        }
        if decl.is_empty() && (t.starts_with('*') || t.starts_with('/') || !t.contains("rm_sky_")) {
            continue;
        }
        decl.push(' ');
        decl.push_str(t);
        if t.ends_with(';') {
            if decl.contains('(') && !decl.contains("typedef") {
                lines.push(format!("C {}", squeeze(&decl)));
            }
            decl.clear();
        }
    }
    lines
}

fn all_lines() -> Vec<String> {
    let mut v = signature_lines();
    v.extend(header_lines());
    v.extend(result_lines());
    v
}

/// Names the function of a pinned line.
fn key(line: &str) -> String {
    let words: Vec<&str> = line.split_whitespace().collect();
    match words.first().copied() {
        Some("R") => format!("result {} point {}", words[1], words[2]),
        Some("S") => {
            let at = words.iter().position(|w| *w == "fn").map_or(2, |p| p + 1);
            format!(
                "{}::{}",
                words[1],
                words[at].split('(').next().unwrap_or("")
            )
        }
        _ => {
            let name = words
                .iter()
                .find(|w| w.contains("rm_sky_"))
                .copied()
                .unwrap_or("");
            name.trim_start_matches('*')
                .split('(')
                .next()
                .unwrap_or("")
                .to_string()
        }
    }
}

fn pinned() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/plain_api.txt");
    fs::read_to_string(path).expect("read tests/data/plain_api.txt")
}

fn differences(data: &str, now: &[String]) -> Vec<String> {
    let mut problems = Vec::new();
    for line in data.lines().filter(|l| !l.is_empty()) {
        if !now.iter().any(|l| l == line) {
            let k = key(line);
            let found = now.iter().any(|l| key(l) == k);
            problems.push(format!(
                "{}: {k}",
                if found { "changed" } else { "missing" }
            ));
        }
    }
    problems
}

#[test]
fn plain_api_is_unchanged() {
    let problems = differences(&pinned(), &all_lines());
    assert!(
        problems.is_empty(),
        "plain API differs from the pinned data:\n{}",
        problems.join("\n")
    );
}

#[test]
fn a_changed_pinned_line_is_named() {
    let now = all_lines();
    let first = now
        .iter()
        .find(|l| l.starts_with("R mean_obliquity"))
        .expect("line");
    let altered = first.replacen("=> ", "=> 0", 1);
    let problems = differences(&altered, &now);
    assert_eq!(
        problems,
        vec!["changed: result mean_obliquity point 0".to_string()]
    );
    let gone = "S sun fn removed_function(x: f64) -> f64".to_string();
    assert_eq!(
        differences(&gone, &now),
        vec!["missing: sun::removed_function".to_string()]
    );
}

#[test]
fn pinned_data_has_enough_points() {
    let data = pinned();
    let results = data.lines().filter(|l| l.starts_with("R ")).count();
    assert!(results >= 3 * calls().len(), "{results} result lines");
    assert!(data.lines().any(|l| l.starts_with("S ")));
    assert!(data.lines().any(|l| l.starts_with("C ")));
}

#[test]
#[ignore = "writes the data on stdout; see the header of this file"]
fn print_plain_api() {
    for l in all_lines() {
        println!("@{l}");
    }
}

/// Every `Cargo.toml` that names `libm` pins the exact version, so all ricemath libraries share one build.
#[test]
fn libm_version_is_exact() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for name in ["Cargo.toml", "capi/Cargo.toml", "wasm/Cargo.toml"] {
        let text = fs::read_to_string(root.join(name)).unwrap_or_default();
        for line in text.lines().filter(|l| l.trim_start().starts_with("libm")) {
            assert!(line.contains("\"=0.2.16\""), "{name}: {line}");
        }
    }
    let main = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    assert!(
        main.contains("libm = \"=0.2.16\""),
        "Cargo.toml lacks the pinned libm"
    );
}

// not here: error_kind: the C header gives the kind of an error as a whole number; no number result to pin
// not here: error_kind_name: gives a text
// not here: new_u: a constructor of a type with uncertainty; the plain pins do not cover it
// not here: note_text: gives a text
// not here: sun_times: gives a struct with text and calendar fields; exact in tests/whole_task.rs
