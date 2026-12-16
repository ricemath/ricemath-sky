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

type Matrix = [[f64; 3]; 3];

fn apply(m: Matrix, v: [f64; 3]) -> [f64; 3] {
    m.map(|r| r[0] * v[0] + r[1] * v[1] + r[2] * v[2])
}

fn about_z(a: f64) -> Matrix {
    [
        [a.cos(), -a.sin(), 0.0],
        [a.sin(), a.cos(), 0.0],
        [0.0, 0.0, 1.0],
    ]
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
    let about_y: Matrix = [
        [theta.cos(), 0.0, -theta.sin()],
        [0.0, 1.0, 0.0],
        [theta.sin(), 0.0, theta.cos()],
    ];
    let v = [dec.cos() * ra.cos(), dec.cos() * ra.sin(), dec.sin()];
    let w = apply(about_z(z), apply(about_y, apply(about_z(zeta), v)));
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
