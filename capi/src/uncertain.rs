//! The optional uncertainty interface: shared measured types, note codes, and the
//! `_propagate` exports. Plain exports do not use this module.
//!
//! Layout of the arrays: inputs in plain parameter order; `corr` and `out_grad` are row-major
//! (`corr[i * n + j]`, `out_grad[k * n + i]` for output `k`, input `i`). Outputs are written
//! only after the whole call succeeds.

use core::ffi::{CStr, c_char};

use ricemath_sky::Error;
use ricemath_sky::uncertain::{Correlation, Propagated, PropagatedField, UncertainError};

use crate::{Fault, RM_SKY_INVALID_INPUT, RM_SKY_NULL_POINTER, RmSkyErrorDetail, fault_of, finish};

/// A correlation matrix that is not valid.
pub const RM_SKY_BAD_CORRELATION: i32 = 7;
/// The only output, or every output, is unavailable (a jump).
pub const RM_SKY_UNAVAILABLE: i32 = 8;
/// Note kind: an input or a seam is near a limit.
pub const RM_SKY_NOTE_NEAR_LIMIT: i32 = 1;
/// Note kind: the output is unavailable (value and standard deviation are NaN).
pub const RM_SKY_NOTE_UNAVAILABLE: i32 = 2;

/// A value with a standard deviation.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasured {
    /// The value.
    pub value: f64,
    /// The standard deviation.
    pub std_dev: f64,
}
/// A result with a standard deviation and a note.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredOut {
    /// The value.
    pub value: f64,
    /// The standard deviation.
    pub std_dev: f64,
    /// The note: 0, or kind + 256 * (input position + 1).
    pub note: i32,
}
/// A value with a standard deviation, single precision.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredF32 {
    /// The value.
    pub value: f32,
    /// The standard deviation.
    pub std_dev: f32,
}
/// A result with a standard deviation and a note, single precision.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredOutF32 {
    /// The value.
    pub value: f32,
    /// The standard deviation.
    pub std_dev: f32,
    /// The note: 0, or kind + 256 * (input position + 1).
    pub note: i32,
}

/// The static text of a note.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sky_note_text(note: i32) -> *const c_char {
    let s: &'static CStr = if note == 0 {
        c"nothing to report"
    } else {
        match note & 255 {
            RM_SKY_NOTE_NEAR_LIMIT => c"near_limit: an input or a seam is near a limit",
            RM_SKY_NOTE_UNAVAILABLE => c"unavailable: no single slope, value and std_dev are NaN",
            _ => c"unknown note",
        }
    };
    s.as_ptr()
}

/// The result of one call, in double precision, before the buffers are written.
pub(crate) struct Out<const N: usize, const M: usize> {
    v: [f64; M],
    s: [f64; M],
    note: [i32; M],
    g: [[f64; N]; M],
}

fn pos_code(kind: i32, names: &[&str], name: &str) -> i32 {
    names
        .iter()
        .position(|n| *n == name)
        .and_then(|k| i32::try_from(k).ok())
        .map_or(kind, |k| kind + 256 * (k + 1))
}

fn bad_std(i: usize) -> Fault {
    Fault {
        code: RM_SKY_INVALID_INPUT + 256 * (i32::try_from(i).unwrap_or(0) + 1),
        field: "std_dev",
        reason: "std_dev is negative, infinite or NaN",
    }
}

/// Wraps a one-output result as an array of one field.
pub(crate) fn one<const N: usize>(
    r: Result<Propagated<f64, N>, UncertainError>,
) -> Result<[PropagatedField<N>; 1], UncertainError> {
    r.map(|p| [Ok(p)])
}

