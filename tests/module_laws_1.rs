//! Laws with a fixed seed for the six modules: `constellations`, `moon_events`, `planet_events`, `refraction`, `riseset` and `sun_events`.
#![cfg(test)]

use core::f64::consts::{FRAC_PI_2, PI, TAU};
use ricemath_sky::constellations::{
    ConstellationBoundary, JD_B1875, constellation_at, constellation_at_b1875,
};
use ricemath_sky::planet_events::{
    Apsis, Orbit, SkyPosition, TransitQuery, next_apsis_kepler, next_apsis_search,
    planet_transit_search,
};
use ricemath_sky::refraction::{refraction_from_apparent, refraction_from_true};
use ricemath_sky::sun::sun_position;
use ricemath_sky::sun_events::{equinox_solstice, next_solar_longitude};
use ricemath_sky::{BodyState, Twilight, moon_rise_set, rise_transit_set, sun_rise_set, twilight};

const CASES: u32 = 2000;
const T2000: f64 = 2_451_545.0;

const MODULES: [&str; 6] = [
    "constellations",
    "moon_events",
    "planet_events",
    "refraction",
    "riseset",
    "sun_events",
];

#[test]
fn each_listed_module_has_a_law_or_a_reason() {
    let text = include_str!("module_laws_1.rs");
    for module in MODULES {
        let has_test = text.contains(&format!("\nfn {module}_"));
        let has_reason = text.lines().any(|line| {
            line.starts_with(&format!("// no law: {module} | "))
                || line.starts_with(&format!("// law elsewhere: {module} | "))
        });
        assert!(has_test || has_reason, "{module}: no law and no reason");
    }
}

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs `cases` random cases; the check gets the generator and the case number.
fn law(seed: u64, cases: u32, mut check: impl FnMut(&mut Random, u32)) {
    let mut random = Random(seed);
    for case in 0..cases {
        check(&mut random, case);
    }
}

fn row(ra_low: f64, ra_high: f64, dec_low: f64, name: [u8; 3]) -> ConstellationBoundary {
    ConstellationBoundary {
        ra_low,
        ra_high,
        dec_low,
        abbreviation: name,
    }
}

// Tolerance source: none needed for the label (exact value); the precession at the epoch B1875.0 is
// the identity, so the two lookups agree except within 1e-9 rad of a row edge, which the random
// inputs avoid (edges at 3.0 rad, 1.0 rad and -0.5 rad). Runs 2000 cases.
#[test]
fn constellations_at_the_b1875_epoch_both_lookups_agree() {
    let table = [
        row(0.0, TAU, 1.0, *b"Cap"),
        row(0.0, 3.0, -0.5, *b"Eas"),
        row(3.0, TAU, -0.5, *b"Wes"),
        row(0.0, TAU, -FRAC_PI_2, *b"Sou"),
    ];
    law(0x00C0_FFEE_0001, CASES, |r, case| {
        let ra = r.number(0.0, TAU);
        let dec = r.number(-FRAC_PI_2, FRAC_PI_2);
        let near_edge = |v: f64, e: f64| (v - e).abs() < 1e-6;
        if near_edge(ra, 3.0) || near_edge(dec, 1.0) || near_edge(dec, -0.5) {
            return;
        }
        let a = constellation_at_b1875(ra, dec, &table).unwrap();
        let b = constellation_at(ra, dec, JD_B1875, &table).unwrap();
        assert_eq!(a, b, "case {case}: ra {ra:e} dec {dec:e}");
        // The last row covers the whole sky, so a label always exists.
        assert!(
            a.is_some(),
            "case {case}: ra {ra:e} dec {dec:e} has no label"
        );
    });
}

