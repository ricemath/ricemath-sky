//! Planet apsides and planetary transits.
//!
//! Reference values are closed forms evaluated here, not output of the crate: Kepler's equation
//! `M = E - e sin E` with `r = a (1 - e cos E)` (solved by Newton iteration), and the right
//! spherical triangle `cos sep = cos b cos x` of a planet on the parallel `b` passing a Sun fixed
//! on the equator. No real ephemeris is compared (the crate has no planet theory).

use core::f64::consts::{PI, TAU};

use ricemath_sky::Error;
use ricemath_sky::planet_events::{
    Apsis, Orbit, SkyPosition, TransitQuery, next_apsis_kepler, next_apsis_search,
    planet_transit_search,
};

const T0: f64 = 2_451_600.25;

fn orbit(a: f64, e: f64, period: f64) -> Orbit {
    Orbit {
        epoch_jd_tt: T0,
        mean_anomaly: 0.0,
        mean_motion: TAU / period,
        semi_major_axis: a,
        eccentricity: e,
    }
}

/// The distance of the two-body orbit with perihelion at `T0`.
fn radius(a: f64, e: f64, period: f64, jd: f64) -> f64 {
    let m = TAU * ((jd - T0) / period).rem_euclid(1.0);
    let mut x = if e > 0.8 { PI } else { m };
    for _ in 0..60 {
        x -= (x - e * x.sin() - m) / (1.0 - e * x.cos());
    }
    a * (1.0 - e * x.cos())
}

#[test]
fn kepler_apsides_match_the_closed_form() {
    let (a, e, p) = (0.387, 0.2056, 87.969);
    let o = orbit(a, e, p);
    let peri = next_apsis_kepler(T0 + 1.0, Apsis::Perihelion, &o).unwrap();
    assert!((peri.jd_tt - (T0 + p)).abs() < 1e-8);
    assert!((peri.distance - a * (1.0 - e)).abs() < 1e-15);
    let ap = next_apsis_kepler(T0 + 1.0, Apsis::Aphelion, &o).unwrap();
    assert!((ap.jd_tt - (T0 + p / 2.0)).abs() < 1e-8);
    assert!((ap.distance - a * (1.0 + e)).abs() < 1e-15);
    let before = next_apsis_kepler(T0 - 10.0, Apsis::Perihelion, &o).unwrap();
    assert!((before.jd_tt - T0).abs() < 1e-8);
}

#[test]
fn search_apsides_match_the_closed_form() {
    for (a, e, p, step) in [
        (0.387, 0.2056, 87.969, 5.0),
        (1.0, 0.0167, 365.26, 10.0),
        (30.07, 0.009, 60_190.0, 500.0),
    ] {
        for (kind, phase, r) in [
            (Apsis::Perihelion, 1.0, a * (1.0 - e)),
            (Apsis::Aphelion, 0.5, a * (1.0 + e)),
        ] {
            let got = next_apsis_search(T0 + 1.0, kind, step, |t| Ok(radius(a, e, p, t))).unwrap();
            let want = T0 + phase * p;
            assert!(
                (got.jd_tt - want).abs() < 2e-7 * p + 1e-4,
                "{p} {}",
                got.jd_tt - want
            );
            assert!((got.distance - r).abs() < 1e-12 * a);
        }
    }
}

#[test]
fn search_finds_an_apsis_at_the_start_time() {
    let f = |t| Ok(radius(1.0, 0.1, 100.0, t));
    let got = next_apsis_search(T0 - 0.001, Apsis::Perihelion, 3.0, f).unwrap();
    assert!((got.jd_tt - T0).abs() < 1e-4);
}

#[test]
fn apsis_inputs_are_checked() {
    let good = orbit(1.0, 0.1, 100.0);
    let name = |r: Result<ricemath_sky::planet_events::ApsisEvent, Error>| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("{other:?}"),
    };
    let k = |jd, o: Orbit| name(next_apsis_kepler(jd, Apsis::Aphelion, &o));
    assert_eq!(k(f64::NAN, good), "jd_tt");
    let bad = |o| k(T0, o);
    assert_eq!(
        bad(Orbit {
            eccentricity: 1.0,
            ..good
        }),
        "eccentricity"
    );
    assert_eq!(
        bad(Orbit {
            mean_motion: 0.0,
            ..good
        }),
        "mean_motion"
    );
    assert_eq!(
        bad(Orbit {
            semi_major_axis: -1.0,
            ..good
        }),
        "semi_major_axis"
    );
    assert_eq!(
        bad(Orbit {
            mean_anomaly: f64::INFINITY,
            ..good
        }),
        "mean_anomaly"
    );
    let s = next_apsis_search(T0, Apsis::Aphelion, 0.0, |_| Ok(1.0));
    assert_eq!(name(s), "step_days");
    let flat = next_apsis_search(T0, Apsis::Aphelion, 1.0, |_| Ok(1.0));
    assert!(matches!(flat, Err(Error::NoConvergence { .. })));
    let nan = next_apsis_search(T0, Apsis::Aphelion, 1.0, |_| Ok(f64::NAN));
    assert!(matches!(nan, Err(Error::NoValue { .. })));
}

