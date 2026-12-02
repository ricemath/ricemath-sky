//! Stateless C interface to `ricemath-sky`.
//!
//! Outputs are written only after every pointer is checked and the core succeeds.
//! Returned strings are static.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::{CStr, c_char};

use ricemath_sky::Error;
use ricemath_sky::{CalendarDate, Equatorial, Horizontal, Nutation};

// The core functions return errors and do not panic; a static library is the last Rust
// artifact of a firmware image, so it must hold the handler.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// The call succeeded.
pub const RM_SKY_OK: i32 = 0;
/// An input is not valid (`Error::InvalidInput`).
pub const RM_SKY_INVALID_INPUT: i32 = 1;
/// The inputs are valid but there is no value (`Error::NoValue`).
pub const RM_SKY_NO_VALUE: i32 = 2;
/// An iteration did not converge (`Error::NoConvergence`).
pub const RM_SKY_NO_CONVERGENCE: i32 = 3;
/// A pointer argument is null.
pub const RM_SKY_NULL_POINTER: i32 = 4;
/// The core function panicked.
pub const RM_SKY_PANIC: i32 = 5;
/// An error variant that this version does not know.
pub const RM_SKY_UNKNOWN_ERROR: i32 = 6;

/// Equatorial coordinates.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmSkyEquatorial {
    /// Right ascension, radians.
    pub right_ascension: f64,
    /// Declination, radians.
    pub declination: f64,
}

/// Horizontal coordinates.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmSkyHorizontal {
    /// Azimuth, radians.
    pub azimuth: f64,
    /// Altitude, radians.
    pub altitude: f64,
}

/// Nutation in longitude and obliquity.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmSkyNutationValues {
    /// Nutation in longitude, radians.
    pub longitude: f64,
    /// Nutation in obliquity, radians.
    pub obliquity: f64,
}

/// A calendar date.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmSkyCalendarDateValues {
    /// Year, astronomical numbering.
    pub year: i32,
    /// Month, 1 to 12.
    pub month: u32,
    /// Day with fraction, days.
    pub day: f64,
}

impl From<Equatorial> for RmSkyEquatorial {
    fn from(v: Equatorial) -> Self {
        Self {
            right_ascension: v.right_ascension,
            declination: v.declination,
        }
    }
}

impl From<Horizontal> for RmSkyHorizontal {
    fn from(v: Horizontal) -> Self {
        Self {
            azimuth: v.azimuth,
            altitude: v.altitude,
        }
    }
}

impl From<Nutation> for RmSkyNutationValues {
    fn from(v: Nutation) -> Self {
        Self {
            longitude: v.longitude,
            obliquity: v.obliquity,
        }
    }
}

impl From<CalendarDate> for RmSkyCalendarDateValues {
    fn from(v: CalendarDate) -> Self {
        Self {
            year: v.year,
            month: v.month,
            day: v.day,
        }
    }
}

/// The code of a failed call: the kind, plus `256 * (k + 1)` when the error names the input
/// at position `k` of `inputs`.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => {
            let extra = inputs
                .iter()
                .position(|n| n == name)
                .and_then(|k| i32::try_from(k).ok())
                .map_or(0, |k| 256 * (k + 1));
            RM_SKY_INVALID_INPUT + extra
        }
        Error::NoValue { .. } => RM_SKY_NO_VALUE,
        Error::NoConvergence { .. } => RM_SKY_NO_CONVERGENCE,
        _ => RM_SKY_UNKNOWN_ERROR,
    }
}

/// Checks `out`, runs `f`, writes the converted value once on success, gives the code.
///
/// # Safety
/// `out` must be null or aligned and writable for one `C`.
unsafe fn call<R, C: From<R>>(
    out: *mut C,
    inputs: &[&str],
    f: impl FnOnce() -> Result<R, Error>,
) -> i32 {
    if out.is_null() {
        let n = i32::try_from(inputs.len()).unwrap_or(0);
        return RM_SKY_NULL_POINTER + 256 * (n + 1);
    }
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)) else {
        return RM_SKY_PANIC;
    };
    #[cfg(not(feature = "std"))]
    let result = f();
    match result {
        Ok(v) => {
            // SAFETY: `out` is not null and the caller promises it is aligned and writable.
            unsafe { out.write(C::from(v)) };
            RM_SKY_OK
        }
        Err(e) => error_code(&e, inputs),
    }
}

