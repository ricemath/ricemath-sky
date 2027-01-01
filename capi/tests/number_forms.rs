//! Number-form boundary failures preserve caller outputs.
use ricemath_sky_capi::{
    RmRatio, rm_sky_delta_t_i64, rm_sky_delta_t_ratio, rm_sky_jd_from_unix_f32,
    rm_sky_tt_from_ut1_i64, rm_sky_tt_from_ut1_ratio,
};

#[test]
fn rounded_integer_and_invalid_denominator_are_refused() {
    let mut out = 17.0;
    // SAFETY: output is writable and detail is null.
    let code =
        unsafe { rm_sky_delta_t_i64(9_007_199_254_740_993, &raw mut out, core::ptr::null_mut()) };
    assert_eq!(code, 257);
    assert_eq!(out, 17.0);
    // SAFETY: output is writable and detail is null.
    let code = unsafe {
        rm_sky_delta_t_ratio(
            RmRatio { num: 1, den: 0 },
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 257);
    assert_eq!(out, 17.0);
    // SAFETY: output is writable and detail is null.
    let code = unsafe {
        rm_sky_delta_t_ratio(
            RmRatio {
                num: 9_007_199_254_740_993,
                den: 1,
            },
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 257);
}

#[test]
fn exact_integer_and_ratio_results_fit_the_c_struct_or_fail() {
    let mut out = RmRatio { num: 0, den: 1 };
    // SAFETY: output is writable and detail is null.
    let code = unsafe {
        rm_sky_tt_from_ut1_i64(
            9_007_199_254_740_993,
            0,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!(out.num, 9_007_199_254_740_993);
    assert_eq!(out.den, 1);
    // SAFETY: output is writable and detail is null.
    let code = unsafe {
        rm_sky_tt_from_ut1_ratio(
            RmRatio {
                num: i64::MAX,
                den: 1,
            },
            RmRatio { num: 86400, den: 1 },
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 2);
    assert_eq!(out.num, 9_007_199_254_740_993);
}

#[test]
fn input_above_single_precision_range_is_an_error() {
    let mut out = 17.0;
    // SAFETY: output is writable and detail is null.
    let code =
        unsafe { rm_sky_jd_from_unix_f32(f32::INFINITY, &raw mut out, core::ptr::null_mut()) };
    assert_ne!(code, 0);
    assert_eq!(out, 17.0);
}