// Tolerance source: the day events are bisected to 2^-30 day (docs/methods/sun_events.md); the
// bound of 1e-6 day is far above that. Moon: 25 hourly samples in the day (docs/methods/moon_events.md).
// Runs 2000 cases of one call each.
#[test]
fn moon_events_lie_in_the_day() {
    law(0x00C0_FFEE_0002, CASES, |r, case| {
        let start = (r.number(T2000 - 20_000.0, T2000 + 20_000.0)).floor() - 0.5;
        let lat = r.number(-1.0, 1.0);
        let lon = r.number(-PI, PI);
        let ev = moon_rise_set(start, 69.0, lat, lon).unwrap();
        for (name, t) in [("rise", ev.rise), ("transit", ev.transit), ("set", ev.set)] {
            if let Some(t) = t {
                assert!(
                    t >= start - 1e-6 && t <= start + 1.0 + 1e-6,
                    "case {case}: {name} {t} outside day {start} lat {lat:e} lon {lon:e}"
                );
            }
        }
    });
}

fn orbit(r: &mut Random) -> (f64, Orbit) {
    let start = r.number(T2000 - 5_000.0, T2000 + 5_000.0);
    let o = Orbit {
        epoch_jd_tt: r.number(T2000 - 5_000.0, T2000 + 5_000.0),
        mean_anomaly: r.number(-10.0, 10.0),
        mean_motion: r.number(0.005, 0.2),
        semi_major_axis: r.number(0.4, 30.0),
        eccentricity: r.number(0.0, 0.9),
    };
    (start, o)
}

// Tolerance source: docs/methods/planet_events.md (closed form: distance a(1 -/+ e)); the time
// rounding is about 1e-9 day relative to 1e5 day, so 1e-6 day. Runs 2000 cases of one call each.
#[test]
fn planet_events_kepler_apsis_is_in_the_next_period_with_closed_form_distance() {
    law(0x00C0_FFEE_0003, CASES, |r, case| {
        let (start, o) = orbit(r);
        let period = TAU / o.mean_motion;
        let e = o.eccentricity;
        for (apsis, anomaly, dist) in [
            (Apsis::Perihelion, 0.0, o.semi_major_axis * (1.0 - e)),
            (Apsis::Aphelion, PI, o.semi_major_axis * (1.0 + e)),
        ] {
            let ev = next_apsis_kepler(start, apsis, &o).unwrap();
            assert!(
                ev.jd_tt >= start - 1e-6 && ev.jd_tt <= start + period + 1e-6,
                "case {case}: apsis {} not in [{start}, +{period}]",
                ev.jd_tt
            );
            assert!(
                (ev.distance - dist).abs() <= 1e-12 * dist,
                "case {case}: distance"
            );
            let m = o.mean_anomaly + o.mean_motion * (ev.jd_tt - o.epoch_jd_tt) - anomaly;
            let turns = (m / TAU).round();
            assert!(
                (m - turns * TAU).abs() <= 1e-6 * o.mean_motion + 1e-9,
                "case {case}: anomaly {m:e}"
            );
        }
    });
}

// Tolerance source: the golden-section search finds the extremum of a smooth function; near the
// minimum the distance is flat, so the distance (not the time) agrees to 1e-7 relative.
// 200 cases because each search samples the function many times.
#[test]
fn planet_events_search_finds_the_kepler_distance_of_a_cosine_orbit() {
    law(0x00C0_FFEE_0004, 200, |r, case| {
        let (start, mut o) = orbit(r);
        o.mean_anomaly = 0.0;
        o.mean_motion = r.number(0.01, 0.1);
        let (a, e, n, t0) = (
            o.semi_major_axis,
            o.eccentricity,
            o.mean_motion,
            o.epoch_jd_tt,
        );
        let period = TAU / n;
        for (apsis, dist) in [
            (Apsis::Perihelion, a * (1.0 - e)),
            (Apsis::Aphelion, a * (1.0 + e)),
        ] {
            let ev = next_apsis_search(start, apsis, period / 20.0, |t| {
                Ok(a * (1.0 - e * libm::cos(n * (t - t0))))
            })
            .unwrap();
            assert!(
                (ev.distance - dist).abs() <= 1e-7 * dist,
                "case {case}: distance {} not {dist}",
                ev.distance
            );
        }
    });
}