macro_rules! export {
    ($doc:expr, $name:ident, $path:path, $out:ty, $($arg:ident),*) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` must be null or aligned and writable for one value.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: f64),*, out: *mut $out) -> i32 {
            // SAFETY: the contract of `out` is the one in the `# Safety` section.
            unsafe { call(out, &[$(stringify!($arg)),*], || $path($($arg),*)) }
        }
    };
}

export!(
    "Calendar date of a Julian day number (day in days).",
    rm_sky_calendar_date,
    ricemath_sky::time::calendar_date,
    RmSkyCalendarDateValues,
    jd
);
export!(
    "Delta T for a decimal year, in seconds.",
    rm_sky_delta_t,
    ricemath_sky::time::delta_t,
    f64,
    year
);
export!(
    "Julian day TT from Julian day UT1 and delta T (seconds), in days.",
    rm_sky_tt_from_ut1,
    ricemath_sky::time::tt_from_ut1,
    f64,
    jd_ut1,
    delta_t
);
export!(
    "Julian day UT1 from Julian day TT and delta T (seconds), in days.",
    rm_sky_ut1_from_tt,
    ricemath_sky::time::ut1_from_tt,
    f64,
    jd_tt,
    delta_t
);
export!(
    "Mean obliquity of the ecliptic at a Julian day TT, in radians.",
    rm_sky_mean_obliquity,
    ricemath_sky::frames::mean_obliquity,
    f64,
    jd_tt
);
export!(
    "Nutation at a Julian day TT, in radians.",
    rm_sky_nutation,
    ricemath_sky::frames::nutation,
    RmSkyNutationValues,
    jd_tt
);
export!(
    "Ecliptic to equatorial coordinates, in radians.",
    rm_sky_ecliptic_to_equatorial,
    ricemath_sky::frames::ecliptic_to_equatorial,
    RmSkyEquatorial,
    longitude,
    latitude,
    obliquity
);
export!(
    "Equatorial to horizontal coordinates, in radians.",
    rm_sky_equatorial_to_horizontal,
    ricemath_sky::frames::equatorial_to_horizontal,
    RmSkyHorizontal,
    hour_angle,
    declination,
    latitude
);
export!(
    "Greenwich mean sidereal time at a Julian day UT1, in radians.",
    rm_sky_greenwich_mean_sidereal_time,
    ricemath_sky::frames::greenwich_mean_sidereal_time,
    f64,
    jd_ut1
);
export!(
    "Greenwich apparent sidereal time from Julian days UT1 and TT, in radians.",
    rm_sky_greenwich_apparent_sidereal_time,
    ricemath_sky::frames::greenwich_apparent_sidereal_time,
    f64,
    jd_ut1,
    jd_tt
);
export!(
    "Angular separation of two equatorial positions, in radians.",
    rm_sky_angular_separation,
    ricemath_sky::frames::angular_separation,
    f64,
    ra1,
    dec1,
    ra2,
    dec2
);

/// Julian day number of a calendar date (day with fraction, in days).
///
/// # Safety
/// `out` must be null or aligned and writable for one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_sky_julian_day(year: i32, month: u32, day: f64, out: *mut f64) -> i32 {
    // SAFETY: the contract of `out` is the one in the `# Safety` section.
    unsafe {
        call(out, &["year", "month", "day"], || {
            ricemath_sky::time::julian_day(year, month, day)
        })
    }
}

/// The error kind of a code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sky_error_kind(code: i32) -> i32 {
    code & 255
}

/// The static name of the error kind of a code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sky_error_kind_name(code: i32) -> *const c_char {
    let s: &'static CStr = match code & 255 {
        RM_SKY_OK => c"ok",
        RM_SKY_INVALID_INPUT => c"invalid_input",
        RM_SKY_NO_VALUE => c"no_value",
        RM_SKY_NO_CONVERGENCE => c"no_convergence",
        RM_SKY_NULL_POINTER => c"null_pointer",
        RM_SKY_PANIC => c"panic",
        RM_SKY_UNKNOWN_ERROR => c"unknown_error",
        _ => c"unknown",
    };
    s.as_ptr()
}

