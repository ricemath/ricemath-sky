//! Plain C ABI WebAssembly adapter. One instance is for one thread; a Rust panic is a trap.
use core::ffi::{CStr, c_char};
use core::mem::MaybeUninit;
use ricemath_sky_capi::*;
use std::cell::RefCell;

/// Invalid dispatch, argument count or integer conversion.
pub const RM_SKY_WASM_BAD_CALL: i32 = 100;
/// Stable function numbers; number 26 is reserved for the host callback.
pub const FUNCTION_NAMES: [&CStr; 27] = [
    c"calendar_date",
    c"delta_t",
    c"tt_from_ut1",
    c"ut1_from_tt",
    c"mean_obliquity",
    c"nutation",
    c"ecliptic_to_equatorial",
    c"equatorial_to_horizontal",
    c"greenwich_mean_sidereal_time",
    c"greenwich_apparent_sidereal_time",
    c"angular_separation",
    c"sun_position",
    c"moon_position",
    c"geocentric_observer",
    c"topocentric_equatorial",
    c"refraction_from_apparent",
    c"refraction_from_true",
    c"phase_angle",
    c"illuminated_fraction",
    c"bright_limb_angle",
    c"moon_illumination",
    c"next_moon_quarter",
    c"sun_rise_set",
    c"moon_rise_set",
    c"twilight",
    c"julian_day",
    c"rise_transit_set",
];
const ZERO_DETAIL: RmSkyErrorDetail = RmSkyErrorDetail {
    code: 0,
    set: 0,
    expected: 0,
    found: 0,
    index: 0,
    expected_value: 0.0,
    found_value: 0.0,
    field: [0; 32],
    reason: [0; 128],
};
fn bad_call(detail: &mut RmSkyErrorDetail, reason: &str) -> i32 {
    *detail = ZERO_DETAIL;
    detail.code = RM_SKY_WASM_BAD_CALL;
    for (dst, byte) in detail.reason.iter_mut().zip(reason.bytes()) {
        *dst = c_char::from_ne_bytes([byte]);
    }
    RM_SKY_WASM_BAD_CALL
}