const AU_KM: f64 = 149_597_870.7;
const SUN_KM: f64 = 700_000.0;
const PLANET_KM: f64 = 6_000.0;
const RATE: f64 = 0.02; // radians of right ascension per day
const MID: f64 = 2_458_800.3;

/// The Sun fixed on the equator at 1 au.
fn sun() -> impl Fn(f64) -> Result<SkyPosition, Error> {
    |_| {
        Ok(SkyPosition {
            right_ascension: 0.0,
            declination: 0.0,
            distance: 1.0,
        })
    }
}

/// A planet at 0.7 au on the parallel `b`, crossing right ascension 0 (= 2 pi) at `MID`.
fn planet(b: f64, distance: f64) -> impl Fn(f64) -> Result<SkyPosition, Error> {
    move |t| {
        Ok(SkyPosition {
            right_ascension: (-RATE * (t - MID)).rem_euclid(TAU),
            declination: b,
            distance,
        })
    }
}

fn query() -> TransitQuery {
    TransitQuery {
        jd_tt_start: MID - 0.9,
        jd_tt_end: MID + 1.1,
        sun_radius_km: SUN_KM,
        planet_radius_km: PLANET_KM,
    }
}

#[test]
fn transit_contacts_match_the_spherical_triangle() {
    let b: f64 = 0.002;
    let s = (SUN_KM / AU_KM).asin();
    let p = (PLANET_KM / (0.7 * AU_KM)).asin();
    let half = |r: f64| (r.cos() / b.cos()).acos() / RATE;
    let got = planet_transit_search(&query(), sun(), planet(b, 0.7))
        .unwrap()
        .unwrap();
    assert!((got.greatest - MID).abs() < 1e-4);
    assert!((got.min_separation - b).abs() < 1e-10);
    assert!((got.exterior_ingress - (MID - half(s + p))).abs() < 1e-6);
    assert!((got.exterior_egress - (MID + half(s + p))).abs() < 1e-6);
    let (i, e) = got.interior.unwrap();
    assert!((i - (MID - half(s - p))).abs() < 1e-6);
    assert!((e - (MID + half(s - p))).abs() < 1e-6);
}

#[test]
fn grazing_transit_has_no_interior_contacts_and_misses_are_none() {
    let s = (SUN_KM / AU_KM).asin();
    let graze = planet_transit_search(&query(), sun(), planet(s, 0.7))
        .unwrap()
        .unwrap();
    assert!(graze.interior.is_none());
    assert!(graze.exterior_ingress < graze.greatest && graze.greatest < graze.exterior_egress);
    let miss = planet_transit_search(&query(), sun(), planet(0.02, 0.7)).unwrap();
    assert!(miss.is_none());
    // Behind the Sun: a superior conjunction is not a transit.
    let behind = planet_transit_search(&query(), sun(), planet(0.0, 1.4)).unwrap();
    assert!(behind.is_none());
}

#[test]
fn transit_inputs_and_window_are_checked() {
    let run = |q: TransitQuery| planet_transit_search(&q, sun(), planet(0.0, 0.7));
    let name = |q| match run(q) {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("{other:?}"),
    };
    let q = query();
    assert_eq!(
        name(TransitQuery {
            jd_tt_start: f64::NAN,
            ..q
        }),
        "jd_tt_start"
    );
    assert_eq!(
        name(TransitQuery {
            jd_tt_end: q.jd_tt_start,
            ..q
        }),
        "jd_tt_end"
    );
    assert_eq!(
        name(TransitQuery {
            sun_radius_km: 0.0,
            ..q
        }),
        "sun_radius_km"
    );
    assert_eq!(
        name(TransitQuery {
            planet_radius_km: -1.0,
            ..q
        }),
        "planet_radius_km"
    );
    // The window ends before the last contact.
    let cut = run(TransitQuery {
        jd_tt_end: MID + 0.05,
        ..q
    });
    assert!(matches!(cut, Err(Error::NoValue { .. })));
    // The window ends before the closest approach: no transit is reported.
    let early = run(TransitQuery {
        jd_tt_end: MID - 0.5,
        ..q
    });
    assert_eq!(early, Ok(None));
}
