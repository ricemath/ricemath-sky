//! Quarter search errors preserve the core failure and the C pointer-check order.

use core::ffi::CStr;

use ricemath_sky_capi::{RmSkyMoonQuarter, fault_of};

#[test]
fn quarter_search_failure_preserves_output_and_core_detail() {
    // Given invalid and terminal model dates, when C searches, then the core error
    // is preserved and neither output field is written.
    for jd_tt in [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        2_451_545.0 - 365_250.0 - 1.0,
        2_451_545.0 + 365_250.0,
        2_451_545.0 + 365_250.0 + 1.0,
    ] {
        let error = ricemath_sky::next_moon_quarter(jd_tt).unwrap_err();
        let expected = fault_of(&error, &["jd_tt"]).detail();
        let mut detail = fault_of(&ricemath_sky::Error::NoValue { reason: "stale" }, &[]).detail();
        let mut output = RmSkyMoonQuarter {
            quarter: -99,
            jd_tt: -0.0,
        };
        // SAFETY: output and detail are separate, aligned, writable local values.
        let status = unsafe {
            ricemath_sky_capi::rm_sky_next_moon_quarter(jd_tt, &raw mut output, &raw mut detail)
        };
        assert_eq!(status, 257);
        assert_eq!(detail, expected);
        assert_eq!(detail.code, status);
        assert_eq!(detail.set, 0);
        assert_eq!(ricemath_sky_capi::rm_sky_error_kind(status), 1);
        // SAFETY: the name helper returns a static nul-terminated string.
        let name = unsafe { CStr::from_ptr(ricemath_sky_capi::rm_sky_error_kind_name(status)) };
        assert_eq!(name.to_bytes_with_nul(), b"invalid_input\0");
        assert_eq!(output.quarter, -99);
        assert_eq!(output.jd_tt.to_bits(), (-0.0_f64).to_bits());
    }
}

#[test]
fn quarter_null_output_precedes_invalid_date() {
    // Given an invalid date and null output, when C searches, then the pointer
    // error at position one takes precedence over the date error.
    let mut detail = fault_of(&ricemath_sky::Error::NoValue { reason: "stale" }, &[]).detail();
    // SAFETY: null output is checked by the boundary; detail is writable and aligned.
    let status = unsafe {
        ricemath_sky_capi::rm_sky_next_moon_quarter(
            f64::NAN,
            core::ptr::null_mut(),
            &raw mut detail,
        )
    };
    assert_eq!(status, 516);
    assert_eq!(ricemath_sky_capi::rm_sky_error_kind(status), 4);
    // SAFETY: the name helper returns a static nul-terminated string.
    let name = unsafe { CStr::from_ptr(ricemath_sky_capi::rm_sky_error_kind_name(status)) };
    assert_eq!(name.to_bytes_with_nul(), b"null_pointer\0");
    assert_eq!(detail.code, status);
    assert_eq!(detail.set, 0);
    assert_eq!(detail.expected, 0);
    assert_eq!(detail.found, 0);
    assert_eq!(detail.index, 0);
    assert_eq!(detail.expected_value.to_bits(), 0.0_f64.to_bits());
    assert_eq!(detail.found_value.to_bits(), 0.0_f64.to_bits());
    assert_eq!(&detail.field[..4], &[111, 117, 116, 0]);
    assert!(detail.field[4..].iter().all(|byte| *byte == 0));
    assert_eq!(detail.reason.last(), Some(&0));
}
