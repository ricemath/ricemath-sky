//! Plain C ABI WebAssembly adapter. One instance is for one thread; a Rust panic is a trap.
mod uncertain;
use core::cell::RefCell;
use core::ffi::{CStr, c_char, c_void};
use core::mem::MaybeUninit;
use ricemath_sky_capi::{self as capi, RmSkyErrorDetail};
#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn rm_sky_host(handle: u32, jd_tt: f64, state: *mut f64) -> i32;
}
#[cfg(not(target_arch = "wasm32"))]
type HostStandIn = fn(u32, f64, &mut [f64; 3]) -> i32;
#[cfg(not(target_arch = "wasm32"))]
std::thread_local! {
    static HOST: core::cell::Cell<Option<HostStandIn>> = const { core::cell::Cell::new(None) };
}
/// Sets this thread's native host callback; `None` makes host calls return 1.
#[cfg(not(target_arch = "wasm32"))]
pub fn set_host_stand_in(f: Option<HostStandIn>) {
    HOST.with(|host| host.set(f));
}
fn host_call(handle: u32, jd_tt: f64, state: &mut [f64; 3]) -> i32 {
    #[cfg(target_arch = "wasm32")]
    // SAFETY: state is writable for three f64 values for the duration of the host call.
    unsafe {
        rm_sky_host(handle, jd_tt, state.as_mut_ptr())
    }
    #[cfg(not(target_arch = "wasm32"))]
    HOST.with(|host| host.get())
        .map_or(1, |f| f(handle, jd_tt, state))
}
unsafe extern "C" fn body(ctx: *mut c_void, jd_tt: f64, out: *mut capi::RmSkyBodyState) -> i32 {
    let Ok(handle) = u32::try_from(ctx.addr()) else {
        return 1;
    };
    let mut state = [f64::NAN; 3];
    let code = host_call(handle, jd_tt, &mut state);
    if code == 0 {
        // SAFETY: the C caller supplies a separate aligned writable body state.
        unsafe {
            out.write(capi::RmSkyBodyState {
                right_ascension: state[0],
                declination: state[1],
                standard_altitude: state[2],
            });
        }
    }
    code
}
/// Invalid dispatch, argument count or integer conversion.
pub const RM_SKY_WASM_BAD_CALL: i32 = 100;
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
        let code = unsafe { capi::$f($($arg),*, value.as_mut_ptr(), $detail) };
        if code == 0 {
            // SAFETY: a successful C call initializes the entire output value.
            let $v = unsafe { value.assume_init() };
            $out.extend_from_slice(&[$($value),+]);
        }
        code
    }};
}
// Keep the legacy entries and their three special handlers before all additions.
macro_rules! handlers {
    (legacy { $($ot:expr, $on:ident [$($oa:ident),+] -> $oty:ty, $ov:ident => [$($oe:expr),+];)+ }
     appended { $($nt:expr, $nn:ident [$($na:ident),+] -> $nty:ty, $nv:ident => [$($ne:expr),+];)+ }) => {
        $(handlers!(@one $on [$($oa),+] -> $oty, $ov => [$($oe),+]);)+
        $(handlers!(@one $nn [$($na),+] -> $nty, $nv => [$($ne),+]);)+
        /// Stable dispatch names: 56 numeric functions and the host callback at number 26.
        pub const FUNCTION_NAMES: [&CStr; 57] = [$($ot,)+ c"twilight", c"julian_day", c"rise_transit_set", $($nt,)+ c"day_of_year", c"gregorian_easter", c"equinox_solstice", c"lunar_shadow_radii", c"next_apsis_kepler", c"next_apsis_search", c"planet_transit_search", c"constellation_at", c"constellation_at_b1875", c"local_solar_eclipse", c"sun_times"];
        type Handler = fn(&[f64], &mut Vec<f64>, &mut RmSkyErrorDetail) -> i32;
        const HANDLERS: [Handler; 57] = [$($on,)+ twilight, julian_day, rise_transit_set, $($nn,)+ day_of_year, gregorian_easter, equinox_solstice, lunar_shadow_radii, next_apsis_kepler, next_apsis_search, planet_transit_search, constellation_at, constellation_at_b1875, local_solar_eclipse, sun_times];
    };
    (@one $name:ident [$($arg:ident),+] -> $ty:ty, $v:ident => [$($value:expr),+]) => {
        fn $name(args: &[f64], out: &mut Vec<f64>, detail: &mut RmSkyErrorDetail) -> i32 {
            let [$($arg),+] = args else { return bad_call(detail, "wrong argument count"); };
            invoke!($name, $ty, [$(*$arg),+], $v => [$($value),+], out, detail)
        }
    };
}
handlers! {
legacy {
    c"calendar_date", rm_sky_calendar_date [a] -> capi::RmSkyCalendarDateValues, v => [f64::from(v.year), f64::from(v.month), v.day];
    c"delta_t", rm_sky_delta_t [a] -> f64, v => [v];
    c"tt_from_ut1", rm_sky_tt_from_ut1 [a, b] -> f64, v => [v];
    c"ut1_from_tt", rm_sky_ut1_from_tt [a, b] -> f64, v => [v];
    c"mean_obliquity", rm_sky_mean_obliquity [a] -> f64, v => [v];
    c"nutation", rm_sky_nutation [a] -> capi::RmSkyNutationValues, v => [v.longitude, v.obliquity];
    c"ecliptic_to_equatorial", rm_sky_ecliptic_to_equatorial [a, b, c] -> capi::RmSkyEquatorial, v => [v.right_ascension, v.declination];
    c"equatorial_to_horizontal", rm_sky_equatorial_to_horizontal [a, b, c] -> capi::RmSkyHorizontal, v => [v.azimuth, v.altitude];
    c"greenwich_mean_sidereal_time", rm_sky_greenwich_mean_sidereal_time [a] -> f64, v => [v];
    c"greenwich_apparent_sidereal_time", rm_sky_greenwich_apparent_sidereal_time [a, b] -> f64, v => [v];
    c"angular_separation", rm_sky_angular_separation [a, b, c, d] -> f64, v => [v];
    c"sun_position", rm_sky_sun_position [a] -> capi::RmSkySunPositionValues, v => [v.true_longitude, v.apparent_longitude, v.distance, v.right_ascension, v.declination];
    c"moon_position", rm_sky_moon_position [a] -> capi::RmSkyMoonPositionValues, v => [v.longitude, v.latitude, v.distance, v.parallax, v.apparent_longitude, v.right_ascension, v.declination];
    c"geocentric_observer", rm_sky_geocentric_observer [a, b] -> capi::RmSkyObserverPosition, v => [v.rho_sin, v.rho_cos];
    c"topocentric_equatorial", rm_sky_topocentric_equatorial [a, b, c, d, e, f] -> capi::RmSkyEquatorial, v => [v.right_ascension, v.declination];
    c"refraction_from_apparent", rm_sky_refraction_from_apparent [a, b, c] -> f64, v => [v];
    c"refraction_from_true", rm_sky_refraction_from_true [a, b, c] -> f64, v => [v];
    c"phase_angle", rm_sky_phase_angle [a, b, c] -> f64, v => [v];
    c"illuminated_fraction", rm_sky_illuminated_fraction [a] -> f64, v => [v];
    c"bright_limb_angle", rm_sky_bright_limb_angle [a, b, c, d] -> f64, v => [v];
    c"moon_illumination", rm_sky_moon_illumination [a] -> capi::RmSkyMoonIlluminationValues, v => [v.elongation, v.phase_angle, v.illuminated_fraction];
    c"next_moon_quarter", rm_sky_next_moon_quarter [a] -> capi::RmSkyMoonQuarter, v => [f64::from(v.quarter), v.jd_tt];
    c"sun_rise_set", rm_sky_sun_rise_set [a, b, c, d] -> capi::RmSkyDayEvents, v => [v.rise, v.transit, v.set, f64::from(v.has_rise), f64::from(v.has_transit), f64::from(v.has_set)];
    c"moon_rise_set", rm_sky_moon_rise_set [a, b, c, d] -> capi::RmSkyDayEvents, v => [v.rise, v.transit, v.set, f64::from(v.has_rise), f64::from(v.has_transit), f64::from(v.has_set)];
}
appended {
    c"equatorial_to_ecliptic", rm_sky_equatorial_to_ecliptic [ra, dec, obliquity] -> capi::RmSkyEcliptic, v => [v.longitude, v.latitude];
    c"horizontal_to_equatorial", rm_sky_horizontal_to_equatorial [azimuth, altitude, latitude] -> capi::RmSkyHourAngleDeclination, v => [v.hour_angle, v.declination];
    c"parallactic_angle", rm_sky_parallactic_angle [hour_angle, declination, latitude] -> f64, v => [v];
    c"precess_equatorial", rm_sky_precess_equatorial [ra, dec, from, to] -> capi::RmSkyEquatorial, v => [v.right_ascension, v.declination];
    c"equatorial_to_galactic", rm_sky_equatorial_to_galactic [ra, dec] -> capi::RmSkyGalactic, v => [v.longitude, v.latitude];
    c"galactic_to_equatorial", rm_sky_galactic_to_equatorial [longitude, latitude] -> capi::RmSkyEquatorial, v => [v.right_ascension, v.declination];
    c"day_of_week", rm_sky_day_of_week [jd] -> u32, v => [f64::from(v)];
    c"jd_from_unix", rm_sky_jd_from_unix [seconds] -> f64, v => [v];
    c"unix_from_jd", rm_sky_unix_from_jd [jd] -> f64, v => [v];
    c"equation_of_time", rm_sky_equation_of_time [jd_tt] -> f64, v => [v];
    c"sun_hour_angle", rm_sky_sun_hour_angle [jd_ut1, delta_t, longitude] -> f64, v => [v];
    c"sun_horizontal", rm_sky_sun_horizontal [jd_ut1, delta_t, latitude, longitude] -> capi::RmSkyHorizontal, v => [v.azimuth, v.altitude];
    c"moon_topocentric", rm_sky_moon_topocentric [jd_ut1, delta_t, latitude, longitude, height_m] -> capi::RmSkyEquatorial, v => [v.right_ascension, v.declination];
    c"moon_horizontal", rm_sky_moon_horizontal [jd_ut1, delta_t, latitude, longitude, height_m] -> capi::RmSkyHorizontal, v => [v.azimuth, v.altitude];
    c"next_moon_apsis", rm_sky_next_moon_apsis [jd_tt] -> capi::RmSkyMoonApsis, v => [f64::from(v.perigee), v.jd_tt, v.distance];
    c"next_moon_node", rm_sky_next_moon_node [jd_tt] -> capi::RmSkyMoonNode, v => [f64::from(v.ascending), v.jd_tt];
    c"next_lunar_eclipse", rm_sky_next_lunar_eclipse [jd_tt] -> capi::RmSkyLunarEclipse, v => [f64::from(v.kind), v.jd_tt, v.separation, v.umbral_magnitude, v.penumbral_magnitude];
    c"next_solar_eclipse", rm_sky_next_solar_eclipse [jd_tt] -> capi::RmSkySolarEclipse, v => [f64::from(v.kind), v.jd_tt, v.axis_distance];
    c"next_solar_longitude", rm_sky_next_solar_longitude [jd_tt, longitude] -> f64, v => [v];
}
}
fn local_solar_eclipse(args: &[f64], out: &mut Vec<f64>, detail: &mut RmSkyErrorDetail) -> i32 {
    let [jd, delta_t, latitude, longitude, height_m] = args else {
        return bad_call(detail, "wrong argument count");
    };
    invoke!(rm_sky_local_solar_eclipse, capi::RmSkyLocalEclipse, [*jd, *delta_t, *latitude, *longitude, *height_m], v => [f64::from(v.has_eclipse), f64::from(v.has_second_contact), f64::from(v.has_third_contact), f64::from(v.kind), v.maximum_jd_tt, v.maximum_sun_altitude, v.magnitude, v.moon_sun_ratio, v.first_contact_jd_tt, v.first_contact_sun_altitude, v.second_contact_jd_tt, v.second_contact_sun_altitude, v.third_contact_jd_tt, v.third_contact_sun_altitude, v.fourth_contact_jd_tt, v.fourth_contact_sun_altitude], out, detail)
}
// Integer inputs share the legacy exact decimal conversion, without lossy casts.
macro_rules! integer_handler {
    ($name:ident, $c:ident, $ret:ty, [$($arg:ident: $ty:ty),+]) => {
        fn $name(args: &[f64], out: &mut Vec<f64>, detail: &mut RmSkyErrorDetail) -> i32 {
            let [$($arg),+] = args else { return bad_call(detail, "wrong argument count"); };
            let ($(Ok($arg)),+) = ($($arg.to_string().parse::<$ty>()),+) else {
                return bad_call(detail, "invalid integer argument");
            };
            invoke!($c, $ret, [$($arg),+], v => [f64::from(v)], out, detail)
        }
    };
}
integer_handler!(day_of_year, rm_sky_day_of_year, u32, [year: i32, month: u32, day: u32]);
integer_handler!(equinox_solstice, rm_sky_equinox_solstice, f64, [year: i32, k: u32]);
fn gregorian_easter(args: &[f64], out: &mut Vec<f64>, detail: &mut RmSkyErrorDetail) -> i32 {
    let [year] = args else {
        return bad_call(detail, "wrong argument count");
    };
    let Ok(year) = year.to_string().parse::<i32>() else {
        return bad_call(detail, "invalid integer argument");
    };
    let (mut month, mut day) = (0, 0);
    // SAFETY: outputs and detail are separate aligned writable locals.
    let code = unsafe { capi::rm_sky_gregorian_easter(year, &raw mut month, &raw mut day, detail) };
    if code == 0 {
        out.extend_from_slice(&[f64::from(month), f64::from(day)]);
    }
    code
}
fn handle_ctx(handle: f64) -> Option<*mut c_void> {
    let handle = handle.to_string().parse::<u32>().ok()?;
    Some(core::ptr::without_provenance_mut::<c_void>(
        usize::try_from(handle).ok()?,
    ))
}
unsafe extern "C" fn distance_body(ctx: *mut c_void, jd_tt: f64, out: *mut f64) -> i32 {
    let Ok(handle) = u32::try_from(ctx.addr()) else {
        return 1;
    };
    let mut state = [f64::NAN; 3];
    let code = host_call(handle, jd_tt, &mut state);
    if code == 0 {
        // SAFETY: the C caller supplies a writable double.
        unsafe { out.write(state[0]) };
    }
    code
}
fn position_body(ctx: *mut c_void, jd_tt: f64, out: *mut capi::RmSkySkyPosition, step: u32) -> i32 {
    let Some(handle) = u32::try_from(ctx.addr())
        .ok()
        .and_then(|h| h.checked_add(step))
    else {
        return 1;
    };
    let mut state = [f64::NAN; 3];
    let code = host_call(handle, jd_tt, &mut state);
    if code == 0 {
        // SAFETY: the C caller supplies a separate aligned writable state.
        unsafe {
            out.write(capi::RmSkySkyPosition {
                right_ascension: state[0],
                declination: state[1],
                distance: state[2],
            });
        }
    }
    code
}
unsafe extern "C" fn sun_body(
    ctx: *mut c_void,
    jd_tt: f64,
    out: *mut capi::RmSkySkyPosition,
) -> i32 {
    position_body(ctx, jd_tt, out, 0)
}
unsafe extern "C" fn planet_body(
    ctx: *mut c_void,
    jd_tt: f64,
    out: *mut capi::RmSkySkyPosition,
) -> i32 {
    position_body(ctx, jd_tt, out, 1)
}
fn next_apsis_kepler(args: &[f64], out: &mut Vec<f64>, detail: &mut RmSkyErrorDetail) -> i32 {
    let [jd_tt, apsis, epoch, anomaly, motion, axis, ecc] = args else {
        return bad_call(detail, "wrong argument count");
    };
    let Ok(apsis) = apsis.to_string().parse::<i32>() else {
        return bad_call(detail, "invalid integer argument");
    };
    invoke!(rm_sky_next_apsis_kepler, capi::RmSkyApsisEvent, [*jd_tt, apsis, *epoch, *anomaly, *motion, *axis, *ecc], v => [v.jd_tt, v.distance], out, detail)
}
fn next_apsis_search(args: &[f64], out: &mut Vec<f64>, detail: &mut RmSkyErrorDetail) -> i32 {
    let [jd_tt, apsis, step, handle] = args else {
        return bad_call(detail, "wrong argument count");
    };
    let (Ok(apsis), Some(ctx)) = (apsis.to_string().parse::<i32>(), handle_ctx(*handle)) else {
        return bad_call(detail, "invalid integer argument");
    };
    invoke!(rm_sky_next_apsis_search, capi::RmSkyApsisEvent, [*jd_tt, apsis, *step, Some(distance_body), ctx], v => [v.jd_tt, v.distance], out, detail)
}
/// The Sun callback has the given handle and the planet callback the next one.
fn planet_transit_search(args: &[f64], out: &mut Vec<f64>, detail: &mut RmSkyErrorDetail) -> i32 {
    let [start, end, sun_km, planet_km, handle] = args else {
        return bad_call(detail, "wrong argument count");
    };
    let Some(ctx) = handle_ctx(*handle) else {
        return bad_call(detail, "invalid integer argument");
    };
    invoke!(rm_sky_planet_transit_search, capi::RmSkyTransit, [*start, *end, *sun_km, *planet_km, Some(sun_body), Some(planet_body), ctx], v => [f64::from(v.has_transit), f64::from(v.has_interior), v.exterior_ingress, v.interior_ingress, v.greatest, v.interior_egress, v.exterior_egress, v.min_separation], out, detail)
}
/// A label of three bytes travels as one number: `b0 * 65536 + b1 * 256 + b2`.
fn pack_label(label: [u8; 3]) -> f64 {
    f64::from(u32::from(label[0]) << 16 | u32::from(label[1]) << 8 | u32::from(label[2]))
}
fn unpack_label(value: f64) -> Option<[u8; 3]> {
    let n = value
        .to_string()
        .parse::<u32>()
        .ok()
        .filter(|n| *n < 1 << 24)?;
    let [_, a, b, c] = n.to_be_bytes();
    Some([a, b, c])
}
/// Rows follow the fixed inputs, four numbers each: `ra_low`, `ra_high`, `dec_low`, packed label.
fn read_rows(rows: &[f64]) -> Option<Vec<capi::RmSkyConstellationBoundary>> {
    if rows.len() % 4 != 0 {
        return None;
    }
    rows.chunks_exact(4)
        .map(|r| {
            let [ra_low, ra_high, dec_low, label] = *r else {
                return None;
            };
            Some(capi::RmSkyConstellationBoundary {
                ra_low,
                ra_high,
                dec_low,
                abbreviation: unpack_label(label)?,
            })
        })
        .collect()
}
fn rows_after(
    args: &[f64],
    n: usize,
    detail: &mut RmSkyErrorDetail,
) -> Result<Vec<capi::RmSkyConstellationBoundary>, i32> {
    let Some(rest) = args.get(n..) else {
        return Err(bad_call(detail, "wrong argument count"));
    };
    read_rows(rest).ok_or_else(|| bad_call(detail, "invalid boundary rows"))
}
fn constellation_at(args: &[f64], out: &mut Vec<f64>, detail: &mut RmSkyErrorDetail) -> i32 {
    let rows = match rows_after(args, 3, detail) {
        Ok(r) => r,
        Err(c) => return c,
    };
    let [ra, dec, jd_tt, ..] = args else {
        return bad_call(detail, "wrong argument count");
    };
    invoke!(rm_sky_constellation_at, capi::RmSkyConstellation, [*ra, *dec, *jd_tt, rows.as_ptr(), rows.len()], v => [f64::from(v.has_match), if v.has_match == 0 { 0.0 } else { pack_label(v.abbreviation) }], out, detail)
}
fn constellation_at_b1875(args: &[f64], out: &mut Vec<f64>, detail: &mut RmSkyErrorDetail) -> i32 {
    let rows = match rows_after(args, 2, detail) {
        Ok(r) => r,
        Err(c) => return c,
    };
    let [ra, dec, ..] = args else {
        return bad_call(detail, "wrong argument count");
    };
    invoke!(rm_sky_constellation_at_b1875, capi::RmSkyConstellation, [*ra, *dec, rows.as_ptr(), rows.len()], v => [f64::from(v.has_match), if v.has_match == 0 { 0.0 } else { pack_label(v.abbreviation) }], out, detail)
}
fn lunar_shadow_radii(args: &[f64], out: &mut Vec<f64>, detail: &mut RmSkyErrorDetail) -> i32 {
    let [jd_tt] = args else {
        return bad_call(detail, "wrong argument count");
    };
    let (mut umbra, mut penumbra) = (0.0, 0.0);
    // SAFETY: outputs and detail are separate aligned writable locals.
    let code = unsafe {
        capi::rm_sky_lunar_shadow_radii(*jd_tt, &raw mut umbra, &raw mut penumbra, detail)
    };
    if code == 0 {
        out.extend_from_slice(&[umbra, penumbra]);
    }
    code
}

