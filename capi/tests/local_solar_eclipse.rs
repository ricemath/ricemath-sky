//! The C boundary of `local_solar_eclipse` gives the Rust results, bit for bit.

use ricemath_sky::phases::local_solar_eclipse;
use ricemath_sky_capi::{RmSkyLocalEclipse, rm_sky_local_solar_eclipse};

fn bits(v: &RmSkyLocalEclipse) -> ([i32; 4], [u64; 12]) {
    (
        [
            v.has_eclipse,
            v.has_second_contact,
            v.has_third_contact,
            v.kind,
        ],
        [
            v.maximum_jd_tt,
            v.maximum_sun_altitude,
            v.magnitude,
            v.moon_sun_ratio,
            v.first_contact_jd_tt,
            v.first_contact_sun_altitude,
            v.second_contact_jd_tt,
            v.second_contact_sun_altitude,
            v.third_contact_jd_tt,
            v.third_contact_sun_altitude,
            v.fourth_contact_jd_tt,
            v.fourth_contact_sun_altitude,
        ]
        .map(f64::to_bits),
    )
}

/// The inputs of every row of the reference file.
fn inputs() -> Vec<[f64; 5]> {
    let mut all: Vec<[f64; 5]> = include_str!("../../tests/reference/local_solar_eclipse.tsv")
        .lines()
        .filter(|line| line.starts_with("local_solar_eclipse\t"))
        .filter_map(|line| {
            let c: Vec<&str> = line.split('\t').collect();
            let values: Vec<f64> = c.iter().skip(2).take(5).filter_map(|x| x.parse().ok()).collect();
            values.try_into().ok()
        })
        .collect();
    all.dedup();
    all
}

#[test]
fn c_results_equal_rust_results() {
    let (mut seen, mut central) = (0, 0);
    for [jd, dt, lat, lon, h] in inputs() {
        let mut out = RmSkyLocalEclipse::from(None);
        // SAFETY: out is a writable local; a null detail is allowed.
        let code = unsafe {
            rm_sky_local_solar_eclipse(jd, dt, lat, lon, h, &raw mut out, core::ptr::null_mut())
        };
        match local_solar_eclipse(jd, dt, lat, lon, h) {
            Ok(want) => {
                assert_eq!(code, 0);
                assert_eq!(bits(&out), bits(&RmSkyLocalEclipse::from(want)));
                if let Some(e) = want {
                    seen += 1;
                    central += i32::from(e.second_contact.is_some());
                    assert_eq!(out.magnitude.to_bits(), e.magnitude.to_bits());
                    assert_eq!(
                        out.first_contact_jd_tt.to_bits(),
                        e.first_contact.jd_tt.to_bits()
                    );
                    assert_eq!(
                        out.fourth_contact_jd_tt.to_bits(),
                        e.fourth_contact.jd_tt.to_bits()
                    );
                }
            }
            Err(_) => assert_ne!(code, 0),
        }
    }
    assert!(
        seen > 0 && central > 0,
        "eclipses {seen}, central {central}"
    );
}

#[test]
fn errors_leave_the_output_and_null_output_is_refused() {
    let mut out = RmSkyLocalEclipse::from(None);
    // SAFETY: out is a writable local; null output and detail are allowed by the contract.
    unsafe {
        let code = rm_sky_local_solar_eclipse(
            f64::NAN,
            69.0,
            0.5,
            0.5,
            0.0,
            &raw mut out,
            core::ptr::null_mut(),
        );
        assert_eq!(code, 257);
        assert_eq!(out.has_eclipse, 0);
        let null = core::ptr::null_mut();
        assert_ne!(
            rm_sky_local_solar_eclipse(
                2_460_409.26,
                69.0,
                0.5,
                0.5,
                0.0,
                null,
                core::ptr::null_mut()
            ),
            0
        );
    }
}
