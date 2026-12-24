//! The extra `_propagate` exports: exact inputs give zero standard deviation and the plain
//! nominal bits; a negative standard deviation is refused with a status of invalid input.

use ricemath_sky_capi::*;

#[test]
fn exact_inputs_keep_nominal_bits_and_zero_std() {
    // Given exact inputs, When refraction_from_apparent_propagate runs, Then std_dev is 0 and
    // the value has the bits of the plain call.
    let v = [0.5_f64, 1010.0, 10.0];
    let s = [0.0_f64; 3];
    let (mut ov, mut os, mut on, mut g) = ([0.0_f64; 1], [1.0_f64; 1], [9_i32; 1], [0.0_f64; 3]);
    // SAFETY: all buffers have the sizes of the contract; detail is null.
    let st = unsafe {
        rm_sky_refraction_from_apparent_propagate(
            v.as_ptr(),
            s.as_ptr(),
            core::ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            g.as_mut_ptr(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(st, 0);
    assert_eq!(os[0], 0.0);
    let plain = ricemath_sky::refraction::refraction_from_apparent(0.5, 1010.0, 10.0).unwrap();
    assert_eq!(ov[0].to_bits(), plain.to_bits());
}

#[test]
fn negative_std_dev_is_refused() {
    // Given a negative standard deviation, When propagation runs, Then the status is not 0.
    let v = [2_460_000.5_f64];
    let s = [-1.0_f64];
    let (mut ov, mut os, mut on) = ([0.0_f64; 2], [0.0_f64; 2], [0_i32; 2]);
    // SAFETY: buffers hold 2 outputs; corr, grad and detail are null.
    let st = unsafe {
        rm_sky_lunar_shadow_radii_propagate(
            v.as_ptr(),
            s.as_ptr(),
            core::ptr::null(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        )
    };
    assert_ne!(st, 0);
}