const VERSION_LEN: usize = ricemath_sky::VERSION.len() + 1;
static VERSION_BYTES: [u8; VERSION_LEN] = {
    let mut a = [0u8; VERSION_LEN];
    let mut src = ricemath_sky::VERSION.as_bytes();
    let mut dst: &mut [u8] = &mut a;
    while let ([s, src_rest @ ..], Some((d, dst_rest))) = (src, dst.split_first_mut()) {
        *d = *s;
        src = src_rest;
        dst = dst_rest;
    }
    a
};

/// The static version text of the library, with a 0 byte at the end.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sky_version() -> *const c_char {
    VERSION_BYTES.as_ptr().cast()
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};
    use ricemath_sky::{frames, time};

    const MARK: f64 = 123.456;
    const JD0: f64 = 2_451_545.0;
    const JD1: f64 = 2_460_000.5;

    /// Calls an export with a pointer to a local initialised to `$init`; gives (code, value).
    macro_rules! go {
        ($init:expr, $f:ident($($a:expr),*)) => {{
            let mut o = $init;
            let p = &raw mut o;
            // SAFETY: `p` points to a live, aligned local.
            let c = unsafe { $f($($a,)* p) };
            (c, o)
        }};
    }

    /// Calls an export with a null `out`; gives the code.
    macro_rules! null {
        ($f:ident($($a:expr),*)) => {{
            // SAFETY: a null `out` is allowed and checked by the function.
            unsafe { $f($($a,)* core::ptr::null_mut()) }
        }};
    }

    fn same(got: (i32, f64), want: f64) {
        assert_eq!(got.0, 0);
        assert_eq!(got.1.to_bits(), want.to_bits());
    }

    #[test]
    fn scalar_exports_match_core() {
        for jd in [JD0, JD1] {
            same(
                go!(MARK, rm_sky_mean_obliquity(jd)),
                frames::mean_obliquity(jd).unwrap(),
            );
            same(
                go!(MARK, rm_sky_greenwich_mean_sidereal_time(jd)),
                frames::greenwich_mean_sidereal_time(jd).unwrap(),
            );
        }
        for y in [1990.0, 2024.5] {
            same(go!(MARK, rm_sky_delta_t(y)), time::delta_t(y).unwrap());
        }
        same(
            go!(MARK, rm_sky_tt_from_ut1(JD0, 63.8)),
            time::tt_from_ut1(JD0, 63.8).unwrap(),
        );
        same(
            go!(MARK, rm_sky_ut1_from_tt(JD0, 63.8)),
            time::ut1_from_tt(JD0, 63.8).unwrap(),
        );
        same(
            go!(
                MARK,
                rm_sky_greenwich_apparent_sidereal_time(JD1, 2_460_000.500_8)
            ),
            frames::greenwich_apparent_sidereal_time(JD1, 2_460_000.500_8).unwrap(),
        );
        same(
            go!(MARK, rm_sky_angular_separation(0.1, 0.2, 2.0, -0.5)),
            frames::angular_separation(0.1, 0.2, 2.0, -0.5).unwrap(),
        );
        same(
            go!(MARK, rm_sky_julian_day(2000, 1, 1.5)),
            time::julian_day(2000, 1, 1.5).unwrap(),
        );
        same(
            go!(MARK, rm_sky_julian_day(1858, 11, 17.0)),
            time::julian_day(1858, 11, 17.0).unwrap(),
        );
    }

    #[test]
    fn struct_exports_match_core() {
        for jd in [JD0, JD1] {
            let (c, cd) = go!(
                RmSkyCalendarDateValues {
                    year: 0,
                    month: 0,
                    day: 0.0
                },
                rm_sky_calendar_date(jd)
            );
            let w = time::calendar_date(jd).unwrap();
            assert_eq!(c, 0);
            assert_eq!(
                (cd.year, cd.month, cd.day.to_bits()),
                (w.year, w.month, w.day.to_bits())
            );
            let (c, n) = go!(
                RmSkyNutationValues {
                    longitude: 0.0,
                    obliquity: 0.0
                },
                rm_sky_nutation(jd)
            );
            let w = frames::nutation(jd).unwrap();
            assert_eq!(c, 0);
            assert_eq!(n.longitude.to_bits(), w.longitude.to_bits());
            assert_eq!(n.obliquity.to_bits(), w.obliquity.to_bits());
        }
        let (c, e) = go!(
            RmSkyEquatorial {
                right_ascension: 0.0,
                declination: 0.0
            },
            rm_sky_ecliptic_to_equatorial(1.0, 0.1, 0.409)
        );
        let w = frames::ecliptic_to_equatorial(1.0, 0.1, 0.409).unwrap();
        assert_eq!(c, 0);
        assert_eq!(e.right_ascension.to_bits(), w.right_ascension.to_bits());
        assert_eq!(e.declination.to_bits(), w.declination.to_bits());
        let (c, h) = go!(
            RmSkyHorizontal {
                azimuth: 0.0,
                altitude: 0.0
            },
            rm_sky_equatorial_to_horizontal(0.5, 0.2, 0.9)
        );
        let w = frames::equatorial_to_horizontal(0.5, 0.2, 0.9).unwrap();
        assert_eq!(c, 0);
        assert_eq!(h.azimuth.to_bits(), w.azimuth.to_bits());
        assert_eq!(h.altitude.to_bits(), w.altitude.to_bits());
    }

    #[test]
    fn error_codes_and_marker() {
        for (c, v, want) in [
            {
                let (c, v) = go!(MARK, rm_sky_julian_day(2000, 13, 1.0));
                (c, v, 513)
            },
            {
                let (c, v) = go!(MARK, rm_sky_mean_obliquity(f64::NAN));
                (c, v, 257)
            },
            {
                let (c, v) = go!(MARK, rm_sky_angular_separation(0.0, 2.0, 0.0, 0.0));
                (c, v, 513)
            },
        ] {
            assert_eq!(c, want);
            assert_eq!(v.to_bits(), MARK.to_bits());
        }
    }

    #[test]
    fn null_out() {
        assert_eq!(null!(rm_sky_mean_obliquity(0.0)), 516);
        assert_eq!(null!(rm_sky_julian_day(2000, 1, 1.0)), 1028);
        assert_eq!(null!(rm_sky_angular_separation(0.0, 0.0, 0.0, 0.0)), 1284);
    }

    #[test]
    fn error_code_cases() {
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &["x"]), 2);
        assert_eq!(
            error_code(
                &Error::InvalidInput {
                    name: "q",
                    reason: "r"
                },
                &["x"]
            ),
            1
        );
        assert_eq!(error_code(&Error::NoConvergence { reason: "r" }, &[]), 3);
    }

    fn name_of(code: i32) -> &'static str {
        let p = rm_sky_error_kind_name(code);
        // SAFETY: the pointer is a static, 0-terminated C string.
        let s = unsafe { CStr::from_ptr(p) };
        s.to_str().unwrap()
    }

    #[test]
    fn kinds_names_version() {
        assert_eq!(rm_sky_error_kind(513), 1);
        let names = [
            "ok",
            "invalid_input",
            "no_value",
            "no_convergence",
            "null_pointer",
            "panic",
            "unknown_error",
        ];
        for (code, n) in (0..).zip(names) {
            assert_eq!(name_of(code), n);
        }
        assert_eq!(name_of(99), "unknown");
        assert_eq!(name_of(7), "unknown");
        let p = rm_sky_version();
        // SAFETY: the pointer is a static, 0-terminated C string.
        let v = unsafe { CStr::from_ptr(p) };
        assert_eq!(v.to_str().unwrap(), ricemath_sky::VERSION);
    }

    #[test]
    fn layouts() {
        assert_eq!(size_of::<RmSkyEquatorial>(), 16);
        assert_eq!(offset_of!(RmSkyEquatorial, declination), 8);
        assert_eq!(size_of::<RmSkyHorizontal>(), 16);
        assert_eq!(offset_of!(RmSkyHorizontal, altitude), 8);
        assert_eq!(size_of::<RmSkyNutationValues>(), 16);
        assert_eq!(offset_of!(RmSkyNutationValues, obliquity), 8);
        assert_eq!(size_of::<RmSkyCalendarDateValues>(), 16);
        assert_eq!(offset_of!(RmSkyCalendarDateValues, month), 4);
        assert_eq!(offset_of!(RmSkyCalendarDateValues, day), 8);
    }
}