/// Runs the core call and builds the result. No buffer is touched here.
pub(crate) fn compute<const N: usize, const M: usize>(
    names: &[&'static str; N],
    x: [f64; N],
    u: [f64; N],
    corr: Option<Correlation<N>>,
    f: impl FnOnce(
        [f64; N],
        [f64; N],
        Option<&Correlation<N>>,
    ) -> Result<[PropagatedField<N>; M], UncertainError>,
) -> Result<Out<N, M>, Fault> {
    if let Some(i) = u.iter().position(|s| !(s.is_finite() && *s >= 0.0)) {
        return Err(bad_std(i));
    }
    let run = || f(x, u, corr.as_ref());
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(run)) else {
        return Err(Fault {
            code: crate::RM_SKY_PANIC,
            field: "",
            reason: "the library had an internal error",
        });
    };
    #[cfg(not(feature = "std"))]
    let result = run();
    let fields = match result {
        Ok(a) => a,
        Err(UncertainError::BadStdDev { input }) => {
            let i = names.iter().position(|n| *n == input).unwrap_or(0);
            return Err(bad_std(i));
        }
        Err(UncertainError::BadCorrelation { reason }) => {
            return Err(Fault {
                code: RM_SKY_BAD_CORRELATION,
                field: "corr",
                reason,
            });
        }
        Err(UncertainError::Unavailable(a)) => {
            return Err(Fault {
                code: RM_SKY_UNAVAILABLE,
                field: "",
                reason: a.reason,
            });
        }
        Err(UncertainError::Plain(e)) => return Err(fault_of(&e, names)),
        Err(_) => {
            return Err(fault_of(
                &Error::NoValue {
                    reason: "unknown uncertain error",
                },
                names,
            ));
        }
    };
    let mut o = Out {
        v: [f64::NAN; M],
        s: [f64::NAN; M],
        note: [0; M],
        g: [[f64::NAN; N]; M],
    };
    let slots =
        o.v.iter_mut()
            .zip(o.s.iter_mut())
            .zip(o.note.iter_mut())
            .zip(o.g.iter_mut());
    for (fld, (((v, sd), note), g)) in fields.iter().zip(slots) {
        match fld {
            Ok(p) => {
                *v = p.output.value;
                *sd = p.output.std_dev;
                *g = p.gradient;
                if let Some(w) = p.output.warning {
                    *note = pos_code(RM_SKY_NOTE_NEAR_LIMIT, names, w.input);
                }
            }
            Err(a) => {
                let name = a
                    .reason
                    .strip_prefix("no single slope with respect to ")
                    .unwrap_or("");
                *note = pos_code(RM_SKY_NOTE_UNAVAILABLE, names, name);
            }
        }
    }
    Ok(o)
}

fn null_fault(field: &'static str) -> Fault {
    Fault {
        code: RM_SKY_NULL_POINTER,
        field,
        reason: "the pointer is null",
    }
}

/// Conversion from the double result to the precision of the call.
pub(crate) trait FromF64 {
    fn from_f64(v: f64) -> Self;
}
impl FromF64 for f64 {
    fn from_f64(v: f64) -> Self {
        v
    }
}
impl FromF64 for f32 {
    fn from_f64(v: f64) -> Self {
        narrow(v)
    }
}

/// Rounds a double to the nearest single (ties to even) with integer arithmetic only.
fn narrow(v: f64) -> f32 {
    let b = v.to_bits();
    let sign = u32::try_from(b >> 63).unwrap_or(0) << 31;
    let e = i64::try_from((b >> 52) & 0x7ff).unwrap_or(0);
    let m = b & ((1_u64 << 52) - 1);
    if e == 0x7ff {
        return f32::from_bits(sign | if m == 0 { 0x7f80_0000 } else { 0x7fc0_0000 });
    }
    if e == 0 {
        return f32::from_bits(sign);
    }
    let target = e - 896;
    let drop = if target >= 1 { 29 } else { 30 - target };
    let Ok(shift) = u32::try_from(drop) else {
        return f32::from_bits(sign);
    };
    if shift > 54 {
        return f32::from_bits(sign);
    }
    let sig = m | (1_u64 << 52);
    let mut q = sig >> shift;
    let rem = sig & ((1_u64 << shift) - 1);
    let half = 1_u64 << (shift - 1);
    if rem > half || (rem == half && q & 1 == 1) {
        q += 1;
    }
    let base = if target >= 1 {
        u64::try_from(target - 1).unwrap_or(0) << 23
    } else {
        0
    };
    let bits = u32::try_from(base + q)
        .unwrap_or(0x7f80_0000)
        .min(0x7f80_0000);
    f32::from_bits(sign | bits)
}

