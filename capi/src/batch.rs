//! Caller-owned batch arrays; the scalar core defines arithmetic and errors.
use crate::{
    Fault, RM_SKY_DETAIL_EXPECTED, RM_SKY_DETAIL_FOUND, RM_SKY_DETAIL_INDEX, RM_SKY_INVALID_INPUT,
    RM_SKY_NULL_POINTER, RmSkyErrorDetail, fault_of, finish,
};
use ricemath_sky::batch::{self, BatchError};

fn validate(
    inputs: &[(*const f64, usize, &'static str)],
    out: *mut f64,
    out_len: usize,
) -> Result<(), Fault> {
    for (position, &(pointer, len, name)) in inputs.iter().enumerate() {
        if len > 0 && pointer.is_null() {
            return Err(Fault {
                code: RM_SKY_NULL_POINTER + 256 * (i32::try_from(2 * position).unwrap_or(0) + 1),
                field: name,
                reason: "the pointer is null",
            });
        }
    }
    if out_len > 0 && out.is_null() {
        return Err(Fault {
            code: RM_SKY_NULL_POINTER + 256 * (i32::try_from(2 * inputs.len()).unwrap_or(0) + 1),
            field: "out",
            reason: "the pointer is null",
        });
    }
    Ok(())
}

fn complete(result: Result<(), BatchError>, names: &[&str], detail: *mut RmSkyErrorDetail) -> i32 {
    let value = match result {
        Ok(()) => return finish(Ok(()), detail),
        Err(BatchError::Length {
            name,
            expected,
            found,
        }) => {
            let position = names.iter().position(|&n| n == name).unwrap_or(0);
            let mut value = Fault {
                code: RM_SKY_INVALID_INPUT
                    + 256 * (i32::try_from(2 * position + 1).unwrap_or(0) + 1),
                field: name,
                reason: "input and output lengths differ",
            }
            .detail();
            value.set = RM_SKY_DETAIL_EXPECTED | RM_SKY_DETAIL_FOUND;
            value.expected = u64::try_from(expected).unwrap_or(u64::MAX);
            value.found = u64::try_from(found).unwrap_or(u64::MAX);
            value
        }
        Err(BatchError::Element { index, error }) => {
            let mut value = fault_of(&error, names).detail();
            // Scalar positions count inputs; C positions also count each length.
            let position = value.code / 256;
            if position > 0 {
                value.code = value.code % 256 + 256 * (2 * position - 1);
            }
            value.set = RM_SKY_DETAIL_INDEX;
            value.index = u64::try_from(index).unwrap_or(u64::MAX);
            value
        }
    };
    let code = value.code;
    if !detail.is_null() {
        // SAFETY: the boundary requires an aligned, separate writable detail.
        unsafe { detail.write(value) };
    }
    code
}

unsafe fn input<'a>(pointer: *const f64, len: usize) -> &'a [f64] {
    if len == 0 {
        return &[];
    }
    // SAFETY: the caller guarantees alignment, readable storage and valid slice size.
    unsafe { core::slice::from_raw_parts(pointer, len) }
}

unsafe fn output<'a>(pointer: *mut f64, len: usize) -> &'a mut [f64] {
    if len == 0 {
        return &mut [];
    }
    // SAFETY: the caller guarantees alignment, exclusive storage and valid slice size.
    unsafe { core::slice::from_raw_parts_mut(pointer, len) }
}

/// Table form of `ricemath_sky::mean_obliquity`; fills every row, returning the first error.
///
/// # Safety
/// Nonempty inputs must be aligned and readable for their declared lengths.
/// Output must be aligned and writable, with no overlap with any input.
/// All slice sizes must fit `isize`. Null arrays are allowed only at length zero.
/// Detail must be null or separate, aligned and writable for one struct.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sky_mean_obliquity_batch(
    jd_tt: *const f64,
    jd_tt_len: usize,
    out: *mut f64,
    out_len: usize,
    detail: *mut RmSkyErrorDetail,
) -> i32 {
    if let Err(fault) = validate(&[(jd_tt, jd_tt_len, "jd_tt")], out, out_len) {
        return finish(Err(fault), detail);
    }
    if jd_tt_len != out_len {
        return complete(
            Err(BatchError::Length {
                name: "jd_tt",
                expected: out_len,
                found: jd_tt_len,
            }),
            &["jd_tt"],
            detail,
        );
    }
    // SAFETY: validated nonnull when nonempty; remaining requirements are the boundary contract.
    let jd_tt = unsafe { input(jd_tt, jd_tt_len) };
    // SAFETY: validated nonnull when nonempty; the caller guarantees exclusive writable storage.
    let out = unsafe { output(out, out_len) };
    complete(batch::mean_obliquity_batch(jd_tt, out), &["jd_tt"], detail)
}

/// Table form of `ricemath_sky::greenwich_mean_sidereal_time`; fills every row, returning the first error.
///
/// # Safety
/// Nonempty inputs must be aligned and readable for their declared lengths.
/// Output must be aligned and writable, with no overlap with any input.
/// All slice sizes must fit `isize`. Null arrays are allowed only at length zero.
/// Detail must be null or separate, aligned and writable for one struct.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sky_greenwich_mean_sidereal_time_batch(
    jd_ut1: *const f64,
    jd_ut1_len: usize,
    out: *mut f64,
    out_len: usize,
    detail: *mut RmSkyErrorDetail,
) -> i32 {
    if let Err(fault) = validate(&[(jd_ut1, jd_ut1_len, "jd_ut1")], out, out_len) {
        return finish(Err(fault), detail);
    }
    if jd_ut1_len != out_len {
        return complete(
            Err(BatchError::Length {
                name: "jd_ut1",
                expected: out_len,
                found: jd_ut1_len,
            }),
            &["jd_ut1"],
            detail,
        );
    }
    // SAFETY: validated nonnull when nonempty; remaining requirements are the boundary contract.
    let jd_ut1 = unsafe { input(jd_ut1, jd_ut1_len) };
    // SAFETY: validated nonnull when nonempty; the caller guarantees exclusive writable storage.
    let out = unsafe { output(out, out_len) };
    complete(
        batch::greenwich_mean_sidereal_time_batch(jd_ut1, out),
        &["jd_ut1"],
        detail,
    )
}

