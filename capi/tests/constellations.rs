//! The C constellation lookups agree bit for bit with the Rust core. The rows are made up here (no
//! real boundary table is used); 150 rows cross the chunk size of the C code.
use core::f64::consts::{FRAC_PI_2, PI, TAU};

use ricemath_sky::Error;
use ricemath_sky::constellations::{
    ConstellationBoundary, constellation_at, constellation_at_b1875,
};
use ricemath_sky_capi::*;

const N: u8 = 150;

fn detail() -> RmSkyErrorDetail {
    // SAFETY: the detail struct is plain data; zero is a valid value of every field.
    unsafe { core::mem::zeroed() }
}

fn blank_out() -> RmSkyConstellation {
    RmSkyConstellation {
        has_match: -1,
        abbreviation: [9; 3],
    }
}

fn rows() -> Vec<ConstellationBoundary> {
    (0..N)
        .map(|i| ConstellationBoundary {
            ra_low: 0.0,
            ra_high: if i % 3 == 0 { PI } else { TAU },
            dec_low: FRAC_PI_2 - (f64::from(i) + 1.0) * PI / 300.0,
            abbreviation: [b'A' + i % 26, b'a' + i / 26, b'x'],
        })
        .collect()
}

fn c_rows(rows: &[ConstellationBoundary]) -> Vec<RmSkyConstellationBoundary> {
    rows.iter()
        .map(|r| RmSkyConstellationBoundary {
            ra_low: r.ra_low,
            ra_high: r.ra_high,
            dec_low: r.dec_low,
            abbreviation: r.abbreviation,
        })
        .collect()
}

/// One C call; `jd` of `None` selects the B1875.0 entry point.
fn c_call(
    ra: f64,
    dec: f64,
    jd: Option<f64>,
    rows: &[RmSkyConstellationBoundary],
) -> (i32, RmSkyConstellation) {
    let (mut out, mut d) = (blank_out(), detail());
    // SAFETY: rows, output and detail are valid separate locals.
    let code = unsafe {
        match jd {
            None => rm_sky_constellation_at_b1875(
                ra,
                dec,
                rows.as_ptr(),
                rows.len(),
                &raw mut out,
                &raw mut d,
            ),
            Some(j) => rm_sky_constellation_at(
                ra,
                dec,
                j,
                rows.as_ptr(),
                rows.len(),
                &raw mut out,
                &raw mut d,
            ),
        }
    };
    (code, out)
}

fn same(want: Result<Option<[u8; 3]>, Error>, got: (i32, RmSkyConstellation)) {
    match want {
        Ok(Some(name)) => {
            assert_eq!(got.0, 0);
            assert_eq!((got.1.has_match, got.1.abbreviation), (1, name));
        }
        Ok(None) => {
            assert_eq!(got.0, 0);
            assert_eq!((got.1.has_match, got.1.abbreviation), (0, [0; 3]));
        }
        Err(_) => {
            assert_eq!(got.0 % 256, RM_SKY_INVALID_INPUT);
            assert_eq!(got.1.has_match, -1, "output untouched on error");
        }
    }
}

// Given rows over several chunks, when directions are looked up, then C equals the core.
#[test]
fn b1875_matches_core() {
    let r = rows();
    let c = c_rows(&r);
    for ia in 0..24 {
        for id in 0..61 {
            let ra = f64::from(ia) * TAU / 24.0 + 0.01;
            let dec = -0.1 + f64::from(id) * (FRAC_PI_2 + 0.2) / 60.0;
            same(
                constellation_at_b1875(ra, dec, &r),
                c_call(ra, dec, None, &c),
            );
        }
    }
}

// Given another epoch, when directions are looked up, then C equals the core.
#[test]
fn any_epoch_matches_core() {
    let r = rows();
    let c = c_rows(&r);
    for jd in [2_451_545.0, 2_460_000.5, 2_415_020.0] {
        for ia in 0..12 {
            for id in 0..20 {
                let ra = f64::from(ia) * 0.5;
                let dec = 0.05 + f64::from(id) * 0.07;
                same(
                    constellation_at(ra, dec, jd, &r),
                    c_call(ra, dec, Some(jd), &c),
                );
            }
        }
    }
}

// Given bad inputs or rows, when called, then C fails as the core does and writes nothing.
#[test]
fn errors_match_core() {
    let r = rows();
    let c = c_rows(&r);
    same(
        constellation_at_b1875(f64::NAN, 0.5, &r),
        c_call(f64::NAN, 0.5, None, &c),
    );
    same(
        constellation_at_b1875(1.0, 2.0, &r),
        c_call(1.0, 2.0, None, &c),
    );
    same(
        constellation_at(1.0, 0.5, f64::NAN, &r),
        c_call(1.0, 0.5, Some(f64::NAN), &c),
    );
    // A row that breaks the order or the range across a chunk end, and in the last chunk.
    for at in [64, 65, 149] {
        let mut bad = r.clone();
        bad[at].dec_low = FRAC_PI_2 - 0.001;
        let mut bad2 = r.clone();
        bad2[at].ra_high = bad2[at].ra_low;
        for b in [bad, bad2] {
            assert!(constellation_at_b1875(1.0, 1.5, &b).is_err());
            same(
                constellation_at_b1875(1.0, 1.5, &b),
                c_call(1.0, 1.5, None, &c_rows(&b)),
            );
        }
    }
}

// Given no rows, when called, then there is no match; a null row pointer with a count fails.
#[test]
fn empty_and_null_rows() {
    same(
        constellation_at_b1875(1.0, 0.5, &[]),
        c_call(1.0, 0.5, None, &[]),
    );
    let mut out = blank_out();
    let mut d = detail();
    // SAFETY: the output and detail are valid locals; the null rows are the case under test.
    let code = unsafe {
        rm_sky_constellation_at_b1875(1.0, 0.5, core::ptr::null(), 3, &raw mut out, &raw mut d)
    };
    assert_eq!(code % 256, RM_SKY_INVALID_INPUT);
    assert_eq!(out.has_match, -1);
    // SAFETY: a null output is reported as an error.
    let code = unsafe {
        rm_sky_constellation_at_b1875(
            1.0,
            0.5,
            core::ptr::null(),
            0,
            core::ptr::null_mut(),
            &raw mut d,
        )
    };
    assert_eq!(code % 256, RM_SKY_NULL_POINTER);
}