// Tolerance source: the transit example of the function (1e-4 day for the greatest time, from
// 400 samples and a golden-section search). A planet crossing the centre of the Sun at a random
// time gives that time and a separation of about 0. 200 cases: each call takes many evaluations.
#[test]
fn planet_events_transit_search_finds_a_central_crossing() {
    law(0x00C0_FFEE_0005, 200, |r, case| {
        let start = r.number(T2000 - 3_000.0, T2000 + 3_000.0);
        let cross = start + r.number(1.0, 3.0);
        let rate = r.number(0.01, 0.05);
        let query = TransitQuery {
            jd_tt_start: start,
            jd_tt_end: start + 4.0,
            sun_radius_km: 696_000.0,
            planet_radius_km: 6_000.0,
        };
        let place = |ra, distance| SkyPosition {
            right_ascension: ra,
            declination: 0.0,
            distance,
        };
        let transit = planet_transit_search(
            &query,
            |_| Ok(place(1.0, 1.0)),
            |t| Ok(place(1.0 + rate * (t - cross), 0.3)),
        )
        .unwrap()
        .unwrap_or_else(|| panic!("case {case}: no transit, cross {cross}"));
        assert!(
            (transit.greatest - cross).abs() < 1e-4,
            "case {case}: greatest {}",
            transit.greatest
        );
        assert!(
            transit.min_separation.abs() < 1e-6,
            "case {case}: separation"
        );
        assert!(
            transit.exterior_ingress < transit.greatest
                && transit.greatest < transit.exterior_egress
        );
    });
}

// Tolerance source: the scale factor k = (P / 1010) * (283 / (273 + T)) of docs/methods/refraction.md;
// the factor is exact up to rounding, so 1e-12 relative. Runs 2000 cases.
#[test]
fn refraction_scales_linearly_with_pressure_and_is_zero_without_air() {
    law(0x00C0_FFEE_0006, CASES, |r, case| {
        let h = r.number(-0.03, FRAC_PI_2);
        let p = r.number(1.0, 1_100.0);
        let t = r.number(-60.0, 50.0);
        for f in [refraction_from_apparent, refraction_from_true] {
            let one = f(h, p, t).unwrap();
            let two = f(h, 2.0 * p, t).unwrap();
            assert!(
                (two - 2.0 * one).abs() <= 1e-12 * one.abs() + 1e-18,
                "case {case}: h {h:e} p {p:e} t {t:e}"
            );
            assert!(f(h, 0.0, t).unwrap().abs() <= 1e-18, "case {case}: no air");
            assert!(one >= 0.0, "case {case}: negative refraction");
        }
    });
}

// Tolerance source: the two fits (Bennett and Saemundsson, docs/methods/refraction.md) are
// inverse to a small error; the bound is 0.1 arcminute (2.9e-5 rad) above 0 degrees altitude,
// where the fits are stated to be used. Runs 2000 cases.
#[test]
fn refraction_the_two_forms_are_round_trip_inverses() {
    law(0x00C0_FFEE_0007, CASES, |r, case| {
        let h = r.number(0.0, FRAC_PI_2);
        let (p, t) = (1_010.0, 10.0);
        let lift = refraction_from_true(h, p, t).unwrap();
        let back = refraction_from_apparent(h + lift, p, t).unwrap();
        assert!(
            (back - lift).abs() <= 2.9e-5,
            "case {case}: h {h:e}: {back:e} vs {lift:e}"
        );
    });
}

// Tolerance source: the hour angle is symmetric for a fixed star, and the events are bisected to
// 2^-30 day (docs/methods/sun_events.md, same method); the bound is 1e-7 day. Runs 2000 cases.
#[test]
fn riseset_a_fixed_star_rises_and_sets_symmetrically_about_its_transit() {
    law(0x00C0_FFEE_0008, CASES, |r, case| {
        let start = r.number(T2000 - 1_000.0, T2000 + 1_000.0).floor() - 0.5;
        let ra = r.number(0.0, TAU);
        let dec = r.number(-1.2, 1.2);
        let lat = r.number(-1.2, 1.2);
        let lon = r.number(-PI, PI);
        let ev = rise_transit_set(start, 0.0, lat, lon, |_| {
            Ok(BodyState {
                right_ascension: ra,
                declination: dec,
                standard_altitude: 0.0,
            })
        })
        .unwrap();
        if let (Some(rise), Some(transit), Some(set)) = (ev.rise, ev.transit, ev.set) {
            if rise < transit && transit < set {
                assert!(
                    ((transit - rise) - (set - transit)).abs() <= 1e-7,
                    "case {case}: {rise} {transit} {set} ra {ra:e} dec {dec:e} lat {lat:e} lon {lon:e}"
                );
            }
        }
    });
}

