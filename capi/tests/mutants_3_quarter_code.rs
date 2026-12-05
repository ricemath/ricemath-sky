//! Regression coverage for the C quarter codes and their core enum mappings.

use ricemath_sky::{MoonQuarter, Quarter};
use ricemath_sky_capi::{RmSkyMoonQuarter, rm_sky_next_moon_quarter};

#[test]
fn every_current_quarter_converts_to_its_documented_code() {
    // Given every current core variant, when converted, then its C code and time are exact.
    for (quarter, code) in [
        (Quarter::New, 0),
        (Quarter::FirstQuarter, 1),
        (Quarter::Full, 2),
        (Quarter::LastQuarter, 3),
    ] {
        for jd_tt in [2_451_545.0_f64, -0.0_f64] {
            let converted = RmSkyMoonQuarter::from(MoonQuarter { quarter, jd_tt });
            assert_eq!(converted.quarter, code);
            assert_eq!(converted.jd_tt.to_bits(), jd_tt.to_bits());
        }
    }
}

#[test]
fn exported_quarter_search_covers_every_current_variant() -> Result<(), ricemath_sky::Error> {
    // Given consecutive phases, when searched through C, then all four codes match the core.
    let mut jd_tt = 2_451_545.0;
    let mut seen = Vec::new();
    for _ in 0..5 {
        let expected = ricemath_sky::next_moon_quarter(jd_tt)?;
        let mut output = RmSkyMoonQuarter {
            quarter: -99,
            jd_tt: f64::NAN,
        };
        // SAFETY: output is a live, aligned, writable local; null detail is permitted.
        let status =
            unsafe { rm_sky_next_moon_quarter(jd_tt, &raw mut output, core::ptr::null_mut()) };
        assert_eq!(status, 0);
        let code = match expected.quarter {
            Quarter::New => Some(0),
            Quarter::FirstQuarter => Some(1),
            Quarter::Full => Some(2),
            Quarter::LastQuarter => Some(3),
            _ => None,
        };
        assert_eq!(Some(output.quarter), code);
        assert_eq!(output.jd_tt.to_bits(), expected.jd_tt.to_bits());
        seen.push(expected.quarter);
        jd_tt = expected.jd_tt + 1.0;
    }
    for quarter in [
        Quarter::New,
        Quarter::FirstQuarter,
        Quarter::Full,
        Quarter::LastQuarter,
    ] {
        assert!(seen.contains(&quarter));
    }
    Ok(())
}
