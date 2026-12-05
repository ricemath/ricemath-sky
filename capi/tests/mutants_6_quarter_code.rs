//! Checks the current quarter enum through the exported C search.

use ricemath_sky::Quarter;
use ricemath_sky_capi::{RmSkyMoonQuarter, rm_sky_next_moon_quarter};

#[test]
fn exported_quarter_codes_and_times_match_every_core_variant() -> Result<(), ricemath_sky::Error> {
    // Given a full lunar cycle, when C searches each phase, then its code and time match the core.
    let mut start = 2_451_545.0;
    let mut seen = [false; 4];
    for _ in 0..4 {
        let expected = ricemath_sky::next_moon_quarter(start)?;
        let (code, slot) = match expected.quarter {
            Quarter::New => (0, seen.get_mut(0)),
            Quarter::FirstQuarter => (1, seen.get_mut(1)),
            Quarter::Full => (2, seen.get_mut(2)),
            Quarter::LastQuarter => (3, seen.get_mut(3)),
            _ => {
                return Err(ricemath_sky::Error::NoValue {
                    reason: "unknown quarter",
                });
            }
        };
        if let Some(slot) = slot {
            *slot = true;
        }
        let mut output = RmSkyMoonQuarter {
            quarter: -99,
            jd_tt: f64::NAN,
        };
        // SAFETY: output is a live, aligned writable local, and null detail is allowed.
        let status =
            unsafe { rm_sky_next_moon_quarter(start, &raw mut output, core::ptr::null_mut()) };
        assert_eq!(status, 0);
        assert_eq!(output.quarter, code);
        assert_eq!(output.jd_tt.to_bits(), expected.jd_tt.to_bits());
        start = expected.jd_tt + 1.0;
    }
    assert_eq!(seen, [true; 4]);
    Ok(())
}
