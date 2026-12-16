//! Given each built planet function, when called through the C boundary, then it agrees with Rust
//! bit for bit, and a bad call gives the error code of its argument.
use core::{ffi::c_void, ptr::null_mut};
use ricemath_sky::planet_events as core_events;
use ricemath_sky_capi as capi;

const J2000: f64 = 2_451_545.0;

fn distance(t: f64) -> f64 {
    1.0 + 0.001 * (t - J2000 - 30.0) * (t - J2000 - 30.0)
}

/// Right ascension and distance of a body on the equator.
fn place(t: f64, rate: f64, au: f64) -> (f64, f64) {
    (1.0 + rate * (t - J2000 - 0.5), au)
}

unsafe extern "C" fn distance_c(_: *mut c_void, t: f64, out: *mut f64) -> i32 {
    // SAFETY: the library passes a writable value.
    unsafe { out.write(distance(t)) };
    0
}

/// The context holds the right ascension rate and the distance.
unsafe extern "C" fn place_c(ctx: *mut c_void, t: f64, out: *mut capi::RmSkySkyPosition) -> i32 {
    // SAFETY: the context is the pair of the test.
    let [rate, au] = unsafe { *ctx.cast::<[f64; 2]>() };
    let (right_ascension, distance) = place(t, rate, au);
    let value = capi::RmSkySkyPosition {
        right_ascension,
        declination: 0.0,
        distance,
    };
    // SAFETY: the library passes a writable `out`.
    unsafe { out.write(value) };
    0
}

#[test]
#[rustfmt::skip]
fn apsides_agree_with_rust() {
    let (mean_anomaly, mean_motion, semi_major_axis, eccentricity) = (0.25, 0.0172, 1.5, 0.1);
    let c_orbit = capi::RmSkyOrbit { epoch_jd_tt: J2000, mean_anomaly, mean_motion, semi_major_axis, eccentricity };
    let orbit = core_events::Orbit { epoch_jd_tt: J2000, mean_anomaly, mean_motion, semi_major_axis, eccentricity };
    let mut out = capi::RmSkyApsisEvent { jd_tt: 0.0, distance: 0.0 };
    let bits = |jd_tt: f64, distance: f64| [jd_tt.to_bits(), distance.to_bits()];
    for (code, apsis) in [(0, core_events::Apsis::Perihelion), (1, core_events::Apsis::Aphelion)] {
        let want = core_events::next_apsis_kepler(J2000, apsis, &orbit).unwrap();
        // SAFETY: `out` is writable and a null detail is allowed.
        let status = unsafe { capi::rm_sky_next_apsis_kepler(J2000, code, c_orbit, &raw mut out, null_mut()) };
        assert_eq!((status, bits(out.jd_tt, out.distance)), (0, bits(want.jd_tt, want.distance)));
    }
    let want = core_events::next_apsis_search(J2000, core_events::Apsis::Perihelion, 5.0, |t| Ok(distance(t))).unwrap();
    let mut search = |callback: capi::RmSkyDistanceFn| {
        // SAFETY: the callback ignores its context, a null one is reported and `out` is writable.
        let status = unsafe { capi::rm_sky_next_apsis_search(J2000, 0, 5.0, callback, null_mut(), &raw mut out, null_mut()) };
        (status, bits(out.jd_tt, out.distance))
    };
    assert_eq!(search(Some(distance_c)), (0, bits(want.jd_tt, want.distance)));
    assert_eq!(search(None).0, 4 + 256 * 4);
    // SAFETY: `out` is writable.
    let status = unsafe { capi::rm_sky_next_apsis_kepler(J2000, 2, c_orbit, &raw mut out, null_mut()) };
    assert_eq!(status, 1 + 256 * 2);
}

#[test]
#[rustfmt::skip]
fn transit_agrees_with_rust() {
    let (jd_tt_start, jd_tt_end, sun_radius_km, planet_radius_km) = (J2000, J2000 + 1.0, 700_000.0, 6_000.0);
    let body = |rate, au| move |t| {
        let (right_ascension, distance) = place(t, rate, au);
        Ok(core_events::SkyPosition { right_ascension, declination: 0.0, distance })
    };
    let query = core_events::TransitQuery { jd_tt_start, jd_tt_end, sun_radius_km, planet_radius_km };
    let want = core_events::planet_transit_search(&query, body(0.0, 1.0), body(0.02, 0.3)).unwrap().unwrap();
    let query = capi::RmSkyTransitQuery { jd_tt_start, jd_tt_end, sun_radius_km, planet_radius_km };
    let (mut sun, mut planet) = ([0.0_f64, 1.0], [0.02_f64, 0.3]);
    let mut out = capi::RmSkyTransit::from(None);
    // SAFETY: each context is a pair for `place_c` and `out` is writable.
    let status = unsafe {
        capi::rm_sky_planet_transit_search(query, Some(place_c), (&raw mut sun).cast(), Some(place_c), (&raw mut planet).cast(), &raw mut out, null_mut())
    };
    assert_eq!((status, out.found, out.has_interior), (0, 1, 1));
    let (second, third) = want.interior.unwrap();
    let got = [out.exterior_ingress, out.interior_ingress, out.greatest, out.interior_egress, out.exterior_egress, out.min_separation];
    let expected = [want.exterior_ingress, second, want.greatest, third, want.exterior_egress, want.min_separation];
    assert_eq!(got.map(f64::to_bits), expected.map(f64::to_bits));
}
