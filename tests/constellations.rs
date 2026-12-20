//! Constellation lookup. No real boundary table is used: the rows are made up here.
//!
//! References, independent of the crate code: the lookup decisions follow from how each table
//! is built. The B1875.0 places are computed below with rotation matrices from the IAU 1976
//! precession expressions (Lieske et al. 1977; from memory, read: none) and the Besselian
//! epoch `JD = 2415020.31352 + (B - 1900) * 365.242198781` (read: none).

use core::f64::consts::{FRAC_PI_2, TAU};

use ricemath_sky::Error;
use ricemath_sky::constellations::{
    ConstellationBoundary, JD_B1875, constellation_at, constellation_at_b1875,
};

const J2000_JD: f64 = 2_451_545.0;

fn row(ra_low: f64, ra_high: f64, dec_low: f64, name: [u8; 3]) -> ConstellationBoundary {
    ConstellationBoundary {
        ra_low,
        ra_high,
        dec_low,
        abbreviation: name,
    }
}

/// North cap, two halves of a middle band, the rest.
fn table() -> [ConstellationBoundary; 4] {
    [
        row(0.0, TAU, 1.0, *b"Cap"),
        row(0.0, 3.0, -0.5, *b"Eas"),
        row(3.0, TAU, -0.5, *b"Wes"),
        row(0.0, TAU, -FRAC_PI_2, *b"Sou"),
    ]
}

#[test]
fn rows_decide_with_included_low_edges() {
    let cases: [(f64, f64, &[u8; 3]); 9] = [
        (2.0, 1.2, b"Cap"),
        (2.0, 1.0, b"Cap"),
        (2.0, 0.999, b"Eas"),
        (3.0, 0.0, b"Wes"),
        (0.0, -0.5, b"Eas"),
        (TAU, 0.0, b"Eas"),
        (-0.1, 0.0, b"Wes"),
        (1.0, FRAC_PI_2, b"Cap"),
        (1.0, -FRAC_PI_2, b"Sou"),
    ];
    for (ra, dec, name) in cases {
        assert_eq!(
            constellation_at_b1875(ra, dec, &table()),
            Ok(Some(*name)),
            "{ra} {dec}"
        );
    }
}

#[test]
fn a_direction_outside_every_row_has_no_label() {
    assert_eq!(constellation_at_b1875(1.0, 0.0, &[]), Ok(None));
    let part = [row(0.0, 1.0, 0.0, *b"Aaa")];
    for (ra, dec) in [(1.0, 0.5), (2.0, 0.5), (0.5, -0.1)] {
        assert_eq!(constellation_at_b1875(ra, dec, &part), Ok(None));
    }
}

fn name_of(result: Result<Option<[u8; 3]>, Error>) -> &'static str {
    match result {
        Err(Error::InvalidInput { name, .. }) => name,
        _ => "no error",
    }
}

#[test]
fn bad_inputs_are_named_in_argument_order() {
    let t = table();
    assert_eq!(
        name_of(constellation_at_b1875(f64::NAN, 2.0, &t)),
        "right_ascension"
    );
    assert_eq!(name_of(constellation_at_b1875(0.0, 1.6, &t)), "declination");
    assert_eq!(
        name_of(constellation_at(f64::INFINITY, 0.0, J2000_JD, &t)),
        "right_ascension"
    );
    assert_eq!(
        name_of(constellation_at(0.0, -1.6, f64::NAN, &t)),
        "declination"
    );
    assert_eq!(name_of(constellation_at(0.0, 0.0, f64::NAN, &t)), "jd_tt");
    let bad = [
        row(-0.1, 1.0, 0.0, *b"Bad"),
        row(1.0, 1.0, 0.0, *b"Bad"),
        row(0.0, 7.0, 0.0, *b"Bad"),
        row(f64::NAN, 1.0, 0.0, *b"Bad"),
        row(0.0, 1.0, 1.6, *b"Bad"),
        row(0.0, 1.0, -1.6, *b"Bad"),
    ];
    for b in bad {
        assert_eq!(
            name_of(constellation_at_b1875(0.5, 0.5, &[b])),
            "boundaries",
            "{b:?}"
        );
        assert_eq!(
            name_of(constellation_at(0.5, 0.5, J2000_JD, &[b])),
            "boundaries",
            "{b:?}"
        );
    }
    let south_first = [t[3], t[0]];
    assert_eq!(
        name_of(constellation_at_b1875(0.5, 0.5, &south_first)),
        "boundaries"
    );
}

/// Turns the components `i` and `j` of `v` by `angle`, from axis `i` to axis `j`.
fn rotate(mut v: [f64; 3], i: usize, j: usize, angle: f64) -> [f64; 3] {
    let (sin, cos) = angle.sin_cos();
    (v[i], v[j]) = (cos * v[i] - sin * v[j], sin * v[i] + cos * v[j]);
    v
}

