//! The C constellation lookups agree bit for bit with the Rust core. The rows are made up (no real
//! boundary table); 150 rows cross the chunk size of the C code.
use core::f64::consts::{FRAC_PI_2, PI, TAU};

use ricemath_sky::Error;
use ricemath_sky::constellations::{
    ConstellationBoundary as Row, constellation_at, constellation_at_b1875,
};
use ricemath_sky_capi::*;

fn rows() -> Vec<Row> {
    (0..150u8)
        .map(|i| Row {
            ra_low: 0.0,
            ra_high: if i % 3 == 0 { PI } else { TAU },
            dec_low: FRAC_PI_2 - (f64::from(i) + 1.0) * PI / 300.0,
            abbreviation: [b'A' + i % 26, b'a' + i / 26, b'x'],
        })
        .collect()
}

fn blank() -> RmSkyConstellation {
    RmSkyConstellation {
        has_match: -1,
        abbreviation: [9; 3],
    }
}

/// One C call; `jd` of `None` selects the B1875.0 entry point.
fn c_call(ra: f64, dec: f64, jd: Option<f64>, r: &[Row]) -> (i32, RmSkyConstellation) {
    let c: Vec<RmSkyConstellationBoundary> = r
        .iter()
        .map(|r| RmSkyConstellationBoundary {
            ra_low: r.ra_low,
            ra_high: r.ra_high,
            dec_low: r.dec_low,
            abbreviation: r.abbreviation,
        })
        .collect();
    let mut out = blank();
    // SAFETY: the detail struct is plain data; zero is valid for every field.
    let mut d: RmSkyErrorDetail = unsafe { core::mem::zeroed() };
    // SAFETY: rows, output and detail are valid separate locals.
    let code = match jd {
        // SAFETY: as above.
        None => unsafe {
            rm_sky_constellation_at_b1875(ra, dec, c.as_ptr(), c.len(), &raw mut out, &raw mut d)
        },
        // SAFETY: as above.
        Some(j) => unsafe {
            rm_sky_constellation_at(ra, dec, j, c.as_ptr(), c.len(), &raw mut out, &raw mut d)
        },
    };
    (code, out)
}

fn same(want: Result<Option<[u8; 3]>, Error>, got: (i32, RmSkyConstellation)) {
    match want {
        Ok(w) => assert_eq!(
            (got.0, got.1.has_match, got.1.abbreviation),
            (0, i32::from(w.is_some()), w.unwrap_or([0; 3]))
        ),
        Err(_) => assert_eq!(
            (got.0 % 256, got.1.has_match),
            (RM_SKY_INVALID_INPUT, -1),
            "output untouched"
        ),
    }
}

// Given rows over several chunks, when directions of both entry points are looked up, then C equals the core.
#[test]
fn lookups_match_core() {
    let r = rows();
    for ia in 0..24 {
        for id in 0..61 {
            let ra = f64::from(ia) * TAU / 24.0 + 0.01;
            let dec = -0.1 + f64::from(id) * (FRAC_PI_2 + 0.2) / 60.0;
            same(
                constellation_at_b1875(ra, dec, &r),
                c_call(ra, dec, None, &r),
            );
            for jd in [2_451_545.0, 2_460_000.5, 2_415_020.0] {
                same(
                    constellation_at(ra, dec, jd, &r),
                    c_call(ra, dec, Some(jd), &r),
                );
            }
        }
    }
}

// Given bad inputs or rows, when called, then C fails as the core does and writes nothing.
#[test]
fn errors_match_core() {
    let r = rows();
    same(
        constellation_at_b1875(f64::NAN, 0.5, &r),
        c_call(f64::NAN, 0.5, None, &r),
    );
    same(
        constellation_at_b1875(1.0, 2.0, &r),
        c_call(1.0, 2.0, None, &r),
    );
    same(
        constellation_at(1.0, 0.5, f64::NAN, &r),
        c_call(1.0, 0.5, Some(f64::NAN), &r),
    );
    same(
        constellation_at_b1875(1.0, 0.5, &[]),
        c_call(1.0, 0.5, None, &[]),
    );
    for at in [64, 65, 149] {
        let mut bad = r.clone();
        bad[at].dec_low = FRAC_PI_2 - 0.001;
        let mut bad2 = r.clone();
        bad2[at].ra_high = bad2[at].ra_low;
        for b in [bad, bad2] {
            assert!(constellation_at_b1875(1.0, 1.5, &b).is_err());
            same(
                constellation_at_b1875(1.0, 1.5, &b),
                c_call(1.0, 1.5, None, &b),
            );
        }
    }
}

// Given a null row pointer with a count, or a null output, when called, then C reports an error.
#[test]
fn null_pointers() {
    let mut out = blank();
    // SAFETY: the detail struct is plain data; zero is valid for every field.
    let mut d: RmSkyErrorDetail = unsafe { core::mem::zeroed() };
    // SAFETY: the nulls are the case under test; the output and detail are valid locals.
    let a = unsafe {
        rm_sky_constellation_at_b1875(1.0, 0.5, core::ptr::null(), 3, &raw mut out, &raw mut d)
    };
    // SAFETY: a null output is reported as an error.
    let b = unsafe {
        rm_sky_constellation_at_b1875(
            1.0,
            0.5,
            core::ptr::null(),
            0,
            core::ptr::null_mut(),
            &raw mut d,
        )
    };
    assert_eq!(
        (a % 256, out.has_match, b % 256),
        (RM_SKY_INVALID_INPUT, -1, RM_SKY_NULL_POINTER)
    );
}
