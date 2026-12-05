//! Successful quarter searches preserve core bits and clear caller-owned details.

use core::ffi::CStr;

use ricemath_sky::Quarter;
use ricemath_sky_capi::{RmSkyErrorDetail, RmSkyMoonQuarter};

#[test]
fn quarter_search_at_lower_bound_clears_detail_for_every_phase() -> Result<(), ricemath_sky::Error>
{
    // Given the lower model bound and four successive phases with dirty details,
    // when searched through C, then codes and time bits match the core and details clear.
    let mut start = 2_451_545.0 - 365_250.0;
    let mut seen = [false; 4];
    for _ in 0..4 {
        let expected = ricemath_sky::next_moon_quarter(start)?;
        let mut output = RmSkyMoonQuarter {
            quarter: -99,
            jd_tt: -0.0,
        };
        let mut detail = RmSkyErrorDetail {
            code: -1,
            set: u32::MAX,
            expected: u64::MAX,
            found: u64::MAX,
            index: u64::MAX,
            expected_value: -0.0,
            found_value: -0.0,
            field: [1; 32],
            reason: [1; 128],
        };
        // SAFETY: output and detail are separate, aligned, writable local values.
        let status = unsafe {
            ricemath_sky_capi::rm_sky_next_moon_quarter(start, &raw mut output, &raw mut detail)
        };
        assert_eq!(status, 0);
        assert_eq!(ricemath_sky_capi::rm_sky_error_kind(status), 0);
        // SAFETY: the exported helper returns a static nul-terminated string.
        let name = unsafe { CStr::from_ptr(ricemath_sky_capi::rm_sky_error_kind_name(status)) };
        assert_eq!(name.to_bytes_with_nul(), b"ok\0");
        let (code, present) = match expected.quarter {
            Quarter::New => (0, [true, false, false, false]),
            Quarter::FirstQuarter => (1, [false, true, false, false]),
            Quarter::Full => (2, [false, false, true, false]),
            Quarter::LastQuarter => (3, [false, false, false, true]),
            _ => (-1, [false; 4]),
        };
        for (seen, present) in seen.iter_mut().zip(present) {
            *seen |= present;
        }
        assert!((0..=3).contains(&code));
        assert_eq!(output.quarter, code);
        assert_eq!(output.jd_tt.to_bits(), expected.jd_tt.to_bits());
        assert_eq!(detail.code, 0);
        assert_eq!(detail.set, 0);
        assert_eq!(detail.expected, 0);
        assert_eq!(detail.found, 0);
        assert_eq!(detail.index, 0);
        assert_eq!(detail.expected_value.to_bits(), 0.0_f64.to_bits());
        assert_eq!(detail.found_value.to_bits(), 0.0_f64.to_bits());
        assert_eq!(detail.field, [0; 32]);
        assert_eq!(detail.reason, [0; 128]);
        start = expected.jd_tt + 1.0;
    }
    assert_eq!(seen, [true; 4]);
    Ok(())
}
