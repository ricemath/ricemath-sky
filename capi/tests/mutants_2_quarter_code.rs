//! Reachable quarter codes and boundary failures through the exported C API.

use core::ffi::CStr;
use ricemath_sky::Quarter;
use ricemath_sky_capi::{RmSkyErrorDetail, RmSkyMoonQuarter};

fn marked_detail() -> RmSkyErrorDetail {
    ricemath_sky_capi::fault_of(&ricemath_sky::Error::NoValue { reason: "marker" }, &[]).detail()
}

#[test]
fn every_reachable_quarter_matches_core_and_c_code() -> Result<(), ricemath_sky::Error> {
    // Given four consecutive phases, when exported, then every defined C code
    // occurs once and the time retains the core result's exact bits.
    let mut start = 2_451_545.0;
    let mut seen = Vec::new();
    for _ in 0..4 {
        let want = ricemath_sky::next_moon_quarter(start)?;
        let expected_code = match want.quarter {
            Quarter::New => Some(0),
            Quarter::FirstQuarter => Some(1),
            Quarter::Full => Some(2),
            Quarter::LastQuarter => Some(3),
            _ => None,
        };
        let mut out = RmSkyMoonQuarter {
            quarter: -99,
            jd_tt: f64::NAN,
        };
        let mut detail = marked_detail();
        // SAFETY: out and detail are distinct, aligned, writable values.
        let code = unsafe {
            ricemath_sky_capi::rm_sky_next_moon_quarter(start, &raw mut out, &raw mut detail)
        };
        assert_eq!(code, 0);
        assert_eq!(Some(out.quarter), expected_code);
        assert_eq!(out.jd_tt.to_bits(), want.jd_tt.to_bits());
        assert_eq!(
            detail,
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
        );
        seen.push(out.quarter);
        start = want.jd_tt + 1.0;
    }
    seen.sort_unstable();
    assert_eq!(seen, [0, 1, 2, 3]);
    Ok(())
}

#[test]
fn quarter_failures_preserve_output_and_identify_argument() {
    // Given invalid TT or a null output, when called, then status and detail
    // identify the failing argument and the existing output bits survive.
    for null_out in [false, true] {
        let mut out = RmSkyMoonQuarter {
            quarter: -99,
            jd_tt: -1.0,
        };
        let mut detail = marked_detail();
        let ptr = if null_out {
            core::ptr::null_mut()
        } else {
            &raw mut out
        };
        // SAFETY: ptr is null or points to out; detail is distinct and writable.
        let code =
            unsafe { ricemath_sky_capi::rm_sky_next_moon_quarter(f64::NAN, ptr, &raw mut detail) };
        let (expected, kind, name, field) = if null_out {
            (516, 4, c"null_pointer", c"out")
        } else {
            (257, 1, c"invalid_input", c"jd_tt")
        };
        assert_eq!(code, expected);
        assert_eq!(detail.code, expected);
        assert_eq!(ricemath_sky_capi::rm_sky_error_kind(code), kind);
        // SAFETY: the exported name is a static, nul-terminated string.
        let got_name = unsafe { CStr::from_ptr(ricemath_sky_capi::rm_sky_error_kind_name(code)) };
        assert_eq!(got_name, name);
        // SAFETY: the call wrote a complete detail with nul-terminated field text.
        let got_field = unsafe { CStr::from_ptr(detail.field.as_ptr()) };
        assert_eq!(got_field, field);
        if null_out {
            // SAFETY: the call wrote a complete detail with nul-terminated reason text.
            let reason = unsafe { CStr::from_ptr(detail.reason.as_ptr()) };
            assert_eq!(reason, c"the pointer is null");
        } else {
            let core_detail = ricemath_sky::next_moon_quarter(f64::NAN)
                .err()
                .map(|error| ricemath_sky_capi::fault_of(&error, &["jd_tt"]).detail());
            assert_eq!(Some(detail), core_detail);
        }
        assert_eq!(detail.set, 0);
        assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
        assert_eq!(detail.expected_value.to_bits(), 0.0_f64.to_bits());
        assert_eq!(detail.found_value.to_bits(), 0.0_f64.to_bits());
        assert_eq!(out.quarter, -99);
        assert_eq!(out.jd_tt.to_bits(), (-1.0_f64).to_bits());
    }
}