fn twilight(args: &[f64], out: &mut Vec<f64>, detail: &mut RmSkyErrorDetail) -> i32 {
    let [a, b, c, d, k] = args else {
        return bad_call(detail, "wrong argument count");
    };
    let Ok(k) = k.to_string().parse::<i32>() else {
        return bad_call(detail, "invalid integer argument");
    };
    invoke!(rm_sky_twilight, capi::RmSkyDayEvents, [*a, *b, *c, *d, k], v => [v.rise, v.transit, v.set, f64::from(v.has_rise), f64::from(v.has_transit), f64::from(v.has_set)], out, detail)
}
fn julian_day(args: &[f64], out: &mut Vec<f64>, detail: &mut RmSkyErrorDetail) -> i32 {
    let [year, month, day] = args else {
        return bad_call(detail, "wrong argument count");
    };
    let (Ok(year), Ok(month)) = (
        year.to_string().parse::<i32>(),
        month.to_string().parse::<u32>(),
    ) else {
        return bad_call(detail, "invalid integer argument");
    };
    invoke!(rm_sky_julian_day, f64, [year, month, *day], v => [v], out, detail)
}
fn rise_transit_set(args: &[f64], out: &mut Vec<f64>, detail: &mut RmSkyErrorDetail) -> i32 {
    let [a, b, c, d, handle] = args else {
        return bad_call(detail, "wrong argument count");
    };
    let Ok(handle) = handle.to_string().parse::<u32>() else {
        return bad_call(detail, "invalid integer argument");
    };
    let Ok(handle) = usize::try_from(handle) else {
        return bad_call(detail, "invalid integer argument");
    };
    let ctx = core::ptr::without_provenance_mut::<c_void>(handle);
    invoke!(rm_sky_rise_transit_set, capi::RmSkyDayEvents, [*a, *b, *c, *d, Some(body), ctx], v => [v.rise, v.transit, v.set, f64::from(v.has_rise), f64::from(v.has_transit), f64::from(v.has_set)], out, detail)
}
fn sun_times(args: &[f64], out: &mut Vec<f64>, detail: &mut RmSkyErrorDetail) -> i32 {
    let [year, month, day, offset, latitude, longitude] = args else {
        return bad_call(detail, "wrong argument count");
    };
    let (Ok(year), Ok(month), Ok(day)) = (
        year.to_string().parse::<i32>(),
        month.to_string().parse::<i32>(),
        day.to_string().parse::<i32>(),
    ) else {
        return bad_call(detail, "invalid integer argument");
    };
    invoke!(rm_sky_sun_times, capi::RmSkySunTimesValues, [year, month, day, *offset, *latitude, *longitude], v => [v.sunrise, v.noon, v.sunset, v.civil_dawn, v.civil_dusk, v.nautical_dawn, v.nautical_dusk, v.astronomical_dawn, v.astronomical_dusk, f64::from(v.has_sunrise), f64::from(v.has_noon), f64::from(v.has_sunset), f64::from(v.has_civil_dawn), f64::from(v.has_civil_dusk), f64::from(v.has_nautical_dawn), f64::from(v.has_nautical_dusk), f64::from(v.has_astronomical_dawn), f64::from(v.has_astronomical_dusk), v.day_length, f64::from(v.kind), v.delta_t], out, detail)
}
/// Stable names of the table calls; each takes equal-length arrays laid end to end.
pub const BATCH_NAMES: [&CStr; 5] = [
    c"mean_obliquity_batch",
    c"greenwich_mean_sidereal_time_batch",
    c"illuminated_fraction_batch",
    c"tt_from_ut1_batch",
    c"ut1_from_tt_batch",
];
type OneInput =
    unsafe extern "C" fn(*const f64, usize, *mut f64, usize, *mut RmSkyErrorDetail) -> i32;