// Tolerance source: the longitude bisection stops at 2^-30 day (docs/methods/sun_events.md);
// the Sun moves at most 0.0173 rad a day, so 1e-7 rad covers it. Runs 2000 cases.
#[test]
fn sun_events_next_solar_longitude_hits_the_target_longitude() {
    law(0x00C0_FFEE_0009, CASES, |r, case| {
        let jd = r.number(T2000 - 20_000.0, T2000 + 20_000.0);
        let target = r.number(0.0, TAU);
        let t = next_solar_longitude(jd, target).unwrap();
        assert!(
            t > jd && t - jd < 367.0,
            "case {case}: {t} not within a year after {jd}"
        );
        let got = sun_position(t).unwrap().apparent_longitude;
        let d = (got - target).rem_euclid(TAU);
        assert!(
            d.min(TAU - d) <= 1e-7,
            "case {case}: longitude {got:e} not {target:e}"
        );
    });
}

// Tolerance source: same as the test above; the years are random whole numbers of the documented
// range of the function (-9999 to 9999), limited to 1000 to 3000 where sun_position is valid.
// Runs 2000 cases.
#[test]
fn sun_events_equinox_solstice_are_ordered_and_on_the_season_longitudes() {
    law(0x00C0_FFEE_000A, CASES, |r, case| {
        let year = 1000 + i32::try_from(r.0 % 2000).unwrap();
        r.number(0.0, 1.0);
        let mut previous = f64::NEG_INFINITY;
        for k in 0..4_u32 {
            let t = equinox_solstice(year, k).unwrap();
            assert!(
                t > previous + 80.0 && t < previous + 100.0 || k == 0,
                "case {case}: year {year} k {k}"
            );
            previous = t;
            let got = sun_position(t).unwrap().apparent_longitude;
            let want = f64::from(k) * FRAC_PI_2;
            let d = (got - want).rem_euclid(TAU);
            assert!(
                d.min(TAU - d) <= 1e-7,
                "case {case}: year {year} k {k}: {got:e}"
            );
        }
    });
}

// Tolerance source: the events are bisected to 2^-30 day (docs/methods/sun_events.md); civil
// twilight uses the depression -6 degrees, so dawn is before sunrise and dusk after sunset; the
// bound for the day window is 1e-6 day. Runs 2000 cases.
#[test]
fn sun_events_twilight_encloses_the_sunrise_and_sunset() {
    law(0x00C0_FFEE_000B, CASES, |r, case| {
        let start = r.number(T2000 - 10_000.0, T2000 + 10_000.0).floor() - 0.5;
        let lat = r.number(-0.9, 0.9);
        let lon = r.number(-PI, PI);
        let sun = sun_rise_set(start, 69.0, lat, lon).unwrap();
        for kind in [Twilight::Civil, Twilight::Nautical] {
            let tw = twilight(start, 69.0, lat, lon, kind).unwrap();
            if let (Some(a), Some(b)) = (tw.rise, sun.rise)
                && (a - b).abs() < 0.5
            {
                // A dawn before the day start belongs to the next day: only close events are compared.
                assert!(a < b + 1e-6, "case {case}: dawn {a} after sunrise {b}");
            }
            if let (Some(a), Some(b)) = (tw.set, sun.set)
                && (a - b).abs() < 0.5
            {
                assert!(a > b - 1e-6, "case {case}: dusk {a} before sunset {b}");
            }
        }
        for t in [sun.rise, sun.transit, sun.set].into_iter().flatten() {
            assert!(
                t >= start - 1e-6 && t <= start + 1.0 + 1e-6,
                "case {case}: {t} outside the day"
            );
        }
    });
}