macro_rules! invoke {
    ($f:ident, $ty:ty, [$($arg:expr),*], $v:ident => [$($value:expr),+], $out:ident, $detail:ident) => {{
        let mut value = MaybeUninit::<$ty>::uninit();
        // SAFETY: output and detail are separate aligned writable locals.
        let code = unsafe { $f($($arg),*, value.as_mut_ptr(), $detail) };
        if code == 0 {
            // SAFETY: a successful C call initializes the entire output value.
            let $v = unsafe { value.assume_init() };
            $out.extend_from_slice(&[$($value),+]);
        }
        code
    }};
}
/// Dispatches C inputs in header order, returning C status and flattened result fields.
/// Bad calls return 100; all failures clear `out` and replace `detail`.
pub fn call(function: u32, args: &[f64], out: &mut Vec<f64>, detail: &mut RmSkyErrorDetail) -> i32 {
    out.clear();
    *detail = ZERO_DETAIL;
    macro_rules! scalar { ($f:ident, $($arg:expr),+) => { invoke!($f, f64, [$($arg),+], v => [v], out, detail) }; }
    macro_rules! fields { ($f:ident, $ty:ty, [$($arg:expr),+], $($field:ident),+) => { invoke!($f, $ty, [$($arg),+], v => [$(f64::from(v.$field)),+], out, detail) }; }
    match (function, args) {
        (0, [a]) => fields!(
            rm_sky_calendar_date,
            RmSkyCalendarDateValues,
            [*a],
            year,
            month,
            day
        ),
        (1, [a]) => scalar!(rm_sky_delta_t, *a),
        (2, [a, b]) => scalar!(rm_sky_tt_from_ut1, *a, *b),
        (3, [a, b]) => scalar!(rm_sky_ut1_from_tt, *a, *b),
        (4, [a]) => scalar!(rm_sky_mean_obliquity, *a),
        (5, [a]) => fields!(
            rm_sky_nutation,
            RmSkyNutationValues,
            [*a],
            longitude,
            obliquity
        ),
        (6, [a, b, c]) => fields!(
            rm_sky_ecliptic_to_equatorial,
            RmSkyEquatorial,
            [*a, *b, *c],
            right_ascension,
            declination
        ),
        (7, [a, b, c]) => fields!(
            rm_sky_equatorial_to_horizontal,
            RmSkyHorizontal,
            [*a, *b, *c],
            azimuth,
            altitude
        ),
        (8, [a]) => scalar!(rm_sky_greenwich_mean_sidereal_time, *a),
        (9, [a, b]) => scalar!(rm_sky_greenwich_apparent_sidereal_time, *a, *b),
        (10, [a, b, c, d]) => scalar!(rm_sky_angular_separation, *a, *b, *c, *d),
        (11, [a]) => fields!(
            rm_sky_sun_position,
            RmSkySunPositionValues,
            [*a],
            true_longitude,
            apparent_longitude,
            distance,
            right_ascension,
            declination
        ),
        (12, [a]) => fields!(
            rm_sky_moon_position,
            RmSkyMoonPositionValues,
            [*a],
            longitude,
            latitude,
            distance,
            parallax,
            apparent_longitude,
            right_ascension,
            declination
        ),
        (13, [a, b]) => fields!(
            rm_sky_geocentric_observer,
            RmSkyObserverPosition,
            [*a, *b],
            rho_sin,
            rho_cos
        ),
        (14, [a, b, c, d, e, f]) => fields!(
            rm_sky_topocentric_equatorial,
            RmSkyEquatorial,
            [*a, *b, *c, *d, *e, *f],
            right_ascension,
            declination
        ),
        (15, [a, b, c]) => scalar!(rm_sky_refraction_from_apparent, *a, *b, *c),
        (16, [a, b, c]) => scalar!(rm_sky_refraction_from_true, *a, *b, *c),
        (17, [a, b, c]) => scalar!(rm_sky_phase_angle, *a, *b, *c),
        (18, [a]) => scalar!(rm_sky_illuminated_fraction, *a),
        (19, [a, b, c, d]) => scalar!(rm_sky_bright_limb_angle, *a, *b, *c, *d),
        (20, [a]) => fields!(
            rm_sky_moon_illumination,
            RmSkyMoonIlluminationValues,
            [*a],
            elongation,
            phase_angle,
            illuminated_fraction
        ),
        (21, [a]) => fields!(
            rm_sky_next_moon_quarter,
            RmSkyMoonQuarter,
            [*a],
            quarter,
            jd_tt
        ),
        (22, [a, b, c, d]) => fields!(
            rm_sky_sun_rise_set,
            RmSkyDayEvents,
            [*a, *b, *c, *d],
            rise,
            transit,
            set,
            has_rise,
            has_transit,
            has_set
        ),
        (23, [a, b, c, d]) => fields!(
            rm_sky_moon_rise_set,
            RmSkyDayEvents,
            [*a, *b, *c, *d],
            rise,
            transit,
            set,
            has_rise,
            has_transit,
            has_set
        ),
        (24, [a, b, c, d, k]) => {
            let Ok(k) = k.to_string().parse::<i32>() else {
                return bad_call(detail, "invalid integer argument");
            };
            fields!(
                rm_sky_twilight,
                RmSkyDayEvents,
                [*a, *b, *c, *d, k],
                rise,
                transit,
                set,
                has_rise,
                has_transit,
                has_set
            )
        }
        (25, [year, month, day]) => {
            let (Ok(year), Ok(month)) = (
                year.to_string().parse::<i32>(),
                month.to_string().parse::<u32>(),
            ) else {
                return bad_call(detail, "invalid integer argument");
            };
            invoke!(rm_sky_julian_day, f64, [year, month, *day], v => [v], out, detail)
        }
        (26, _) => bad_call(detail, "callback not implemented"),
        (27.., _) => bad_call(detail, "unknown function"),
        _ => bad_call(detail, "wrong argument count"),
    }
}
struct State {
    args: Vec<f64>,
    out: Vec<f64>,
    detail: RmSkyErrorDetail,
}
std::thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State { args: Vec::new(), out: Vec::new(), detail: ZERO_DETAIL }) };
}
fn args_ptr(count: u32) -> *mut f64 {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.args.clear();
        s.args.resize(usize::try_from(count).unwrap_or(0), 0.0);
        s.args.as_mut_ptr()
    })
}
fn run(function: u32) -> i32 {
    let args = STATE.with(|s| s.borrow().args.clone());
    let mut out = Vec::new();
    let mut detail = ZERO_DETAIL;
    let code = call(function, &args, &mut out, &mut detail);
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.out = out;
        s.detail = detail;
    });
    code
}
fn address<T>(ptr: *const T) -> u32 {
    u32::try_from(ptr.addr()).unwrap_or(0)
}
fn kind_name(code: i32) -> *const c_char {
    if code == RM_SKY_WASM_BAD_CALL {
        c"bad_call".as_ptr()
    } else {
        rm_sky_error_kind_name(code)
    }
}
macro_rules! exports {
    ($($name:ident($($arg:ident: $ty:ty),*) -> $ret:ty, $doc:literal, $body:expr;)+) => {$(
        #[doc = $doc]
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($arg: $ty),*) -> $ret { $body }
    )+};
}
exports! {
    rm_sky_wasm_args(count: u32) -> u32, "Resets the input list to count zeros and returns its address.", address(args_ptr(count));
    rm_sky_wasm_call(function: u32) -> i32, "Runs a numbered function using the current inputs.", run(function);
    rm_sky_wasm_result_ptr() -> u32, "Returns the last result list address.", STATE.with(|s| address(s.borrow().out.as_ptr()));
    rm_sky_wasm_result_len() -> u32, "Returns the last result count.", STATE.with(|s| u32::try_from(s.borrow().out.len()).unwrap_or(0));
    rm_sky_wasm_detail_ptr() -> u32, "Returns the last 208-byte C error detail address.", STATE.with(|s| address(core::ptr::addr_of!(s.borrow().detail)));
    rm_sky_wasm_function_count() -> u32, "Returns 27, including the reserved callback function.", 27;
    rm_sky_wasm_function_name(function: u32) -> u32, "Returns a static C function name, or zero for an unknown number.", usize::try_from(function).ok().and_then(|n| FUNCTION_NAMES.get(n)).map_or(0, |n| address(n.as_ptr()));
    rm_sky_wasm_kind_name(code: i32) -> u32, "Returns the static C kind name, including bad_call for 100.", address(kind_name(code));
    rm_sky_wasm_version() -> u32, "Returns the static C version string.", address(rm_sky_version());
}