type TwoInputs = unsafe extern "C" fn(
    *const f64,
    usize,
    *const f64,
    usize,
    *mut f64,
    usize,
    *mut RmSkyErrorDetail,
) -> i32;
/// Runs a C table call. Inputs are `rows` values each, end to end. Every row of `out` is written,
/// invalid rows hold NaN, and the first failing row is in `detail.index`. Bad calls return 100.
pub fn batch_call(
    function: u32,
    rows: usize,
    args: &[f64],
    out: &mut Vec<f64>,
    detail: &mut RmSkyErrorDetail,
) -> i32 {
    out.clear();
    *detail = ZERO_DETAIL;
    let Some(number) = usize::try_from(function)
        .ok()
        .filter(|n| *n < BATCH_NAMES.len())
    else {
        return bad_call(detail, "unknown function");
    };
    let inputs = if number < 3 { 1 } else { 2 };
    if rows.checked_mul(inputs) != Some(args.len()) {
        return bad_call(detail, "wrong argument count");
    }
    out.resize(rows, 0.0);
    let (first, second) = args.split_at(rows);
    let (a, b, o) = (first.as_ptr(), second.as_ptr(), out.as_mut_ptr());
    let one: [OneInput; 3] = [
        capi::rm_sky_mean_obliquity_batch,
        capi::rm_sky_greenwich_mean_sidereal_time_batch,
        capi::rm_sky_illuminated_fraction_batch,
    ];
    let two: [TwoInputs; 2] = [
        capi::rm_sky_tt_from_ut1_batch,
        capi::rm_sky_ut1_from_tt_batch,
    ];
    // SAFETY: each input slice and the output hold `rows` values, do not overlap, and detail is separate.
    let code = if let Some(function) = one.get(number) {
        // SAFETY: see above.
        unsafe { function(a, rows, o, rows, detail) }
    } else if let Some(function) = two.get(number.wrapping_sub(3)) {
        // SAFETY: see above.
        unsafe { function(a, rows, b, rows, o, rows, detail) }
    } else {
        return bad_call(detail, "unknown function");
    };
    if code != 0 && detail.set & capi::RM_SKY_DETAIL_INDEX == 0 {
        out.clear();
    }
    code
}
/// Dispatches C inputs in header order, returning C status and flattened result fields.
/// Bad calls return 100; all failures clear `out` and replace `detail`.
pub fn call(function: u32, args: &[f64], out: &mut Vec<f64>, detail: &mut RmSkyErrorDetail) -> i32 {
    out.clear();
    *detail = ZERO_DETAIL;
    let Some(handler) = usize::try_from(function).ok().and_then(|n| HANDLERS.get(n)) else {
        return bad_call(detail, "unknown function");
    };
    handler(args, out, detail)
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
fn run_batch(function: u32, rows: u32) -> i32 {
    let args = STATE.with(|s| s.borrow().args.clone());
    let mut out = Vec::new();
    let mut detail = ZERO_DETAIL;
    let code = batch_call(
        function,
        usize::try_from(rows).unwrap_or(usize::MAX),
        &args,
        &mut out,
        &mut detail,
    );
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.out = out;
        s.detail = detail;
    });
    code
}
fn run_u(function: u32) -> i32 {
    let args = STATE.with(|s| s.borrow().args.clone());
    let mut out = Vec::new();
    let mut detail = ZERO_DETAIL;
    let code = uncertain::call_u(function, &args, &mut out, &mut detail);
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
        capi::rm_sky_error_kind_name(code)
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
    rm_sky_wasm_function_count() -> u32, "Returns 57: 56 numeric functions and the host callback.", 57;
    rm_sky_wasm_function_name(function: u32) -> u32, "Returns a static C function name, or zero for an unknown number.", usize::try_from(function).ok().and_then(|n| FUNCTION_NAMES.get(n)).map_or(0, |n| address(n.as_ptr()));
    rm_sky_wasm_kind_name(code: i32) -> u32, "Returns the static C kind name, including `bad_call` for 100.", address(kind_name(code));
    rm_sky_wasm_batch_call(function: u32, rows: u32) -> i32, "Runs a numbered table call on the inputs laid end to end; invalid rows hold NaN and the detail index names the first.", run_batch(function, rows);
    rm_sky_wasm_batch_count() -> u32, "Returns the number of table calls.", 5;
    rm_sky_wasm_batch_name(function: u32) -> u32, "Returns a static table call name, or zero for an unknown number.", usize::try_from(function).ok().and_then(|n| BATCH_NAMES.get(n)).map_or(0, |n| address(n.as_ptr()));
    rm_sky_wasm_call_u(function: u32) -> i32, "Runs a numbered measured function: integer inputs, values, then standard deviations. The result holds value, standard deviation, note and gradient for each output.", run_u(function);
    rm_sky_wasm_u_function_count() -> u32, "Returns the number of measured functions.", u32::try_from(uncertain::NAMES.len()).unwrap_or(0);
    rm_sky_wasm_u_function_name(function: u32) -> u32, "Returns a static measured function name, or zero for an unknown number.", usize::try_from(function).ok().and_then(|n| uncertain::NAMES.get(n)).map_or(0, |n| address(n.as_ptr()));
    rm_sky_wasm_version() -> u32, "Returns the static C version string.", address(capi::rm_sky_version());
}
#[cfg(test)]
mod tests {
    use super::*;
    use ricemath_sky as core_sky;
    fn bits(values: &[f64]) -> Vec<u64> {
        values.iter().map(|v| v.to_bits()).collect()
    }
    fn check(number: u32, args: &[f64], expected: &[f64]) {
        let mut out = vec![123.0];
        let mut detail = ZERO_DETAIL;
        assert_eq!(call(number, args, &mut out, &mut detail), 0);
        assert_eq!(bits(&out), bits(expected));
        assert_eq!(detail, ZERO_DETAIL);
        STATE.with(|s| s.borrow_mut().args = args.to_vec());
        assert_eq!(run(number), 0);
        STATE.with(|s| {
            assert_eq!(bits(&s.borrow().out), bits(expected));
        });
    }
    fn jd() -> f64 {
        core_sky::julian_day(2024, 6, 21.0).unwrap_or(f64::NAN)
    }
    fn delta() -> f64 {
        core_sky::delta_t(2024.5).unwrap_or(f64::NAN)
    }
    fn tt() -> f64 {
        core_sky::tt_from_ut1(jd(), delta()).unwrap_or(f64::NAN)
    }
    fn latitude() -> f64 {
        51.48 * (core::f64::consts::PI / 180.0)
    }
    macro_rules! core_tests {
        ($($n:expr, $name:ident, $args:expr, $expr:expr, $v:ident => [$($value:expr),+];)+) => {$(
            #[test]
            fn $name() -> Result<(), core_sky::Error> {
                let $v = $expr;
                check($n, &$args, &[$($value),+]);
                Ok(())
            }
        )+};
    }
    core_tests! {
        0, calendar_date, [jd()], core_sky::calendar_date(jd())?, v => [f64::from(v.year), f64::from(v.month), v.day];
        1, delta_t, [2024.5], core_sky::delta_t(2024.5)?, v => [v];
        2, tt_from_ut1, [jd(), delta()], core_sky::tt_from_ut1(jd(), delta())?, v => [v];
        3, ut1_from_tt, [tt(), delta()], core_sky::ut1_from_tt(tt(), delta())?, v => [v];
        4, mean_obliquity, [tt()], core_sky::mean_obliquity(tt())?, v => [v];
        5, nutation, [tt()], core_sky::nutation(tt())?, v => [v.longitude, v.obliquity];
        6, ecliptic_to_equatorial, [1.0, 0.1, 0.4], core_sky::ecliptic_to_equatorial(1.0, 0.1, 0.4)?, v => [v.right_ascension, v.declination];
        7, equatorial_to_horizontal, [1.0, 0.1, latitude()], core_sky::equatorial_to_horizontal(1.0, 0.1, latitude())?, v => [v.azimuth, v.altitude];
        8, greenwich_mean_sidereal_time, [jd()], core_sky::greenwich_mean_sidereal_time(jd())?, v => [v];
        9, greenwich_apparent_sidereal_time, [jd(), tt()], core_sky::greenwich_apparent_sidereal_time(jd(), tt())?, v => [v];
        10, angular_separation, [1.0, 0.1, 2.0, 0.2], core_sky::angular_separation(1.0, 0.1, 2.0, 0.2)?, v => [v];
        11, sun_position, [tt()], core_sky::sun_position(tt())?, v => [v.true_longitude, v.apparent_longitude, v.distance, v.right_ascension, v.declination];
        12, moon_position, [tt()], core_sky::moon_position(tt())?, v => [v.longitude, v.latitude, v.distance, v.parallax, v.apparent_longitude, v.right_ascension, v.declination];
        13, geocentric_observer, [latitude(), 0.0], core_sky::geocentric_observer(latitude(), 0.0)?, v => [v.rho_sin, v.rho_cos];
        14, topocentric_equatorial, [1.0, 0.1, 384_000.0, latitude(), 0.0, 2.0], core_sky::topocentric_equatorial(1.0, 0.1, 384_000.0, latitude(), 0.0, 2.0)?, v => [v.right_ascension, v.declination];
        15, refraction_from_apparent, [0.1, 1010.0, 10.0], core_sky::refraction_from_apparent(0.1, 1010.0, 10.0)?, v => [v];
        16, refraction_from_true, [0.1, 1010.0, 10.0], core_sky::refraction_from_true(0.1, 1010.0, 10.0)?, v => [v];
        17, phase_angle, [1.0, 149_600_000.0, 384_000.0], core_sky::phase_angle(1.0, 149_600_000.0, 384_000.0)?, v => [v];
        18, illuminated_fraction, [1.0], core_sky::illuminated_fraction(1.0)?, v => [v];
        19, bright_limb_angle, [1.0, 0.1, 2.0, 0.2], core_sky::bright_limb_angle(1.0, 0.1, 2.0, 0.2)?, v => [v];
        20, moon_illumination, [tt()], core_sky::moon_illumination(tt())?, v => [v.elongation, v.phase_angle, v.illuminated_fraction];
        21, next_moon_quarter, [tt()], core_sky::next_moon_quarter(tt())?, v => [f64::from(match v.quarter { core_sky::Quarter::New => 0, core_sky::Quarter::FirstQuarter => 1, core_sky::Quarter::Full => 2, core_sky::Quarter::LastQuarter => 3, _ => -1 }), v.jd_tt];
        22, sun_rise_set, [jd(), delta(), latitude(), 0.0], core_sky::sun_rise_set(jd(), delta(), latitude(), 0.0)?, v => [v.rise.unwrap_or(f64::NAN), v.transit.unwrap_or(f64::NAN), v.set.unwrap_or(f64::NAN), f64::from(v.rise.is_some()), f64::from(v.transit.is_some()), f64::from(v.set.is_some())];
        23, moon_rise_set, [jd(), delta(), latitude(), 0.0], core_sky::moon_rise_set(jd(), delta(), latitude(), 0.0)?, v => [v.rise.unwrap_or(f64::NAN), v.transit.unwrap_or(f64::NAN), v.set.unwrap_or(f64::NAN), f64::from(v.rise.is_some()), f64::from(v.transit.is_some()), f64::from(v.set.is_some())];
        24, twilight, [jd(), delta(), latitude(), 0.0, 2.0], core_sky::twilight(jd(), delta(), latitude(), 0.0, core_sky::Twilight::Astronomical)?, v => [v.rise.unwrap_or(f64::NAN), v.transit.unwrap_or(f64::NAN), v.set.unwrap_or(f64::NAN), f64::from(v.rise.is_some()), f64::from(v.transit.is_some()), f64::from(v.set.is_some())];
        25, julian_day, [2024.0, 6.0, 21.0], core_sky::julian_day(2024, 6, 21.0)?, v => [v];
    }
    macro_rules! error_tests {
        ($($name:ident, $n:expr, $args:expr, $code:expr, $field:expr, $reason:expr;)+) => {$(
            #[test]
            fn $name() {
                STATE.with(|s| { let mut s = s.borrow_mut(); s.args = $args; s.out = vec![1.0]; });
                assert_eq!(run($n), $code);
                STATE.with(|s| { let s = s.borrow(); assert_eq!(s.out.len(), 0); assert_eq!(s.detail.code, $code); assert_eq!(text(&s.detail.field), $field); if let Some(reason) = $reason { assert_eq!(text(&s.detail.reason), reason); } });
            }
        )+};
    }
    error_tests! {
        invalid_month, 25, vec![2024.0, 13.0, 1.0], 513, "month", None::<&str>;
        callback_wrong_count, 26, vec![], 100, "", Some("wrong argument count");
        unknown, 57, vec![], 100, "", Some("unknown function");
        wrong_count, 1, vec![2024.0, 0.0], 100, "", Some("wrong argument count");
        fractional_year, 25, vec![2024.5, 6.0, 21.0], 100, "", Some("invalid integer argument");
        nonfinite_year, 25, vec![f64::NAN, 6.0, 21.0], 100, "", Some("invalid integer argument");
        overflowing_month, 25, vec![2024.0, 4_294_967_296.0, 21.0], 100, "", Some("invalid integer argument");
        fractional_twilight, 24, vec![jd(), delta(), latitude(), 0.0, 1.5], 100, "", Some("invalid integer argument");
    }
    #[test]
    fn resets_inputs() {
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
    fn event_fixture() -> [f64; 7] {
        let row = include_str!("../../tests/fixtures/values.tsv")
            .lines()
            .find(|line| line.starts_with("rise_transit_set\t"))
            .unwrap();
        let mut values = row.split('\t').skip(2);
        core::array::from_fn(|_| values.next().unwrap().parse().unwrap())
    }
    fn constant_host(handle: u32, jd_tt: f64, state: &mut [f64; 3]) -> i32 {
        assert_eq!(handle, 7);
        assert!(jd_tt.is_finite());
        assert!(state.iter().all(|v| v.is_nan()));
        state.copy_from_slice(&event_fixture()[4..]);
        0
    }
    #[test]
    fn rise_transit_set_matches_core_and_passes_handle() -> Result<(), core_sky::Error> {
        let a = event_fixture();
        let v = core_sky::rise_transit_set(a[0], a[1], a[2], a[3], |_| {
            Ok(core_sky::BodyState {
                right_ascension: a[4],
                declination: a[5],
                standard_altitude: a[6],
            })
        })?;
        set_host_stand_in(Some(constant_host));
        check(
            26,
            &[a[0], a[1], a[2], a[3], 7.0],
            &[
                v.rise.unwrap_or(f64::NAN),
                v.transit.unwrap_or(f64::NAN),
                v.set.unwrap_or(f64::NAN),
                f64::from(v.rise.is_some()),
                f64::from(v.transit.is_some()),
                f64::from(v.set.is_some()),
            ],
        );
        set_host_stand_in(None);
        Ok(())
    }
    fn host_error(host: Option<HostStandIn>, code: i32, field: &str, reason: &str) {
        set_host_stand_in(host);
        let a = event_fixture();
        STATE.with(|s| s.borrow_mut().args = vec![a[0], a[1], a[2], a[3], 7.0]);
        assert_eq!(run(26), code);
        STATE.with(|s| {
            let s = s.borrow();
            assert_eq!(s.out.len(), 0);
            assert_eq!(s.detail.code, code);
            assert_eq!(text(&s.detail.field), field);
            assert_eq!(text(&s.detail.reason), reason);
        });
        set_host_stand_in(None);
    }
    #[test]
    fn rise_transit_set_host_failure() {
        host_error(
            Some(|_, _, _| 1),
            1281,
            "body",
            "the body callback returned a nonzero code",
        );
    }
    #[test]
    fn rise_transit_set_invalid_state() {
        host_error(
            Some(|_, _, state| {
                *state = [0.0, 2.0, 0.0];
                0
            }),
            2,
            "",
            "the body state must be finite and the declination at most pi/2 in magnitude",
        );
    }
    #[test]
    fn rise_transit_set_invalid_handles_do_not_call_host() {
        set_host_stand_in(Some(|_, _, _| panic!("invalid handle reached host")));
        for handle in [
            -1.0,
            1.5,
            f64::from(u32::MAX) + 1.0,
            f64::NAN,
            f64::INFINITY,
        ] {
            let mut out = vec![1.0];
            let mut detail = ZERO_DETAIL;
            assert_eq!(
                call(
                    26,
                    &[jd(), delta(), latitude(), 0.0, handle],
                    &mut out,
                    &mut detail
                ),
                100
            );
            assert_eq!(out.len(), 0);
            assert_eq!(detail.code, 100);
        }
        set_host_stand_in(None);
    }
    #[test]
    fn rise_transit_set_nested_call() {
        set_host_stand_in(Some(|handle, jd_tt, state| {
            STATE.with(|s| s.borrow_mut().args = vec![jd_tt, 0.0]);
            assert_eq!(run(2), 0);
            STATE.with(|s| assert_eq!(bits(&s.borrow().out), bits(&[jd_tt])));
            // Replacing the stand-in is safe while the copied function pointer runs.
            set_host_stand_in(Some(constant_host));
            constant_host(handle, jd_tt, state)
        }));
        let a = event_fixture();
        STATE.with(|s| s.borrow_mut().args = vec![a[0], a[1], a[2], a[3], 7.0]);
        assert_eq!(run(26), 0);
        STATE.with(|s| {
            assert_eq!(s.borrow().out.len(), 6);
            assert_eq!(s.borrow().detail, ZERO_DETAIL);
        });
        set_host_stand_in(None);
    }
    #[test]
    fn rise_transit_set_without_host() {
        let mut out = vec![123.0];
        let mut detail = ZERO_DETAIL;
        assert_eq!(
            call(
                26,
                &[jd(), delta(), latitude(), 0.0, 7.0],
                &mut out,
                &mut detail
            ),
            1281
        );
        assert_eq!(out.len(), 0);
        assert_eq!(text(&detail.field), "body");
    }
    fn plain_c_names(header: &str) -> Vec<&str> {
        let names: Vec<_> = header
            .lines()
            .filter_map(|l| {
                l.strip_prefix("int32_t rm_sky_")
                    .and_then(|l| l.split('(').next())
            })
            .filter(|name| *name != "error_kind")
            .collect();
        names
            .iter()
            .copied()
            .filter(|name| {
                // The forms of this language come with its own task. Keep an
                // orphan form visible so missing plain declarations still fail.
                !["_f32", "_ratio", "_i64"].iter().any(|suffix| {
                    name.strip_suffix(suffix)
                        .is_some_and(|base| names.contains(&base))
                })
            })
            .collect()
    }
    #[test]
    fn c_name_coverage_only_excludes_forms_with_plain_functions() {
        // Given C names, when number forms are omitted, then unrelated and
        // orphan names remain available for the metadata comparison to reject.
        let header = "int32_t rm_sky_example(double x);\n\
                      int32_t rm_sky_example_f32(float x);\n\
                      int32_t rm_sky_example_ratio(rm_ratio x);\n\
                      int32_t rm_sky_example_i64(int64_t x);\n\
                      int32_t rm_sky_orphan_f32(float x);\n\
                      int32_t rm_sky_orphan_ratio(rm_ratio x);\n\
                      int32_t rm_sky_orphan_i64(int64_t x);\n\
                      int32_t rm_sky_unrelated(double x);\n\
                      int32_t rm_sky_example_batch(double x);";
        assert_eq!(
            plain_c_names(header),
            [
                "example",
                "orphan_f32",
                "orphan_ratio",
                "orphan_i64",
                "unrelated",
                "example_batch",
            ]
        );
    }
    #[test]
    fn table_calls_match_scalar_bits_and_report_the_first_bad_row() {
        // Given each table call, when rows of 0, 1, 64 and 65 run, then each result has the scalar bits;
        // and a bad row gets NaN with its index in the detail.
        for (number, name) in BATCH_NAMES.iter().enumerate() {
            let scalar = name.to_str().unwrap_or("").trim_end_matches("_batch");
            let scalar_number = FUNCTION_NAMES
                .iter()
                .position(|n| n.to_str() == Ok(scalar))
                .unwrap_or(usize::MAX);
            let inputs = if number < 3 { 1 } else { 2 };
            for rows in [0_usize, 1, 64, 65] {
                let mut args = Vec::new();
                for column in 0..inputs {
                    for row in 0..rows {
                        let x = f64::from(u32::try_from(row).unwrap_or(0));
                        args.push(if column == 0 {
                            if number == 2 {
                                0.01 * x
                            } else {
                                2_451_545.0 + 10.0 * x
                            }
                        } else {
                            64.0 + x
                        });
                    }
                }
                let mut out = Vec::new();
                let mut detail = ZERO_DETAIL;
                assert_eq!(
                    batch_call(
                        u32::try_from(number).unwrap_or(u32::MAX),
                        rows,
                        &args,
                        &mut out,
                        &mut detail
                    ),
                    0
                );
                assert_eq!(out.len(), rows);
                for row in 0..rows {
                    let row_args: Vec<f64> = (0..inputs).map(|c| args[c * rows + row]).collect();
                    let mut one = Vec::new();
                    assert_eq!(
                        call(
                            u32::try_from(scalar_number).unwrap_or(u32::MAX),
                            &row_args,
                            &mut one,
                            &mut detail
                        ),
                        0
                    );
                    assert_eq!(out[row].to_bits(), one[0].to_bits());
                }
            }
            let mut args = vec![2_451_545.0_f64; 3 * inputs];
            if number == 2 {
                args = vec![0.5; 3];
            }
            if inputs == 2 {
                args[3..].fill(64.0);
            }
            args[1] = f64::NAN;
            let mut out = Vec::new();
            let mut detail = ZERO_DETAIL;
            let code = batch_call(
                u32::try_from(number).unwrap_or(u32::MAX),
                3,
                &args,
                &mut out,
                &mut detail,
            );
            assert_ne!(code, 0);
            assert_eq!(detail.index, 1);
            assert_eq!(out.len(), 3);
            assert!(out[1].is_nan() && !out[0].is_nan() && !out[2].is_nan());
        }
    }
    #[test]
    fn names_and_metadata() {
        let mut names = plain_c_names(include_str!("../../capi/include/ricemath_sky.h"));
        names.sort_unstable();
        let mut expected = FUNCTION_NAMES.map(|n| n.to_str().unwrap_or(""));
        expected.sort_unstable();
        assert_eq!(expected, names.as_slice());
        for n in 0..57 {
            let mut out = vec![123.0];
            let mut detail = ZERO_DETAIL;
            assert_eq!(call(n, &[], &mut out, &mut detail), 100);
            assert_eq!(out.len(), 0);
            assert_eq!(text(&detail.reason), "wrong argument count");
        }
        // SAFETY: the helper returns a static NUL-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(kind_name(100)) }, c"bad_call");
        // SAFETY: the C helpers return static NUL-terminated strings.
        assert_eq!(unsafe { CStr::from_ptr(kind_name(513)) }, c"invalid_input");
        // SAFETY: the C helper returns a static NUL-terminated version string.
        let version = unsafe { CStr::from_ptr(capi::rm_sky_version()) };
        assert_eq!(version.to_str(), Ok(core_sky::VERSION));
        assert_eq!(rm_sky_wasm_function_count(), 57);
        assert_eq!(rm_sky_wasm_function_name(57), 0);
        assert_eq!(size_of::<RmSkyErrorDetail>(), 208);
        assert_eq!(core::mem::offset_of!(RmSkyErrorDetail, field), 48);
        assert_eq!(core::mem::offset_of!(RmSkyErrorDetail, reason), 80);
    }
    use ricemath_sky::{frames, moon, phases, sun, sun_events, time};
    #[test]
    fn sun_times_equals_rust_bits() {
        let id = number("sun_times");
        for (args, place) in [
            ([2026.0, 6.0, 21.0, 1.0, 51.5, -0.1], 0),
            ([2026.0, 12.0, 21.0, 1.0, 69.65, 18.96], 1),
        ] {
            let (mut out, mut d) = (Vec::new(), ZERO_DETAIL);
            assert_eq!(call(id, &args, &mut out, &mut d), 0);
            let want = ricemath_sky::whole_task::sun_times(
                2026,
                [6, 12][place],
                21,
                1.0,
                args[4],
                args[5],
            )
            .unwrap();
            let rust = [
                want.sunrise,
                want.noon,
                want.sunset,
                want.civil_dawn,
                want.civil_dusk,
                want.nautical_dawn,
                want.nautical_dusk,
                want.astronomical_dawn,
                want.astronomical_dusk,
            ];
            for (i, r) in rust.iter().enumerate() {
                assert_eq!(out[9 + i], f64::from(r.is_some()));
                if let Some(r) = r {
                    assert_eq!(out[i].to_bits(), r.to_bits());
                }
            }
            assert_eq!(out[18].to_bits(), want.day_length.to_bits());
            assert_eq!(out[20].to_bits(), want.delta_t.to_bits());
        }
        let (mut out, mut d) = (Vec::new(), ZERO_DETAIL);
        let code = call(id, &[2026.0, 13.0, 21.0, 1.0, 51.5, -0.1], &mut out, &mut d);
        assert_eq!(code, 513);
        assert_eq!(out.len(), 0);
        let code = call(
            id,
            &[2026.0, 6.0, 21.0, 1.0, f64::NAN, 0.0],
            &mut out,
            &mut d,
        );
        assert_eq!(code, 1281);
    }
    #[test]
    fn local_solar_eclipse_equals_rust() {
        let id = number("local_solar_eclipse");
        let mut seen = 0;
        for line in include_str!("../../tests/reference/local_solar_eclipse.tsv").lines() {
            let c: Vec<&str> = line.split('\t').collect();
            if c.len() < 7 || c[0] != "local_solar_eclipse" || c[1] != "kind" {
                continue;
            }
            let args: Vec<f64> = c[2..7].iter().filter_map(|x| x.parse().ok()).collect();
            let (mut out, mut d) = (Vec::new(), ZERO_DETAIL);
            let code = call(id, &args, &mut out, &mut d);
            let Ok(want) = phases::local_solar_eclipse(args[0], args[1], args[2], args[3], args[4])
            else {
                assert_ne!(code, 0);
                continue;
            };
            assert_eq!((code, out.len()), (0, 16));
            assert_eq!(out[0].to_bits(), f64::from(want.is_some()).to_bits());
            if let Some(e) = want {
                seen += 1;
                let got = [out[4], out[6], out[7], out[8], out[14]].map(f64::to_bits);
                let rust = [
                    e.maximum.jd_tt,
                    e.magnitude,
                    e.moon_sun_ratio,
                    e.first_contact.jd_tt,
                    e.fourth_contact.jd_tt,
                ];
                assert_eq!(got, rust.map(f64::to_bits));
            }
        }
        assert!(seen > 0);
    }
    fn number(name: &str) -> u32 {
        u32::try_from(
            FUNCTION_NAMES
                .iter()
                .position(|n| n.to_str() == Ok(name))
                .unwrap(),
        )
        .unwrap()
    }
    fn check_named(name: &str, args: &[f64], expected: &[f64]) {
        check(number(name), args, expected);
    }

    const JD: f64 = 2_451_545.0;
    core_tests! {
        4, obliquity_lower_boundary, [JD - 365_250.0], frames::mean_obliquity(JD - 365_250.0)?, v => [v];
        4, obliquity_upper_boundary, [JD + 365_250.0], frames::mean_obliquity(JD + 365_250.0)?, v => [v];
        5, nutation_lower_boundary, [JD - 365_250.0], frames::nutation(JD - 365_250.0)?, v => [v.longitude, v.obliquity];
        5, nutation_upper_boundary, [JD + 365_250.0], frames::nutation(JD + 365_250.0)?, v => [v.longitude, v.obliquity];
        27, inverse_ecliptic, [1.2, -0.3, 0.409], frames::equatorial_to_ecliptic(1.2, -0.3, 0.409)?, v => [v.longitude, v.latitude];
        28, inverse_horizontal, [1.2, -0.3, 0.5], frames::horizontal_to_equatorial(1.2, -0.3, 0.5)?, v => [v.hour_angle, v.declination];
        29, parallactic, [1.2, -0.3, 0.5], frames::parallactic_angle(1.2, -0.3, 0.5)?, v => [v];
        30, precession, [1.2, -0.3, JD, JD + 1234.5], frames::precess_equatorial(1.2, -0.3, JD, JD + 1234.5)?, v => [v.right_ascension, v.declination];
        31, to_galactic, [1.2, -0.3], frames::equatorial_to_galactic(1.2, -0.3)?, v => [v.longitude, v.latitude];
        32, from_galactic, [1.2, -0.3], frames::galactic_to_equatorial(1.2, -0.3)?, v => [v.right_ascension, v.declination];
        33, weekday, [JD], time::day_of_week(JD)?, v => [f64::from(v)];
        46, ordinal, [2024.0, 3.0, 1.0], time::day_of_year(2024, 3, 1)?, v => [f64::from(v)];
        47, easter, [2024.0], time::gregorian_easter(2024)?, v => [f64::from(v.0), f64::from(v.1)];
        34, from_unix, [1_234_567_890.125], time::jd_from_unix(1_234_567_890.125)?, v => [v];
        35, to_unix, [JD + 0.125], time::unix_from_jd(JD + 0.125)?, v => [v];
        36, equation, [JD], sun::equation_of_time(JD)?, v => [v];
        37, solar_hour, [JD, 63.8, 0.7], sun::sun_hour_angle(JD, 63.8, 0.7)?, v => [v];
        38, solar_horizontal, [JD, 63.8, -0.4, 0.7], sun::sun_horizontal(JD, 63.8, -0.4, 0.7)?, v => [v.azimuth, v.altitude];
        39, lunar_topocentric, [JD, 63.8, -0.4, 0.7, 123.0], moon::moon_topocentric(JD, 63.8, -0.4, 0.7, 123.0)?, v => [v.right_ascension, v.declination];
        40, lunar_horizontal, [JD, 63.8, -0.4, 0.7, 123.0], moon::moon_horizontal(JD, 63.8, -0.4, 0.7, 123.0)?, v => [v.azimuth, v.altitude];
        41, apsis, [JD], phases::next_moon_apsis(JD)?, v => [f64::from(v.perigee), v.jd_tt, v.distance];
        42, node, [JD], phases::next_moon_node(JD)?, v => [f64::from(v.ascending), v.jd_tt];
        49, shadow, [JD], phases::lunar_shadow_radii(JD)?, v => [v.0, v.1];
        45, solar_longitude, [JD, 0.7], sun_events::next_solar_longitude(JD, 0.7)?, v => [v];
        48, season, [2024.0, 2.0], sun_events::equinox_solstice(2024, 2)?, v => [v];
        43, lunar_eclipse, [JD], phases::next_lunar_eclipse(JD)?, v => [f64::from(match v.kind { phases::LunarEclipseKind::Penumbral => 0, phases::LunarEclipseKind::Partial => 1, phases::LunarEclipseKind::Total => 2 }), v.jd_tt, v.separation, v.umbral_magnitude, v.penumbral_magnitude];
        44, solar_eclipse, [JD], phases::next_solar_eclipse(JD)?, v => [f64::from(match v.kind { phases::SolarEclipseKind::Partial => 0, phases::SolarEclipseKind::Annular => 1, phases::SolarEclipseKind::Total => 2 }), v.jd_tt, v.axis_distance];
    }

    #[test]
    fn part_one_values_and_errors_match_core() {
        for bad in [f64::NAN, f64::INFINITY, JD + 365_251.0] {
            for name in ["mean_obliquity", "nutation"] {
                let error = frames::mean_obliquity(bad).unwrap_err();
                check_error(name, &[bad], &error, &["jd_tt"]);
            }
        }
        for (name, inputs) in [
            (
                "ecliptic_to_equatorial",
                ["longitude", "latitude", "obliquity"],
            ),
            (
                "equatorial_to_ecliptic",
                ["right_ascension", "declination", "obliquity"],
            ),
        ] {
            for a in [
                [f64::NAN, f64::NAN, f64::NAN],
                [0.1, 2.0, f64::NAN],
                [0.1, 0.2, 2.0],
                [f64::INFINITY, 0.0, 0.0],
            ] {
                let error = if name == "ecliptic_to_equatorial" {
                    frames::ecliptic_to_equatorial(a[0], a[1], a[2]).unwrap_err()
                } else {
                    frames::equatorial_to_ecliptic(a[0], a[1], a[2]).unwrap_err()
                };
                check_error(name, &a, &error, &inputs);
            }
        }
    }
    fn check_error(name: &str, args: &[f64], error: &ricemath_sky::Error, inputs: &[&str]) {
        let expected = ricemath_sky_capi::fault_of(error, inputs).detail();
        let mut d = ZERO_DETAIL;
        let mut out = vec![123.0];
        assert_eq!(call(number(name), args, &mut out, &mut d), expected.code);
        assert_eq!(out.len(), 0);
        assert_eq!(d, expected);
    }

    #[test]
    fn existing_exports_keep_their_function_numbers() {
        // Given existing callers, when they use original dispatch numbers, then names stay stable.
        let expected = "calendar_date delta_t tt_from_ut1 ut1_from_tt mean_obliquity nutation ecliptic_to_equatorial equatorial_to_horizontal greenwich_mean_sidereal_time greenwich_apparent_sidereal_time angular_separation sun_position moon_position geocentric_observer topocentric_equatorial refraction_from_apparent refraction_from_true phase_angle illuminated_fraction bright_limb_angle moon_illumination next_moon_quarter sun_rise_set moon_rise_set twilight julian_day rise_transit_set";
        for (index, name) in expected.split_whitespace().enumerate() {
            assert_eq!(FUNCTION_NAMES[index].to_str(), Ok(name));
        }
    }

    #[test]
    fn added_integer_arguments_reject_lossy_conversions() {
        for (name, valid, positions) in [
            ("day_of_year", vec![2024.0, 3.0, 1.0], 3),
            ("gregorian_easter", vec![2024.0], 1),
            ("equinox_solstice", vec![2024.0, 2.0], 2),
        ] {
            for i in 0..positions {
                for invalid in [
                    1.5,
                    f64::NAN,
                    f64::INFINITY,
                    f64::NEG_INFINITY,
                    4_294_967_296.0,
                    -2_147_483_649.0,
                ] {
                    let mut a = valid.clone();
                    a[i] = invalid;
                    let mut out = vec![123.0];
                    let mut d = ZERO_DETAIL;
                    assert_eq!(
                        call(number(name), &a, &mut out, &mut d),
                        100,
                        "{name}: {a:?}"
                    );
                    assert_eq!(out.len(), 0);
                    assert_eq!(text(&d.reason), "invalid integer argument");
                }
            }
        }
        check_error(
            "day_of_year",
            &[2023.0, 2.0, 29.0],
            &time::day_of_year(2023, 2, 29).unwrap_err(),
            &["year", "month", "day"],
        );
        check_error(
            "gregorian_easter",
            &[1582.0],
            &time::gregorian_easter(1582).unwrap_err(),
            &["year"],
        );
        check_error(
            "equinox_solstice",
            &[2024.0, 4.0],
            &sun_events::equinox_solstice(2024, 4).unwrap_err(),
            &["year", "k"],
        );
    }

    const PT0: f64 = 2_451_600.25;
    const PMID: f64 = 2_458_800.3;
    fn pdist(t: f64) -> f64 {
        1.0 - 0.1 * (core::f64::consts::TAU * (t - PT0) / 100.0).cos()
    }
    fn planet_host(handle: u32, jd_tt: f64, state: &mut [f64; 3]) -> i32 {
        match handle {
            7 => *state = [pdist(jd_tt), 0.0, 0.0],
            3 => *state = [0.0, 0.0, 1.0],
            4 => {
                let ra = (-0.02 * (jd_tt - PMID)).rem_euclid(core::f64::consts::TAU);
                *state = [ra, 0.002, 0.7];
            }
            _ => return 1,
        }
        0
    }
    // Given the planet functions, when the module runs them, then results equal the core bit for bit.
    #[test]
    fn planet_events_match_core() -> Result<(), core_sky::Error> {
        use core_sky::planet_events::{
            Apsis, Orbit, SkyPosition, TransitQuery, next_apsis_kepler, next_apsis_search,
            planet_transit_search,
        };
        let tau = core::f64::consts::TAU;
        let o = Orbit {
            epoch_jd_tt: PT0,
            mean_anomaly: 0.0,
            mean_motion: tau / 87.969,
            semi_major_axis: 0.387,
            eccentricity: 0.2056,
        };
        let k = next_apsis_kepler(PT0 + 1.0, Apsis::Aphelion, &o)?;
        check_named(
            "next_apsis_kepler",
            &[PT0 + 1.0, 1.0, PT0, 0.0, tau / 87.969, 0.387, 0.2056],
            &[k.jd_tt, k.distance],
        );
        set_host_stand_in(Some(planet_host));
        let s = next_apsis_search(PT0 + 1.0, Apsis::Perihelion, 5.0, |t| Ok(pdist(t)))?;
        check_named(
            "next_apsis_search",
            &[PT0 + 1.0, 0.0, 5.0, 7.0],
            &[s.jd_tt, s.distance],
        );
        let q = TransitQuery {
            jd_tt_start: PMID - 0.9,
            jd_tt_end: PMID + 1.1,
            sun_radius_km: 700_000.0,
            planet_radius_km: 6_000.0,
        };
        let t = planet_transit_search(
            &q,
            |_| {
                Ok(SkyPosition {
                    right_ascension: 0.0,
                    declination: 0.0,
                    distance: 1.0,
                })
            },
            |t| {
                Ok(SkyPosition {
                    right_ascension: (-0.02 * (t - PMID)).rem_euclid(tau),
                    declination: 0.002,
                    distance: 0.7,
                })
            },
        )?
        .unwrap();
        let (i, e) = t.interior.unwrap();
        check_named(
            "planet_transit_search",
            &[q.jd_tt_start, q.jd_tt_end, 700_000.0, 6_000.0, 3.0],
            &[
                1.0,
                1.0,
                t.exterior_ingress,
                i,
                t.greatest,
                e,
                t.exterior_egress,
                t.min_separation,
            ],
        );
        Ok(())
    }

    // Given a failing host or bad inputs, when called, then the call fails and leaves no result.
    #[test]
    fn planet_events_errors() {
        set_host_stand_in(None);
        let mut out = vec![1.0];
        let mut d = ZERO_DETAIL;
        let args = [PT0, 0.0, 5.0, 7.0];
        assert_ne!(
            call(number("next_apsis_search"), &args, &mut out, &mut d),
            0
        );
        assert_eq!(out, Vec::<f64>::new());
        let args = [PT0, 2.0, 0.0, 0.0, 0.07, 0.387, 0.2];
        assert_eq!(
            call(number("next_apsis_kepler"), &args, &mut out, &mut d),
            1 + 256 * 2
        );
        assert_eq!(
            call(number("planet_transit_search"), &[1.0], &mut out, &mut d),
            100
        );
    }

    #[test]
    fn inverse_ecliptic_replays_existing_reference_inputs() {
        // Given generated inverse-frame rows, when bound calls run, then values and errors match Rust.
        for line in include_str!("../../tests/data/frame_inverses.tsv").lines() {
            let fields: Vec<_> = line.split('\t').collect();
            if fields.first() != Some(&"equatorial_to_ecliptic") {
                continue;
            }
            let a: Vec<f64> = fields[1..4].iter().map(|v| v.parse().unwrap()).collect();
            match frames::equatorial_to_ecliptic(a[0], a[1], a[2]) {
                Ok(e) => check_named("equatorial_to_ecliptic", &a, &[e.longitude, e.latitude]),
                Err(e) => check_error(
                    "equatorial_to_ecliptic",
                    &a,
                    &e,
                    &["right_ascension", "declination", "obliquity"],
                ),
            }
        }
    }

    // Given made-up rows, when both lookups run, then wasm equals the Rust core, labels packed.
    #[test]
    fn constellation_lookup_matches_core() {
        use ricemath_sky::constellations::{
            ConstellationBoundary as Row, constellation_at, constellation_at_b1875,
        };
        let row = |ra_high, dec_low, abbreviation| Row {
            ra_low: 0.0,
            ra_high,
            dec_low,
            abbreviation,
        };
        let rows = [
            row(3.0, 1.0, *b"Aaa"),
            row(6.0, 0.0, *b"Bbb"),
            row(6.2, -1.5, *b"Ccc"),
        ];
        let flat: Vec<f64> = rows
            .iter()
            .flat_map(|r| [r.ra_low, r.ra_high, r.dec_low, pack_label(r.abbreviation)])
            .collect();
        let wanted = |v: Option<[u8; 3]>| v.map_or([0.0, 0.0], |l| [1.0, pack_label(l)]);
        for (ra, dec) in [
            (1.0, 1.2),
            (4.0, 0.5),
            (6.25, -0.5),
            (1.0, -1.55),
            (2.0, -0.2),
        ] {
            let mut args = vec![ra, dec];
            args.extend(&flat);
            check_named(
                "constellation_at_b1875",
                &args,
                &wanted(constellation_at_b1875(ra, dec, &rows).unwrap()),
            );
            let mut args = vec![ra, dec, JD + 5000.0];
            args.extend(&flat);
            check_named(
                "constellation_at",
                &args,
                &wanted(constellation_at(ra, dec, JD + 5000.0, &rows).unwrap()),
            );
        }
        let (mut out, mut d, id) = (vec![1.0], ZERO_DETAIL, number("constellation_at_b1875"));
        // Rows that are not whole, a bad label and a missing input are bad calls.
        for bad in [&[1.0, 0.5, 1.0][..], &[1.0, 0.5, 0.0, 1.0, 0.0, 1.5e8]] {
            assert_eq!(call(id, bad, &mut out, &mut d), 100);
        }
        assert_eq!(call(id, &[1.0], &mut out, &mut d), 100);
    }
}
