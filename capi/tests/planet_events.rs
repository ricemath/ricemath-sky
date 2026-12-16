//! Given each built planet function, when called through the C boundary, then it agrees with Rust
//! bit for bit, and a bad call gives the error code of its argument.

use core::ffi::c_void;
use core::ptr::null_mut;

use ricemath_sky::planet_events as core_events;
use ricemath_sky_capi as capi;

const J2000: f64 = 2_451_545.0;

fn distance(t: f64) -> f64 {
    1.0 + 0.001 * (t - J2000 - 30.0) * (t - J2000 - 30.0)
}

fn place(t: f64, rate: f64, au: f64) -> core_events::SkyPosition {
    core_events::SkyPosition {
        right_ascension: 1.0 + rate * (t - J2000 - 0.5),
        declination: 0.0,
        distance: au,
    }
}

unsafe extern "C" fn distance_c(_: *mut c_void, t: f64, out: *mut f64) -> i32 {
    // SAFETY: the library passes a writable value.
    unsafe { out.write(distance(t)) };
    0
}

unsafe fn write_place(out: *mut capi::RmSkySkyPosition, p: core_events::SkyPosition) -> i32 {
    // SAFETY: the library passes a writable position.
    unsafe {
        out.write(capi::RmSkySkyPosition {
            right_ascension: p.right_ascension,
            declination: p.declination,
            distance: p.distance,
        });
    }
    0
}

unsafe extern "C" fn sun_c(_: *mut c_void, t: f64, out: *mut capi::RmSkySkyPosition) -> i32 {
    // SAFETY: `out` comes from the library.
    unsafe { write_place(out, place(t, 0.0, 1.0)) }
}

unsafe extern "C" fn planet_c(_: *mut c_void, t: f64, out: *mut capi::RmSkySkyPosition) -> i32 {
    // SAFETY: `out` comes from the library.
    unsafe { write_place(out, place(t, 0.02, 0.3)) }
}

#[test]
fn apsides_agree_with_rust() {
    let c_orbit = capi::RmSkyOrbit {
        epoch_jd_tt: J2000,
        mean_anomaly: 0.25,
        mean_motion: 0.0172,
        semi_major_axis: 1.5,
        eccentricity: 0.1,
    };
    let orbit = core_events::Orbit {
        epoch_jd_tt: J2000,
        mean_anomaly: 0.25,
        mean_motion: 0.0172,
        semi_major_axis: 1.5,
        eccentricity: 0.1,
    };
    let mut out = capi::RmSkyApsisEvent {
        jd_tt: 0.0,
        distance: 0.0,
    };
    for (code, apsis) in [
        (0, core_events::Apsis::Perihelion),
        (1, core_events::Apsis::Aphelion),
    ] {
        let want = core_events::next_apsis_kepler(J2000, apsis, &orbit).unwrap();
        // SAFETY: `out` is writable and a null detail is allowed.
        let status = unsafe {
            capi::rm_sky_next_apsis_kepler(J2000, code, c_orbit, &raw mut out, null_mut())
        };
        assert_eq!(status, 0);
        assert_eq!(out.jd_tt.to_bits(), want.jd_tt.to_bits());
        assert_eq!(out.distance.to_bits(), want.distance.to_bits());
    }
    let apsis = core_events::Apsis::Perihelion;
    let want = core_events::next_apsis_search(J2000, apsis, 5.0, |t| Ok(distance(t))).unwrap();
    // SAFETY: the callback ignores its context and `out` is writable.
    let status = unsafe {
        capi::rm_sky_next_apsis_search(
            J2000,
            0,
            5.0,
            Some(distance_c),
            null_mut(),
            &raw mut out,
            null_mut(),
        )
    };
    assert_eq!(status, 0);
    assert_eq!(out.jd_tt.to_bits(), want.jd_tt.to_bits());
    assert_eq!(out.distance.to_bits(), want.distance.to_bits());
    // SAFETY: a null callback is reported, not called.
    let status = unsafe {
        capi::rm_sky_next_apsis_search(J2000, 0, 5.0, None, null_mut(), &raw mut out, null_mut())
    };
    assert_eq!(status, 4 + 256 * 4);
    // SAFETY: `out` is writable.
    let status =
        unsafe { capi::rm_sky_next_apsis_kepler(J2000, 2, c_orbit, &raw mut out, null_mut()) };
    assert_eq!(status, 1 + 256 * 2);
}

#[test]
fn transit_agrees_with_rust() {
    let query = capi::RmSkyTransitQuery {
        jd_tt_start: J2000,
        jd_tt_end: J2000 + 1.0,
        sun_radius_km: 700_000.0,
        planet_radius_km: 6_000.0,
    };
    let want = core_events::planet_transit_search(
        &core_events::TransitQuery {
            jd_tt_start: J2000,
            jd_tt_end: J2000 + 1.0,
            sun_radius_km: 700_000.0,
            planet_radius_km: 6_000.0,
        },
        |t| Ok(place(t, 0.0, 1.0)),
        |t| Ok(place(t, 0.02, 0.3)),
    )
    .unwrap()
    .unwrap();
    let mut out = capi::RmSkyTransit::from(None);
    // SAFETY: the callbacks ignore their contexts and `out` is writable.
    let status = unsafe {
        capi::rm_sky_planet_transit_search(
            query,
            Some(sun_c),
            null_mut(),
            Some(planet_c),
            null_mut(),
            &raw mut out,
            null_mut(),
        )
    };
    assert_eq!((status, out.found, out.has_interior), (0, 1, 1));
    let (second, third) = want.interior.unwrap();
    let got = [
        out.exterior_ingress,
        out.interior_ingress,
        out.greatest,
        out.interior_egress,
        out.exterior_egress,
        out.min_separation,
    ];
    let expected = [
        want.exterior_ingress,
        second,
        want.greatest,
        third,
        want.exterior_egress,
        want.min_separation,
    ];
    assert_eq!(got.map(f64::to_bits), expected.map(f64::to_bits));
}