/// Right ascension and declination at B1875.0 of a J2000.0 direction (start epoch J2000.0,
/// so the start-epoch terms of the expressions vanish).
fn reference_b1875(ra: f64, dec: f64) -> (f64, f64) {
    let jd_b1875 = 2_415_020.313_52 + (1875.0 - 1900.0) * 365.242_198_781;
    let t = (jd_b1875 - J2000_JD) / 36_525.0;
    let rad = |arcsec: f64| (arcsec / 3600.0).to_radians();
    let zeta = rad(2306.2181 * t + 0.30188 * t * t + 0.017_998 * t * t * t);
    let z = rad(2306.2181 * t + 1.09468 * t * t + 0.018_203 * t * t * t);
    let theta = rad(2004.3109 * t - 0.42665 * t * t - 0.041_833 * t * t * t);
    let v = [dec.cos() * ra.cos(), dec.cos() * ra.sin(), dec.sin()];
    let w = rotate(rotate(rotate(v, 0, 1, zeta), 0, 2, theta), 0, 1, z);
    (
        w[1].atan2(w[0]).rem_euclid(TAU),
        w[2].atan2(w[0].hypot(w[1])),
    )
}

#[test]
fn a_j2000_direction_is_looked_up_at_its_b1875_place() {
    assert!((JD_B1875 - 2_405_889.258_550).abs() < 1e-5);
    let edge = 1e-8;
    for (ra, dec) in [
        (1.0, 0.5),
        (4.0, -1.2),
        (0.01, 0.0),
        (2.5, 1.4),
        (5.9, -0.3),
    ] {
        let (a, d) = reference_b1875(ra, dec);
        let around = [row(a - edge, a + edge, d - edge, *b"Hit")];
        assert_eq!(
            constellation_at(ra, dec, J2000_JD, &around),
            Ok(Some(*b"Hit"))
        );
        for miss in [
            row(a + edge, a + 2.0 * edge, d - edge, *b"Mis"),
            row(a - 2.0 * edge, a - edge, d - edge, *b"Mis"),
            row(a - edge, a + edge, d + edge, *b"Mis"),
        ] {
            assert_eq!(constellation_at(ra, dec, J2000_JD, &[miss]), Ok(None));
        }
        // Without precession the J2000.0 place is not in the box.
        assert_eq!(constellation_at_b1875(ra, dec, &around), Ok(None));
    }
}

// Replay of tests/fixtures/constellations.tsv (made by tools/oracle/gen_constellations.py; the
// rows of its tables are made up, not the IAU table). The crate is not used to make the file.
const FIXTURE: &str = include_str!("fixtures/constellations.tsv");

fn number(text: &str) -> f64 {
    text.parse::<f64>().unwrap_or(f64::NAN)
}

fn fixture_rows(text: &str) -> Vec<ConstellationBoundary> {
    text.split(';')
        .map(|item| {
            let part: Vec<&str> = item.split(',').collect();
            let mut name = [0_u8; 3];
            name.copy_from_slice(part[3].as_bytes());
            row(number(part[0]), number(part[1]), number(part[2]), name)
        })
        .collect()
}

#[test]
fn fixture_rows_replay_for_both_functions() {
    let mut replayed = 0;
    let mut empty_tables = 0;
    let mut precession_rows = 0;
    for line in FIXTURE.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        if f[5].starts_with("NULL:") {
            continue; // a null pointer exists only at the C boundary (capi tests)
        }
        let rows = if f[5] == "-" {
            Vec::new()
        } else {
            fixture_rows(f[5])
        };
        if rows.is_empty() {
            empty_tables += 1;
        }
        let (ra, dec) = (number(f[2]), number(f[3]));
        let got = if f[0] == "constellation_at" {
            precession_rows += 1;
            constellation_at(ra, dec, number(f[4]), &rows)
        } else {
            constellation_at_b1875(ra, dec, &rows)
        };
        if let Some(name) = f[6].strip_prefix("InvalidInput:") {
            assert_eq!(name_of(got), name, "{line}");
        } else {
            let want = if f[7] == "-" {
                None
            } else {
                f[7].as_bytes().try_into().ok()
            };
            assert_eq!(got, Ok(want), "{line}");
        }
        replayed += 1;
    }
    assert!(replayed >= 60 && empty_tables >= 2 && precession_rows >= 40);
}

#[test]
fn fixture_covers_edge_cases() {
    let cases = |c: &str| FIXTURE.lines().any(|l| l.split('\t').nth(1) == Some(c));
    for case in [
        "empty_table",
        "null_rows_nonzero_count",
        "ra_edge_pi",
        "dec_on_low_edge",
        "pole_north",
        "near_north_pole",
        "pole_south",
        "near_south_pole",
        "j2000_below_dec_edge",
        "y1900_west_of_ra_edge",
        "y2100_near_south_pole",
    ] {
        assert!(cases(case), "{case}");
    }
}

#[test]
fn sources_state_made_up_rows_and_clear_licence() {
    let spec = include_str!("../spec/constellations.yaml");
    let provenance = include_str!("../PROVENANCE.md");
    assert!(spec.contains("MADE UP") && spec.contains("not the IAU boundary table"));
    assert!(provenance.contains("made up") && provenance.contains("not the IAU boundary table"));
    for name in ["Delporte 1930", "Roman 1987"] {
        let at = spec.find(name).expect("cited");
        assert!(
            spec[at..].lines().take(3).any(|l| l.contains("read: none")),
            "{name}"
        );
    }
    for text in [spec, FIXTURE] {
        assert!(!text.contains("GPL") && !text.contains("CeCILL"));
    }
}

#[test]
fn fixture_states_that_its_rows_are_made_up() {
    assert!(FIXTURE.contains("MADE UP"));
    assert!(FIXTURE.contains("not the IAU boundary table"));
}