#[cfg(test)]
mod tests {
    use super::*;
    use ricemath_sky as core_sky;

    fn check(number: u32, args: &[f64], expected: &[f64]) {
        let mut out = vec![123.0];
        let mut detail = ZERO_DETAIL;
        assert_eq!(call(number, args, &mut out, &mut detail), 0);
        assert_eq!(
            out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
            expected.iter().map(|x| x.to_bits()).collect::<Vec<_>>()
        );
        assert_eq!(detail, ZERO_DETAIL);
        STATE.with(|s| s.borrow_mut().args = args.to_vec());
        assert_eq!(run(number), 0);
        STATE.with(|s| {
            assert_eq!(
                s.borrow()
                    .out
                    .iter()
                    .map(|x| x.to_bits())
                    .collect::<Vec<_>>(),
                expected.iter().map(|x| x.to_bits()).collect::<Vec<_>>()
            )
        });
    }

    #[test]
    fn all_functions_match_core() -> Result<(), core_sky::Error> {
        let jd = core_sky::julian_day(2024, 6, 21.0)?;
        let delta = core_sky::delta_t(2024.5)?;
        let tt = core_sky::tt_from_ut1(jd, delta)?;
        let latitude = 51.48 * (core::f64::consts::PI / 180.0);
        macro_rules! scalar { ($n:expr, $f:ident, $($a:expr),+) => { check($n, &[$($a),+], &[core_sky::$f($($a),+)?]); }; }
        macro_rules! fields { ($n:expr, $f:ident, [$($a:expr),+], $($field:ident),+) => { let v = core_sky::$f($($a),+)?; check($n, &[$($a),+], &[$(v.$field),+]); }; }
        let date = core_sky::calendar_date(jd)?;
        check(
            0,
            &[jd],
            &[f64::from(date.year), f64::from(date.month), date.day],
        );
        scalar!(1, delta_t, 2024.5);
        scalar!(2, tt_from_ut1, jd, delta);
        scalar!(3, ut1_from_tt, tt, delta);
        scalar!(4, mean_obliquity, tt);
        fields!(5, nutation, [tt], longitude, obliquity);
        fields!(
            6,
            ecliptic_to_equatorial,
            [1.0, 0.1, 0.4],
            right_ascension,
            declination
        );
        fields!(
            7,
            equatorial_to_horizontal,
            [1.0, 0.1, latitude],
            azimuth,
            altitude
        );
        scalar!(8, greenwich_mean_sidereal_time, jd);
        scalar!(9, greenwich_apparent_sidereal_time, jd, tt);
        scalar!(10, angular_separation, 1.0, 0.1, 2.0, 0.2);
        fields!(
            11,
            sun_position,
            [tt],
            true_longitude,
            apparent_longitude,
            distance,
            right_ascension,
            declination
        );
        fields!(
            12,
            moon_position,
            [tt],
            longitude,
            latitude,
            distance,
            parallax,
            apparent_longitude,
            right_ascension,
            declination
        );
        fields!(13, geocentric_observer, [latitude, 0.0], rho_sin, rho_cos);
        fields!(
            14,
            topocentric_equatorial,
            [1.0, 0.1, 384000.0, latitude, 0.0, 2.0],
            right_ascension,
            declination
        );
        scalar!(15, refraction_from_apparent, 0.1, 1010.0, 10.0);
        scalar!(16, refraction_from_true, 0.1, 1010.0, 10.0);
        scalar!(17, phase_angle, 1.0, 149600000.0, 384000.0);
        scalar!(18, illuminated_fraction, 1.0);
        scalar!(19, bright_limb_angle, 1.0, 0.1, 2.0, 0.2);
        fields!(
            20,
            moon_illumination,
            [tt],
            elongation,
            phase_angle,
            illuminated_fraction
        );
        let quarter = core_sky::next_moon_quarter(tt)?;
        let q = match quarter.quarter {
            core_sky::Quarter::New => 0,
            core_sky::Quarter::FirstQuarter => 1,
            core_sky::Quarter::Full => 2,
            core_sky::Quarter::LastQuarter => 3,
            _ => -1,
        };
        check(21, &[tt], &[f64::from(q), quarter.jd_tt]);
        for (n, events) in [
            (22, core_sky::sun_rise_set(jd, delta, latitude, 0.0)?),
            (23, core_sky::moon_rise_set(jd, delta, latitude, 0.0)?),
            (
                24,
                core_sky::twilight(jd, delta, latitude, 0.0, core_sky::Twilight::Astronomical)?,
            ),
        ] {
            let args = if n == 24 {
                vec![jd, delta, latitude, 0.0, 2.0]
            } else {
                vec![jd, delta, latitude, 0.0]
            };
            check(
                n,
                &args,
                &[
                    events.rise.unwrap_or(f64::NAN),
                    events.transit.unwrap_or(f64::NAN),
                    events.set.unwrap_or(f64::NAN),
                    f64::from(events.rise.is_some()),
                    f64::from(events.transit.is_some()),
                    f64::from(events.set.is_some()),
                ],
            );
        }
        check(25, &[2024.0, 6.0, 21.0], &[jd]);
        Ok(())
    }

