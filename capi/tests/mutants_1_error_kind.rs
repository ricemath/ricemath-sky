//! Error kind and kind name checks through the exported C functions.

use core::ffi::{CStr, c_char};
use ricemath_sky_capi::*;

fn name(code: i32) -> String {
    let p: *const c_char = rm_sky_error_kind_name(code);
    // SAFETY: the function returns a static text with a 0 byte at the end.
    unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
}

#[test]
fn kind_is_low_byte_for_every_code() {
    for (code, kind) in [
        (0, 0),
        (1, 1),
        (2, 2),
        (3, 3),
        (4, 4),
        (5, 5),
        (6, 6),
        (255, 255),
        (256, 0),
        (257, 1),
        (1284, 4),
        (0x1234_5606, 6),
        (-1, 255),
    ] {
        assert_eq!(rm_sky_error_kind(code), kind, "code {code}");
    }
}

#[test]
fn kind_name_for_every_kind() {
    let names = [
        (RM_SKY_OK, "ok"),
        (RM_SKY_INVALID_INPUT, "invalid_input"),
        (RM_SKY_NO_VALUE, "no_value"),
        (RM_SKY_NO_CONVERGENCE, "no_convergence"),
        (RM_SKY_NULL_POINTER, "null_pointer"),
        (RM_SKY_PANIC, "panic"),
        (RM_SKY_UNKNOWN_ERROR, "unknown_error"),
    ];
    for (kind, text) in names {
        assert_eq!(name(kind), text);
        assert_eq!(name(kind + 256 * 7), text, "high bits ignored");
    }
    assert_eq!(name(7), "bad_correlation");
    assert_eq!(name(8), "unavailable");
    assert_eq!(name(9), "unknown");
    assert_eq!(name(255), "unknown");
    assert_eq!(name(-1), "unknown");
}

#[test]
fn null_out_reports_kind_and_detail() {
    let mut d = core::mem::MaybeUninit::<RmSkyErrorDetail>::zeroed();
    // SAFETY: out is null (allowed); detail is aligned and writable.
    let code = unsafe { rm_sky_julian_day(2000, 1, 1.0, core::ptr::null_mut(), d.as_mut_ptr()) };
    // SAFETY: the zeroed struct is a valid value for every field.
    let d = unsafe { d.assume_init() };
    assert_eq!(code, d.code);
    assert_eq!(rm_sky_error_kind(code), RM_SKY_NULL_POINTER);
    assert_eq!(name(code), "null_pointer");
}
