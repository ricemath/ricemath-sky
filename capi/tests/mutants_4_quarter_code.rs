//! C detail text boundaries accompanying the equivalent quarter fallback audit.

use core::ffi::{CStr, c_char};
use ricemath_sky::Error;
use ricemath_sky_capi::RmSkyErrorDetail;

fn assert_text<const N: usize>(actual: &[c_char; N], expected: &str) {
    let bytes = actual.map(|value| value.to_ne_bytes()[0]);
    let mut padded = [0; N];
    for (dst, src) in padded.iter_mut().zip(expected.bytes()) {
        *dst = src;
    }
    assert_eq!(bytes, padded);
    assert_eq!(bytes.last(), Some(&0));
}

fn assert_numeric_detail(detail: &RmSkyErrorDetail) {
    assert_eq!(detail.code, 257);
    assert_eq!(detail.set, 0);
    assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
    assert_eq!(detail.expected_value.to_bits(), 0.0_f64.to_bits());
    assert_eq!(detail.found_value.to_bits(), 0.0_f64.to_bits());
    assert_eq!(ricemath_sky_capi::rm_sky_error_kind(detail.code), 1);
    // SAFETY: the exported helper returns a static, nul-terminated name.
    let name = unsafe { CStr::from_ptr(ricemath_sky_capi::rm_sky_error_kind_name(detail.code)) };
    assert_eq!(name, c"invalid_input");
}

#[test]
fn detail_truncation_backs_up_across_a_four_byte_character() {
    // Given text cut inside a four-byte character, when expanded into C detail,
    // then both buffers retain only whole characters and zero-fill the suffix.
    const FIELD_PREFIX: &str = "12345678901234567890123456789";
    const NAME: &str = "12345678901234567890123456789🌑tail";
    const REASON_PREFIX: &str = concat!(
        "1234567890123456789012345",
        "1234567890123456789012345",
        "1234567890123456789012345",
        "1234567890123456789012345",
        "1234567890123456789012345"
    );
    const REASON: &str = concat!(
        "1234567890123456789012345",
        "1234567890123456789012345",
        "1234567890123456789012345",
        "1234567890123456789012345",
        "1234567890123456789012345🌑tail"
    );
    let error = Error::InvalidInput {
        name: NAME,
        reason: REASON,
    };
    let detail = ricemath_sky_capi::fault_of(&error, &[NAME]).detail();
    assert_numeric_detail(&detail);
    assert_text(&detail.field, FIELD_PREFIX);
    assert_text(&detail.reason, REASON_PREFIX);
}

#[test]
fn detail_text_ending_at_capacity_preserves_the_final_character() {
    // Given multibyte text fitting exactly before the final nul, when expanded,
    // then neither buffer loses its final character or its terminator.
    const NAME: &str = "123456789012345678901234567🌑";
    const REASON: &str = concat!(
        "1234567890123456789012345",
        "1234567890123456789012345",
        "1234567890123456789012345",
        "1234567890123456789012345",
        "12345678901234567890123🌑"
    );
    assert_eq!(NAME.len(), 31);
    assert_eq!(REASON.len(), 127);
    let error = Error::InvalidInput {
        name: NAME,
        reason: REASON,
    };
    let detail = ricemath_sky_capi::fault_of(&error, &[NAME]).detail();
    assert_numeric_detail(&detail);
    assert_text(&detail.field, NAME);
    assert_text(&detail.reason, REASON);
}
