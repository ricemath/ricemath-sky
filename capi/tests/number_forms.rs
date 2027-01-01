//! Number-form boundary failures preserve caller outputs.
use ricemath_sky_capi::{RmRatio, rm_sky_delta_t_i64, rm_sky_delta_t_ratio};

#[test]
fn rounded_integer_and_invalid_denominator_are_refused() {
    let mut out = 17.0;
    // SAFETY: output is writable and detail is null.
    unsafe {
        assert_ne!(rm_sky_delta_t_i64(9_007_199_254_740_993, &mut out, core::ptr::null_mut()), 0);
        assert_eq!(out, 17.0);
        assert_ne!(rm_sky_delta_t_ratio(RmRatio { num: 1, den: 0 }, &mut out, core::ptr::null_mut()), 0);
        assert_eq!(out, 17.0);
    }
}