/// The output pointers of a call.
#[derive(Clone, Copy)]
pub(crate) struct Buffers<T> {
    pub(crate) value: *mut T,
    pub(crate) std_dev: *mut T,
    pub(crate) note: *mut i32,
    pub(crate) grad: *mut T,
}

/// Reads the inputs, checks the required pointers, runs, writes.
///
/// # Safety
/// Each non-null pointer is valid and aligned for `N`, `N * N` (corr) or `M` / `M * N`
/// (outputs) elements; buffers do not overlap.
pub(crate) unsafe fn run<T: Copy + Into<f64> + FromF64, const N: usize, const M: usize>(
    names: &[&'static str; N],
    value: *const T,
    std_dev: *const T,
    corr: *const T,
    bufs: Buffers<T>,
    detail: *mut RmSkyErrorDetail,
    f: impl FnOnce(
        [f64; N],
        [f64; N],
        Option<&Correlation<N>>,
    ) -> Result<[PropagatedField<N>; M], UncertainError>,
) -> i32 {
    let Buffers {
        value: out_value,
        std_dev: out_std_dev,
        note: out_note,
        grad: out_grad,
    } = bufs;
    let r = (|| {
        for (p, name) in [
            (value.is_null(), "value"),
            (std_dev.is_null(), "std_dev"),
            (out_value.is_null(), "out_value"),
            (out_std_dev.is_null(), "out_std_dev"),
            (out_note.is_null(), "out_note"),
        ] {
            if p {
                return Err(null_fault(name));
            }
        }
        // SAFETY: `value` and `std_dev` are not null and hold `N` elements.
        let xs = unsafe { core::slice::from_raw_parts(value, N) };
        // SAFETY: as above.
        let us = unsafe { core::slice::from_raw_parts(std_dev, N) };
        let mut x = [0.0; N];
        let mut u = [0.0; N];
        for ((d, e), (a, b)) in x.iter_mut().zip(u.iter_mut()).zip(xs.iter().zip(us)) {
            *d = (*a).into();
            *e = (*b).into();
        }
        let c = if corr.is_null() {
            None
        } else {
            // SAFETY: `corr` is not null and holds `N * N` elements.
            let cs = unsafe { core::slice::from_raw_parts(corr, N * N) };
            let mut c = [[0.0; N]; N];
            for (row, src) in c.iter_mut().zip(cs.chunks(N)) {
                for (e, v) in row.iter_mut().zip(src) {
                    *e = (*v).into();
                }
            }
            Some(c)
        };
        let o = compute::<N, M>(names, x, u, c, f)?;
        // SAFETY: the output buffers hold `M` elements.
        let ov = unsafe { core::slice::from_raw_parts_mut(out_value, M) };
        // SAFETY: as above.
        let os = unsafe { core::slice::from_raw_parts_mut(out_std_dev, M) };
        // SAFETY: as above.
        let on = unsafe { core::slice::from_raw_parts_mut(out_note, M) };
        for (d, v) in ov.iter_mut().zip(o.v) {
            *d = T::from_f64(v);
        }
        for (d, v) in os.iter_mut().zip(o.s) {
            *d = T::from_f64(v);
        }
        for (d, v) in on.iter_mut().zip(o.note) {
            *d = v;
        }
        if !out_grad.is_null() {
            // SAFETY: `out_grad` is not null and holds `M * N` elements.
            let og = unsafe { core::slice::from_raw_parts_mut(out_grad, M * N) };
            for (row, src) in og.chunks_mut(N).zip(o.g) {
                for (d, v) in row.iter_mut().zip(src) {
                    *d = T::from_f64(v);
                }
            }
        }
        Ok(())
    })();
    finish(r, detail)
}

macro_rules! propagate {
    ($doc:literal, $n64:ident, $n32:ident, [$($pre:ident: $pty:ty),*], $names:expr, $n:literal, $m:literal,
     |$x:ident, $u:ident, $c:ident| $call:expr) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `value` and `std_dev` hold the inputs; `corr` is null or row-major; `out_*` hold
        /// the outputs; `out_grad` is null or row-major (output, input). `detail` is null or
        /// writable. Buffers do not overlap. Outputs are written only on status 0.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $n64($($pre: $pty,)* value: *const f64, std_dev: *const f64,
            corr: *const f64, out_value: *mut f64, out_std_dev: *mut f64, out_note: *mut i32,
            out_grad: *mut f64, detail: *mut RmSkyErrorDetail) -> i32 {
            // SAFETY: the contract is the `# Safety` section above.
            unsafe {
                run::<f64, $n, $m>(&$names, value, std_dev, corr,
                    Buffers { value: out_value, std_dev: out_std_dev, note: out_note, grad: out_grad }, detail, |$x, $u, $c| $call)
            }
        }
        #[doc = $doc]
        ///
        /// Single precision: the inputs are widened, the result is rounded.
        ///
        /// # Safety
        /// As the double precision form, with `float` buffers.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $n32($($pre: $pty,)* value: *const f32, std_dev: *const f32,
            corr: *const f32, out_value: *mut f32, out_std_dev: *mut f32, out_note: *mut i32,
            out_grad: *mut f32, detail: *mut RmSkyErrorDetail) -> i32 {
            // SAFETY: the contract is the `# Safety` section above.
            unsafe {
                run::<f32, $n, $m>(&$names, value, std_dev, corr,
                    Buffers { value: out_value, std_dev: out_std_dev, note: out_note, grad: out_grad }, detail, |$x, $u, $c| $call)
            }
        }
    };
}

