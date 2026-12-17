//! The C functions of the planet events agree bit for bit with the Rust core.
use core::f64::consts::TAU;
use core::ffi::c_void;

use ricemath_sky::planet_events::{
    Apsis, Orbit, SkyPosition, TransitQuery, next_apsis_kepler, next_apsis_search,
    planet_transit_search,
};
use ricemath_sky_capi::*;

const T0: f64 = 2_451_600.25;
const MID: f64 = 2_458_800.3;
const RATE: f64 = 0.02;
const SUN_KM: f64 = 700_000.0;
const PLANET_KM: f64 = 6_000.0;

fn detail() -> RmSkyErrorDetail {
    // SAFETY: the detail struct is plain data; zero is a valid value of every field.
    unsafe { core::mem::zeroed() }
}

fn distance_of(t: f64) -> f64 {
    1.0 - 0.1 * (TAU * (t - T0) / 100.0).cos()
}

unsafe extern "C" fn dist_cb(_ctx: *mut c_void, t: f64, out: *mut f64) -> i32 {
    // SAFETY: the library gives a writable double.
    unsafe { out.write(distance_of(t)) };
    0
}

unsafe extern "C" fn failing_dist(_ctx: *mut c_void, _t: f64, _out: *mut f64) -> i32 {
    7
}

unsafe extern "C" fn sun_cb(_ctx: *mut c_void, _t: f64, out: *mut RmSkySkyPosition) -> i32 {
    // SAFETY: the library gives a writable state.
    unsafe {
        out.write(RmSkySkyPosition {
            right_ascension: 0.0,
            declination: 0.0,
            distance: 1.0,
        });
    }
    0
}

unsafe extern "C" fn planet_cb(ctx: *mut c_void, t: f64, out: *mut RmSkySkyPosition) -> i32 {
    // SAFETY: the tests pass a pointer to a live f64 (the parallel) as ctx.
    let b = unsafe { *ctx.cast::<f64>() };
    // SAFETY: the library gives a writable state.
    unsafe {
        out.write(RmSkySkyPosition {
            right_ascension: (-RATE * (t - MID)).rem_euclid(TAU),
            declination: b,
            distance: 0.7,
        });
    }
    0
}

// Given a two-body orbit, when both apsides are asked, then C equals the core bit for bit.
#[test]
fn kepler_matches_core() {
    let o = Orbit {
        epoch_jd_tt: T0,
        mean_anomaly: 0.0,
        mean_motion: TAU / 87.969,
        semi_major_axis: 0.387,
        eccentricity: 0.2056,
    };
    for (code, kind) in [(0, Apsis::Perihelion), (1, Apsis::Aphelion)] {
        let want = next_apsis_kepler(T0 + 1.0, kind, &o).unwrap();
        let mut out = RmSkyApsisEvent {
            jd_tt: 0.0,
            distance: 0.0,
        };
        let mut d = detail();
        // SAFETY: output and detail are separate writable locals.
        let c = unsafe {
            rm_sky_next_apsis_kepler(
                T0 + 1.0,
                code,
                T0,
                0.0,
                TAU / 87.969,
                0.387,
                0.2056,
                &raw mut out,
                &raw mut d,
            )
        };
        assert_eq!(c, 0);
        assert_eq!(out.jd_tt.to_bits(), want.jd_tt.to_bits());
        assert_eq!(out.distance.to_bits(), want.distance.to_bits());
    }
}