/// Table form of `ricemath_sky::illuminated_fraction`; fills every row, returning the first error.
///
/// # Safety
/// Nonempty inputs must be aligned and readable for their declared lengths.
/// Output must be aligned and writable, with no overlap with any input.
/// All slice sizes must fit `isize`. Null arrays are allowed only at length zero.
/// Detail must be null or separate, aligned and writable for one struct.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sky_illuminated_fraction_batch(
    phase_angle: *const f64,
    phase_angle_len: usize,
    out: *mut f64,
    out_len: usize,
    detail: *mut RmSkyErrorDetail,
) -> i32 {
    if let Err(fault) = validate(
        &[(phase_angle, phase_angle_len, "phase_angle")],
        out,
        out_len,
    ) {
        return finish(Err(fault), detail);
    }
    if phase_angle_len != out_len {
        return complete(
            Err(BatchError::Length {
                name: "phase_angle",
                expected: out_len,
                found: phase_angle_len,
            }),
            &["phase_angle"],
            detail,
        );
    }
    // SAFETY: validated nonnull when nonempty; remaining requirements are the boundary contract.
    let phase_angle = unsafe { input(phase_angle, phase_angle_len) };
    // SAFETY: validated nonnull when nonempty; the caller guarantees exclusive writable storage.
    let out = unsafe { output(out, out_len) };
    complete(
        batch::illuminated_fraction_batch(phase_angle, out),
        &["phase_angle"],
        detail,
    )
}