propagate! { "Julian day with an uncertain day.", rm_sky_julian_day_propagate, rm_sky_julian_day_propagate_f32,
[year: i32, month: u32], ["day"], 1, 1,
|x, u, c| one(ricemath_sky::time::julian_day_propagate(year, month, x, u, c)) }
propagate! { "Sun position with an uncertain TT Julian day.", rm_sky_sun_position_propagate, rm_sky_sun_position_propagate_f32,
[], ["jd_tt"], 1, 5, |x, u, c| ricemath_sky::sun::sun_position_propagate(x, u, c) }
propagate! { "Moon illumination with an uncertain TT Julian day.", rm_sky_moon_illumination_propagate, rm_sky_moon_illumination_propagate_f32,
[], ["jd_tt"], 1, 3, |x, u, c| ricemath_sky::phases::moon_illumination_propagate(x, u, c) }
propagate! { "Illuminated fraction with an uncertain phase angle.", rm_sky_illuminated_fraction_propagate, rm_sky_illuminated_fraction_propagate_f32,
[], ["phase_angle"], 1, 1, |x, u, c| one(ricemath_sky::illumination::illuminated_fraction_propagate(x, u, c)) }
propagate! { "Angular separation with uncertain positions.", rm_sky_angular_separation_propagate, rm_sky_angular_separation_propagate_f32,
[], ["ra1", "dec1", "ra2", "dec2"], 4, 1, |x, u, c| one(ricemath_sky::frames::angular_separation_propagate(x, u, c)) }
propagate! { "Delta T with an uncertain decimal year.", rm_sky_delta_t_propagate, rm_sky_delta_t_propagate_f32,
[], ["year"], 1, 1, |x, u, c| one(ricemath_sky::time::delta_t_propagate(x, u, c)) }
propagate! { "Mean obliquity with uncertain inputs.", rm_sky_mean_obliquity_propagate, rm_sky_mean_obliquity_propagate_f32,
[], ["jd_tt"], 1, 1, |x, u, c| one(ricemath_sky::frames::mean_obliquity_propagate(x, u, c)) }
propagate! { "Nutation with uncertain inputs.", rm_sky_nutation_propagate, rm_sky_nutation_propagate_f32,
[], ["jd_tt"], 1, 2, |x, u, c| ricemath_sky::frames::nutation_propagate(x, u, c) }
propagate! { "Ecliptic to equatorial with uncertain inputs.", rm_sky_ecliptic_to_equatorial_propagate, rm_sky_ecliptic_to_equatorial_propagate_f32,
[], ["longitude", "latitude", "obliquity"], 3, 2, |x, u, c| ricemath_sky::frames::ecliptic_to_equatorial_propagate(x, u, c) }
propagate! { "Equatorial to ecliptic with uncertain inputs.", rm_sky_equatorial_to_ecliptic_propagate, rm_sky_equatorial_to_ecliptic_propagate_f32,
[], ["right_ascension", "declination", "obliquity"], 3, 2, |x, u, c| ricemath_sky::frames::equatorial_to_ecliptic_propagate(x, u, c) }
propagate! { "Equatorial to horizontal with uncertain inputs.", rm_sky_equatorial_to_horizontal_propagate, rm_sky_equatorial_to_horizontal_propagate_f32,
[], ["hour_angle", "declination", "latitude"], 3, 2, |x, u, c| ricemath_sky::frames::equatorial_to_horizontal_propagate(x, u, c) }
propagate! { "Horizontal to equatorial with uncertain inputs.", rm_sky_horizontal_to_equatorial_propagate, rm_sky_horizontal_to_equatorial_propagate_f32,
[], ["azimuth", "altitude", "latitude"], 3, 2, |x, u, c| ricemath_sky::frames::horizontal_to_equatorial_propagate(x, u, c) }
propagate! { "Parallactic angle with uncertain inputs.", rm_sky_parallactic_angle_propagate, rm_sky_parallactic_angle_propagate_f32,
[], ["hour_angle", "declination", "latitude"], 3, 1, |x, u, c| one(ricemath_sky::frames::parallactic_angle_propagate(x, u, c)) }
propagate! { "Greenwich mean sidereal time with uncertain inputs.", rm_sky_greenwich_mean_sidereal_time_propagate, rm_sky_greenwich_mean_sidereal_time_propagate_f32,
[], ["jd_ut1"], 1, 1, |x, u, c| one(ricemath_sky::frames::greenwich_mean_sidereal_time_propagate(x, u, c)) }
propagate! { "Greenwich apparent sidereal time with uncertain inputs.", rm_sky_greenwich_apparent_sidereal_time_propagate, rm_sky_greenwich_apparent_sidereal_time_propagate_f32,
[], ["jd_ut1", "jd_tt"], 2, 1, |x, u, c| one(ricemath_sky::frames::greenwich_apparent_sidereal_time_propagate(x, u, c)) }
propagate! { "Precess equatorial with uncertain inputs.", rm_sky_precess_equatorial_propagate, rm_sky_precess_equatorial_propagate_f32,
[], ["right_ascension", "declination", "jd_tt_from", "jd_tt_to"], 4, 2, |x, u, c| ricemath_sky::frames::precess_equatorial_propagate(x, u, c) }
propagate! { "Equatorial to galactic with uncertain inputs.", rm_sky_equatorial_to_galactic_propagate, rm_sky_equatorial_to_galactic_propagate_f32,
[], ["right_ascension", "declination"], 2, 2, |x, u, c| ricemath_sky::frames::equatorial_to_galactic_propagate(x, u, c) }
propagate! { "Galactic to equatorial with uncertain inputs.", rm_sky_galactic_to_equatorial_propagate, rm_sky_galactic_to_equatorial_propagate_f32,
[], ["longitude", "latitude"], 2, 2, |x, u, c| ricemath_sky::frames::galactic_to_equatorial_propagate(x, u, c) }
propagate! { "Phase angle with uncertain inputs.", rm_sky_phase_angle_propagate, rm_sky_phase_angle_propagate_f32,
[], ["elongation", "sun_distance_km", "moon_distance_km"], 3, 1, |x, u, c| one(ricemath_sky::illumination::phase_angle_propagate(x, u, c)) }
propagate! { "Bright limb angle with uncertain inputs.", rm_sky_bright_limb_angle_propagate, rm_sky_bright_limb_angle_propagate_f32,
[], ["sun_right_ascension", "sun_declination", "moon_right_ascension", "moon_declination"], 4, 1, |x, u, c| one(ricemath_sky::illumination::bright_limb_angle_propagate(x, u, c)) }
propagate! { "Moon topocentric with uncertain inputs.", rm_sky_moon_topocentric_propagate, rm_sky_moon_topocentric_propagate_f32,
[], ["jd_ut1", "delta_t", "latitude", "longitude", "height_m"], 5, 2, |x, u, c| ricemath_sky::moon::moon_topocentric_propagate(x, u, c) }
propagate! { "Moon horizontal with uncertain inputs.", rm_sky_moon_horizontal_propagate, rm_sky_moon_horizontal_propagate_f32,
[], ["jd_ut1", "delta_t", "latitude", "longitude", "height_m"], 5, 2, |x, u, c| ricemath_sky::moon::moon_horizontal_propagate(x, u, c) }
propagate! { "Geocentric observer with uncertain inputs.", rm_sky_geocentric_observer_propagate, rm_sky_geocentric_observer_propagate_f32,
[], ["latitude", "height_m"], 2, 2, |x, u, c| ricemath_sky::parallax::geocentric_observer_propagate(x, u, c) }
propagate! { "Topocentric equatorial with uncertain inputs.", rm_sky_topocentric_equatorial_propagate, rm_sky_topocentric_equatorial_propagate_f32,
[], ["right_ascension", "declination", "distance_km", "latitude", "height_m", "local_sidereal_time"], 6, 2, |x, u, c| ricemath_sky::parallax::topocentric_equatorial_propagate(x, u, c) }
propagate! { "Refraction from apparent with uncertain inputs.", rm_sky_refraction_from_apparent_propagate, rm_sky_refraction_from_apparent_propagate_f32,
[], ["altitude", "pressure_hpa", "temperature_c"], 3, 1, |x, u, c| one(ricemath_sky::refraction::refraction_from_apparent_propagate(x, u, c)) }
propagate! { "Refraction from true with uncertain inputs.", rm_sky_refraction_from_true_propagate, rm_sky_refraction_from_true_propagate_f32,
[], ["altitude", "pressure_hpa", "temperature_c"], 3, 1, |x, u, c| one(ricemath_sky::refraction::refraction_from_true_propagate(x, u, c)) }
propagate! { "Equation of time with uncertain inputs.", rm_sky_equation_of_time_propagate, rm_sky_equation_of_time_propagate_f32,
[], ["jd_tt"], 1, 1, |x, u, c| one(ricemath_sky::sun::equation_of_time_propagate(x, u, c)) }
propagate! { "Sun hour angle with uncertain inputs.", rm_sky_sun_hour_angle_propagate, rm_sky_sun_hour_angle_propagate_f32,
[], ["jd_ut1", "delta_t", "longitude"], 3, 1, |x, u, c| one(ricemath_sky::sun::sun_hour_angle_propagate(x, u, c)) }
propagate! { "Sun horizontal with uncertain inputs.", rm_sky_sun_horizontal_propagate, rm_sky_sun_horizontal_propagate_f32,
[], ["jd_ut1", "delta_t", "latitude", "longitude"], 4, 2, |x, u, c| ricemath_sky::sun::sun_horizontal_propagate(x, u, c) }
propagate! { "Tt from ut1 with uncertain inputs.", rm_sky_tt_from_ut1_propagate, rm_sky_tt_from_ut1_propagate_f32,
[], ["jd_ut1", "delta_t"], 2, 1, |x, u, c| one(ricemath_sky::time::tt_from_ut1_propagate(x, u, c)) }
propagate! { "Ut1 from tt with uncertain inputs.", rm_sky_ut1_from_tt_propagate, rm_sky_ut1_from_tt_propagate_f32,
[], ["jd_tt", "delta_t"], 2, 1, |x, u, c| one(ricemath_sky::time::ut1_from_tt_propagate(x, u, c)) }
propagate! { "Jd from unix with uncertain inputs.", rm_sky_jd_from_unix_propagate, rm_sky_jd_from_unix_propagate_f32,
[], ["seconds"], 1, 1, |x, u, c| one(ricemath_sky::time::jd_from_unix_propagate(x, u, c)) }
propagate! { "Unix from jd with uncertain inputs.", rm_sky_unix_from_jd_propagate, rm_sky_unix_from_jd_propagate_f32,
[], ["jd"], 1, 1, |x, u, c| one(ricemath_sky::time::unix_from_jd_propagate(x, u, c)) }
propagate! { "Moon position with an uncertain TT Julian day.", rm_sky_moon_position_propagate, rm_sky_moon_position_propagate_f32,
[], ["jd_tt"], 1, 7, |x, u, c| ricemath_sky::moon::moon_position_propagate(x, u, c) }
propagate! { "Lunar shadow radii with an uncertain TT Julian day.", rm_sky_lunar_shadow_radii_propagate, rm_sky_lunar_shadow_radii_propagate_f32,
[], ["jd_tt"], 1, 2, |x, u, c| ricemath_sky::phases::lunar_shadow_radii_propagate(x, u, c) }
propagate! { "Event time of `next_moon_quarter` with an uncertain start day.", rm_sky_next_moon_quarter_propagate, rm_sky_next_moon_quarter_propagate_f32,
[], ["jd_tt"], 1, 1, |x, u, c| one(ricemath_sky::phases::next_moon_quarter_propagate(x, u, c)) }
propagate! { "Event time of `next_moon_apsis` with an uncertain start day.", rm_sky_next_moon_apsis_propagate, rm_sky_next_moon_apsis_propagate_f32,
[], ["jd_tt"], 1, 1, |x, u, c| one(ricemath_sky::phases::next_moon_apsis_propagate(x, u, c)) }
propagate! { "Event time of `next_moon_node` with an uncertain start day.", rm_sky_next_moon_node_propagate, rm_sky_next_moon_node_propagate_f32,
[], ["jd_tt"], 1, 1, |x, u, c| one(ricemath_sky::phases::next_moon_node_propagate(x, u, c)) }
propagate! { "Event time of `next_lunar_eclipse` with an uncertain start day.", rm_sky_next_lunar_eclipse_propagate, rm_sky_next_lunar_eclipse_propagate_f32,
[], ["jd_tt"], 1, 1, |x, u, c| one(ricemath_sky::phases::next_lunar_eclipse_propagate(x, u, c)) }
propagate! { "Event time of `next_solar_eclipse` with an uncertain start day.", rm_sky_next_solar_eclipse_propagate, rm_sky_next_solar_eclipse_propagate_f32,
[], ["jd_tt"], 1, 1, |x, u, c| one(ricemath_sky::phases::next_solar_eclipse_propagate(x, u, c)) }
propagate! { "Next solar longitude with uncertain start day and longitude.", rm_sky_next_solar_longitude_propagate, rm_sky_next_solar_longitude_propagate_f32,
[], ["jd_tt", "longitude"], 2, 1, |x, u, c| one(ricemath_sky::sun_events::next_solar_longitude_propagate(x, u, c)) }
propagate! { "Next apsis of a two-body orbit with uncertain elements.", rm_sky_next_apsis_kepler_propagate, rm_sky_next_apsis_kepler_propagate_f32,
[apsis: i32], ["jd_tt", "epoch_jd_tt", "mean_anomaly", "mean_motion", "semi_major_axis", "eccentricity"], 6, 2, |x, u, c| ricemath_sky::planet_events::next_apsis_kepler_propagate(crate::apsis_of(apsis).map_err(UncertainError::Plain)?, x, u, c) }