// Given bad inputs, when called, then the code names the input and the output is untouched.
#[test]
fn kepler_errors() {
    let mut out = RmSkyApsisEvent {
        jd_tt: -1.0,
        distance: -1.0,
    };
    let mut d = detail();
    // SAFETY: output and detail are separate writable locals.
    let c = unsafe {
        rm_sky_next_apsis_kepler(T0, 2, T0, 0.0, 0.07, 0.387, 0.2, &raw mut out, &raw mut d)
    };
    assert_eq!(c, 1 + 256 * 2);
    assert_eq!(out.jd_tt, -1.0);
    // SAFETY: a null output is allowed.
    let c = unsafe {
        rm_sky_next_apsis_kepler(
            T0,
            0,
            T0,
            0.0,
            0.07,
            0.387,
            0.2,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(c % 256, RM_SKY_NULL_POINTER);
}

// Given a distance callback, when searched, then C equals the core; a failing callback fails.
#[test]
fn search_matches_core() {
    for (code, kind) in [(0, Apsis::Perihelion), (1, Apsis::Aphelion)] {
        let want = next_apsis_search(T0 + 1.0, kind, 5.0, |t| Ok(distance_of(t))).unwrap();
        let mut out = RmSkyApsisEvent {
            jd_tt: 0.0,
            distance: 0.0,
        };
        // SAFETY: output is a writable local; detail may be null.
        let c = unsafe {
            rm_sky_next_apsis_search(
                T0 + 1.0,
                code,
                5.0,
                Some(dist_cb),
                core::ptr::null_mut(),
                &raw mut out,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(c, 0);
        assert_eq!(out.jd_tt.to_bits(), want.jd_tt.to_bits());
        assert_eq!(out.distance.to_bits(), want.distance.to_bits());
    }
    let mut out = RmSkyApsisEvent {
        jd_tt: -1.0,
        distance: -1.0,
    };
    let mut d = detail();
    // SAFETY: output and detail are separate writable locals.
    let c = unsafe {
        rm_sky_next_apsis_search(
            T0,
            0,
            5.0,
            Some(failing_dist),
            core::ptr::null_mut(),
            &raw mut out,
            &raw mut d,
        )
    };
    assert_ne!(c, 0);
    assert_eq!(out.jd_tt, -1.0);
    // SAFETY: a missing callback is checked.
    let c = unsafe {
        rm_sky_next_apsis_search(
            T0,
            0,
            5.0,
            None,
            core::ptr::null_mut(),
            &raw mut out,
            &raw mut d,
        )
    };
    assert_eq!((c, d.code), (1284, 1284));
}

fn transit(
    b: f64,
) -> (
    i32,
    RmSkyTransit,
    Result<Option<ricemath_sky::planet_events::Transit>, ricemath_sky::Error>,
) {
    let mut b = b;
    let q = TransitQuery {
        jd_tt_start: MID - 0.9,
        jd_tt_end: MID + 1.1,
        sun_radius_km: SUN_KM,
        planet_radius_km: PLANET_KM,
    };
    let bb = b;
    let want = planet_transit_search(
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
                right_ascension: (-RATE * (t - MID)).rem_euclid(TAU),
                declination: bb,
                distance: 0.7,
            })
        },
    );
    let mut out = RmSkyTransit::from(None);
    // SAFETY: ctx points to a live f64; output is a writable local; detail may be null.
    let c = unsafe {
        rm_sky_planet_transit_search(
            q.jd_tt_start,
            q.jd_tt_end,
            SUN_KM,
            PLANET_KM,
            Some(sun_cb),
            Some(planet_cb),
            (&raw mut b).cast::<c_void>(),
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    (c, out, want)
}

// Given a transit, a graze and a miss, when searched, then C equals the core.
#[test]
fn transit_matches_core() {
    let (c, out, want) = transit(0.002);
    let w = want.unwrap().unwrap();
    let (i, e) = w.interior.unwrap();
    assert_eq!((c, out.has_transit, out.has_interior), (0, 1, 1));
    assert_eq!(out.exterior_ingress.to_bits(), w.exterior_ingress.to_bits());
    assert_eq!(out.interior_ingress.to_bits(), i.to_bits());
    assert_eq!(out.greatest.to_bits(), w.greatest.to_bits());
    assert_eq!(out.interior_egress.to_bits(), e.to_bits());
    assert_eq!(out.exterior_egress.to_bits(), w.exterior_egress.to_bits());
    assert_eq!(out.min_separation.to_bits(), w.min_separation.to_bits());

    let graze = (SUN_KM / 149_597_870.7).asin();
    let (c, out, want) = transit(graze);
    assert!(want.unwrap().unwrap().interior.is_none());
    assert_eq!((c, out.has_transit, out.has_interior), (0, 1, 0));
    assert!(out.interior_ingress.is_nan() && out.interior_egress.is_nan());

    let (c, out, want) = transit(0.02);
    assert!(want.unwrap().is_none());
    assert_eq!((c, out.has_transit), (0, 0));
    assert!(out.greatest.is_nan());
}

// Given a bad window or a missing callback, when called, then it fails and writes nothing.
#[test]
fn transit_errors() {
    let mut out = RmSkyTransit::from(None);
    out.has_transit = 9;
    let mut d = detail();
    // SAFETY: output and detail are separate writable locals.
    let c = unsafe {
        rm_sky_planet_transit_search(
            MID,
            MID - 1.0,
            SUN_KM,
            PLANET_KM,
            Some(sun_cb),
            Some(sun_cb),
            core::ptr::null_mut(),
            &raw mut out,
            &raw mut d,
        )
    };
    assert_eq!(c % 256, RM_SKY_INVALID_INPUT);
    assert_eq!(out.has_transit, 9);
    // SAFETY: a missing callback is checked.
    let c = unsafe {
        rm_sky_planet_transit_search(
            MID,
            MID + 1.0,
            SUN_KM,
            PLANET_KM,
            Some(sun_cb),
            None,
            core::ptr::null_mut(),
            &raw mut out,
            &raw mut d,
        )
    };
    assert_eq!((c, d.code), (1284, 1284));
    assert_eq!(out.has_transit, 9);
}