    #[test]
    fn errors_and_state() {
        for (n, args, code, reason) in [
            (26, vec![], 100, "callback not implemented"),
            (27, vec![], 100, "unknown function"),
            (1, vec![2024.0, 0.0], 100, "wrong argument count"),
            (25, vec![2024.5, 6.0, 21.0], 100, "invalid integer argument"),
            (25, vec![2024.0, 13.0, 1.0], 513, ""),
        ] {
            STATE.with(|s| {
                let mut s = s.borrow_mut();
                s.args = args;
                s.out = vec![1.0];
            });
            assert_eq!(run(n), code);
            STATE.with(|s| {
                let s = s.borrow();
                assert!(s.out.is_empty());
                assert_eq!(s.detail.code, code);
                assert_eq!(
                    text(&s.detail.field),
                    if code == 513 { "month" } else { "" }
                );
                if code == 100 {
                    assert_eq!(text(&s.detail.reason), reason);
                }
            });
        }
        let _ptr = args_ptr(3);
        STATE.with(|s| assert_eq!(s.borrow().args, vec![0.0; 3]));
        assert_eq!(rm_sky_wasm_result_len(), 0);
    }

    fn text(chars: &[c_char]) -> String {
        chars
            .iter()
            .take_while(|c| **c != 0)
            .map(|c| char::from(c.to_ne_bytes()[0]))
            .collect()
    }
    #[test]
    fn names_and_metadata() {
        let mut names: Vec<_> = include_str!("../../capi/include/ricemath_sky.h")
            .lines()
            .filter_map(|l| {
                l.strip_prefix("int32_t rm_sky_")
                    .and_then(|l| l.split('(').next())
            })
            .take(27)
            .collect();
        names.swap(25, 26);
        assert_eq!(
            FUNCTION_NAMES
                .iter()
                .map(|n| n.to_str().unwrap_or(""))
                .collect::<Vec<_>>(),
            names
        );
        assert_eq!(kind_name(100), c"bad_call".as_ptr());
        // SAFETY: the C helpers return static NUL-terminated strings.
        assert_eq!(unsafe { CStr::from_ptr(kind_name(513)) }, c"invalid_input");
        // SAFETY: the C helper returns a static NUL-terminated version string.
        assert_eq!(
            unsafe { CStr::from_ptr(rm_sky_version()) }.to_str(),
            Ok(core_sky::VERSION)
        );
        assert_eq!(rm_sky_wasm_function_count(), 27);
        assert_eq!(rm_sky_wasm_function_name(27), 0);
        assert_eq!(size_of::<RmSkyErrorDetail>(), 208);
        assert_eq!(core::mem::offset_of!(RmSkyErrorDetail, field), 48);
        assert_eq!(core::mem::offset_of!(RmSkyErrorDetail, reason), 80);
    }
}