/// Table form of `ricemath_sky::tt_from_ut1`; fills every row, returning the first error.
///
/// # Safety
/// Nonempty inputs must be aligned and readable for their declared lengths.
/// Output must be aligned and writable, with no overlap with any input.
/// All slice sizes must fit `isize`. Null arrays are allowed only at length zero.
/// Detail must be null or separate, aligned and writable for one struct.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sky_tt_from_ut1_batch(
    jd_ut1: *const f64,
    jd_ut1_len: usize,
    delta_t: *const f64,
    delta_t_len: usize,
    out: *mut f64,
    out_len: usize,
    detail: *mut RmSkyErrorDetail,
) -> i32 {
    if let Err(fault) = validate(
        &[
            (jd_ut1, jd_ut1_len, "jd_ut1"),
            (delta_t, delta_t_len, "delta_t"),
        ],
        out,
        out_len,
    ) {
        return finish(Err(fault), detail);
    }
    if jd_ut1_len != out_len {
        return complete(
            Err(BatchError::Length {
                name: "jd_ut1",
                expected: out_len,
                found: jd_ut1_len,
            }),
            &["jd_ut1", "delta_t"],
            detail,
        );
    }
    if delta_t_len != out_len {
        return complete(
            Err(BatchError::Length {
                name: "delta_t",
                expected: out_len,
                found: delta_t_len,
            }),
            &["jd_ut1", "delta_t"],
            detail,
        );
    }
    // SAFETY: validated nonnull when nonempty; remaining requirements are the boundary contract.
    let jd_ut1 = unsafe { input(jd_ut1, jd_ut1_len) };
    // SAFETY: validated nonnull when nonempty; remaining requirements are the boundary contract.
    let delta_t = unsafe { input(delta_t, delta_t_len) };
    // SAFETY: validated nonnull when nonempty; the caller guarantees exclusive writable storage.
    let out = unsafe { output(out, out_len) };
    complete(
        batch::tt_from_ut1_batch(jd_ut1, delta_t, out),
        &["jd_ut1", "delta_t"],
        detail,
    )
}

/// Table form of `ricemath_sky::ut1_from_tt`; fills every row, returning the first error.
///
/// # Safety
/// Nonempty inputs must be aligned and readable for their declared lengths.
/// Output must be aligned and writable, with no overlap with any input.
/// All slice sizes must fit `isize`. Null arrays are allowed only at length zero.
/// Detail must be null or separate, aligned and writable for one struct.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sky_ut1_from_tt_batch(
    jd_tt: *const f64,
    jd_tt_len: usize,
    delta_t: *const f64,
    delta_t_len: usize,
    out: *mut f64,
    out_len: usize,
    detail: *mut RmSkyErrorDetail,
) -> i32 {
    if let Err(fault) = validate(
        &[
            (jd_tt, jd_tt_len, "jd_tt"),
            (delta_t, delta_t_len, "delta_t"),
        ],
        out,
        out_len,
    ) {
        return finish(Err(fault), detail);
    }
    if jd_tt_len != out_len {
        return complete(
            Err(BatchError::Length {
                name: "jd_tt",
                expected: out_len,
                found: jd_tt_len,
            }),
            &["jd_tt", "delta_t"],
            detail,
        );
    }
    if delta_t_len != out_len {
        return complete(
            Err(BatchError::Length {
                name: "delta_t",
                expected: out_len,
                found: delta_t_len,
            }),
            &["jd_tt", "delta_t"],
            detail,
        );
    }
    // SAFETY: validated nonnull when nonempty; remaining requirements are the boundary contract.
    let jd_tt = unsafe { input(jd_tt, jd_tt_len) };
    // SAFETY: validated nonnull when nonempty; remaining requirements are the boundary contract.
    let delta_t = unsafe { input(delta_t, delta_t_len) };
    // SAFETY: validated nonnull when nonempty; the caller guarantees exclusive writable storage.
    let out = unsafe { output(out, out_len) };
    complete(
        batch::ut1_from_tt_batch(jd_tt, delta_t, out),
        &["jd_tt", "delta_t"],
        detail,
    )
}