/// One measured output, as the C struct `rm_measured_out` (or the single-precision form).
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct MOut<T> {
    value: T,
    std_dev: T,
    note: i32,
}

/// The measured call: checks the output pointer, runs, then writes every output at once.
///
/// # Safety
/// `out` is null or valid and aligned for `M` elements; `detail` is null or writable.
pub(crate) unsafe fn run_u<T: Copy + Into<f64> + FromF64, const N: usize, const M: usize>(
    names: &[&'static str; N],
    x: [T; N],
    u: [T; N],
    out: *mut MOut<T>,
    detail: *mut RmSkyErrorDetail,
    f: impl FnOnce([f64; N], [f64; N]) -> Result<[PropagatedField<N>; M], UncertainError>,
) -> i32 {
    let r = (|| {
        if out.is_null() {
            return Err(null_fault("out"));
        }
        let o = compute::<N, M>(
            names,
            x.map(Into::into),
            u.map(Into::into),
            None,
            |a, b, _| f(a, b),
        )?;
        // SAFETY: `out` is not null and holds `M` elements.
        let dst = unsafe { core::slice::from_raw_parts_mut(out, M) };
        let src = o.v.iter().zip(o.s.iter()).zip(o.note.iter());
        for (d, ((v, s), note)) in dst.iter_mut().zip(src) {
            *d = MOut {
                value: T::from_f64(*v),
                std_dev: T::from_f64(*s),
                note: *note,
            };
        }
        Ok(())
    })();
    finish(r, detail)
}
