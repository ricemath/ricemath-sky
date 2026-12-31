//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_sky::constellations::{
    ConstellationBoundary, constellation_at, constellation_at_b1875,
};
use ricemath_sky::frames::*;
use ricemath_sky::illumination::*;
use ricemath_sky::moon::*;
use ricemath_sky::moon_events::moon_rise_set;
use ricemath_sky::parallax::*;
use ricemath_sky::phases::*;
use ricemath_sky::planet_events::{
    Apsis, Orbit, SkyPosition, TransitQuery, next_apsis_kepler, next_apsis_search,
    planet_transit_search,
};
use ricemath_sky::refraction::*;
use ricemath_sky::riseset::{BodyState, rise_transit_set};
use ricemath_sky::sun::*;
use ricemath_sky::sun_events::*;
use ricemath_sky::time::*;
use ricemath_sky::whole_task::sun_times;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

const JD: f64 = 2_460_000.5;
const DT: f64 = 69.0;
const LAT: f64 = 0.8;
const LON: f64 = 0.3;

#[test]
fn time_functions() {
    sweeps! {
        calendar_date(jd = JD) => calendar_date(jd);
        delta_t(y = 2020.0) => delta_t(y);
        tt_from_ut1(a = JD, b = DT) => tt_from_ut1(a, b);
        ut1_from_tt(a = JD, b = DT) => ut1_from_tt(a, b);
        jd_from_unix(s = 1.6e9) => jd_from_unix(s);
        unix_from_jd(jd = JD) => unix_from_jd(jd);
        day_of_week(jd = JD) => day_of_week(jd);
        julian_day(day = 15.5) => julian_day(2020, 6, day);
    }
    for year in [0, -1, i32::MIN, i32::MAX, 2020] {
        for month in [0, 1, 12, 13, u32::MAX] {
            for day in [0, 1, 31, u32::MAX] {
                run("julian_day", &[], || {
                    julian_day(year, month, f64::from(day))
                });
                run("day_of_year", &[], || day_of_year(year, month, day));
                run("sun_times", &[], || {
                    sun_times(year, month, day, 0.0, 50.0, 8.0)
                });
            }
        }
        run("gregorian_easter", &[], || gregorian_easter(year));
    }
}

#[test]
fn frame_functions() {
    sweeps! {
        mean_obliquity(t = JD) => mean_obliquity(t);
        nutation(t = JD) => nutation(t);
        ecliptic_to_equatorial(a = 1.0, b = 0.2, c = 0.4) => ecliptic_to_equatorial(a, b, c);
        equatorial_to_ecliptic(a = 1.0, b = 0.2, c = 0.4) => equatorial_to_ecliptic(a, b, c);
        equatorial_to_horizontal(a = 1.0, b = 0.2, c = LAT) => equatorial_to_horizontal(a, b, c);
        horizontal_to_equatorial(a = 1.0, b = 0.2, c = LAT) => horizontal_to_equatorial(a, b, c);
        parallactic_angle(a = 1.0, b = 0.2, c = LAT) => parallactic_angle(a, b, c);
        greenwich_mean_sidereal_time(t = JD) => greenwich_mean_sidereal_time(t);
        greenwich_apparent_sidereal_time(a = JD, b = JD) => greenwich_apparent_sidereal_time(a, b);
        angular_separation(a = 1.0, b = 0.2, c = 2.0, d = -0.3) => angular_separation(a, b, c, d);
        precess_equatorial(a = 1.0, b = 0.2, c = 2_451_545.0, d = JD) => precess_equatorial(a, b, c, d);
        equatorial_to_galactic(a = 1.0, b = 0.2) => equatorial_to_galactic(a, b);
        galactic_to_equatorial(a = 1.0, b = 0.2) => galactic_to_equatorial(a, b);
    }
}

#[test]
fn illumination_and_parallax_functions() {
    sweeps! {
        phase_angle(a = 1.0, b = 1.5e8, c = 3.8e5) => phase_angle(a, b, c);
        illuminated_fraction(a = 1.0) => illuminated_fraction(a);
        bright_limb_angle(a = 1.0, b = 0.2, c = 2.0, d = -0.3) => bright_limb_angle(a, b, c, d);
        geocentric_observer(a = LAT, b = 100.0) => geocentric_observer(a, b);
        topocentric_equatorial(a = 1.0, b = 0.2, c = 3.8e5, d = LAT, e = 100.0, f = 2.0)
            => topocentric_equatorial(a, b, c, d, e, f);
        refraction_from_apparent(a = 0.5, b = 1013.0, c = 10.0) => refraction_from_apparent(a, b, c);
        refraction_from_true(a = 0.5, b = 1013.0, c = 10.0) => refraction_from_true(a, b, c);
    }
}

#[test]
fn sun_and_moon_functions() {
    sweeps! {
        sun_position(t = JD) => sun_position(t);
        equation_of_time(t = JD) => equation_of_time(t);
        sun_hour_angle(a = JD, b = DT, c = LON) => sun_hour_angle(a, b, c);
        sun_horizontal(a = JD, b = DT, c = LAT, d = LON) => sun_horizontal(a, b, c, d);
        moon_position(t = JD) => moon_position(t);
        moon_topocentric(a = JD, b = DT, c = LAT, d = LON, e = 100.0) => moon_topocentric(a, b, c, d, e);
        moon_horizontal(a = JD, b = DT, c = LAT, d = LON, e = 100.0) => moon_horizontal(a, b, c, d, e);
        moon_illumination(t = JD) => moon_illumination(t);
        next_solar_longitude(a = JD, b = 1.0) => next_solar_longitude(a, b);
    }
    for year in [0, -1, i32::MIN, i32::MAX, 2020] {
        for k in [0, 3, 4, u32::MAX] {
            run("equinox_solstice", &[], || equinox_solstice(year, k));
        }
    }
}

#[test]
fn event_functions() {
    sweeps! {
        next_moon_quarter(t = JD) => next_moon_quarter(t);
        next_moon_apsis(t = JD) => next_moon_apsis(t);
        next_moon_node(t = JD) => next_moon_node(t);
        lunar_shadow_radii(t = JD) => lunar_shadow_radii(t);
        next_lunar_eclipse(t = JD) => next_lunar_eclipse(t);
        next_solar_eclipse(t = JD) => next_solar_eclipse(t);
        local_solar_eclipse(a = JD, b = DT, c = LAT, d = LON, e = 100.0) => local_solar_eclipse(a, b, c, d, e);
        moon_rise_set(a = JD, b = DT, c = LAT, d = LON) => moon_rise_set(a, b, c, d);
        sun_rise_set(a = JD, b = DT, c = LAT, d = LON) => sun_rise_set(a, b, c, d);
        twilight(a = JD, b = DT, c = LAT, d = LON) => twilight(a, b, c, d, Twilight::Civil);
        rise_transit_set(a = JD, b = DT, c = LAT, d = LON)
            => rise_transit_set(a, b, c, d, |_| Ok(BodyState { right_ascension: 1.0, declination: 0.2, standard_altitude: -0.01 }));
    }
}

#[test]
fn planet_functions() {
    sweeps! {
        next_apsis_kepler(a = JD, b = 0.0, c = 0.017_203, d = 1.0, e = 0.2)
            => next_apsis_kepler(a, Apsis::Perihelion, &Orbit {
                epoch_jd_tt: JD, mean_anomaly: b, mean_motion: c, semi_major_axis: d, eccentricity: e,
            });
        next_apsis_search(a = JD, step = 10.0)
            => next_apsis_search(a, Apsis::Aphelion, step, |t| Ok(1.0 + 0.2 * ((t - JD) * 0.0172).cos()));
        planet_transit_search(a = JD, b = JD + 20.0, c = 696_000.0, d = 2_440.0)
            => planet_transit_search(
                &TransitQuery { jd_tt_start: a, jd_tt_end: b, sun_radius_km: c, planet_radius_km: d },
                |_| Ok(SkyPosition { right_ascension: 1.0, declination: 0.2, distance: 1.0 }),
                |_| Ok(SkyPosition { right_ascension: 1.0, declination: 0.2, distance: 0.5 }),
            );
    }
}

#[test]
fn constellation_functions_and_wrong_lengths() {
    sweeps! {
        constellation_at_b1875(a = 1.0, b = 0.2) => constellation_at_b1875(a, b, &[]);
        constellation_at(a = 1.0, b = 0.2, t = JD) => constellation_at(a, b, t, &[]);
    }
    let bad = ConstellationBoundary {
        ra_low: f64::NAN,
        ra_high: f64::INFINITY,
        dec_low: f64::MAX,
        abbreviation: *b"Xyz",
    };
    run("constellation_at_b1875", &[], || {
        constellation_at_b1875(1.0, 0.2, &[bad])
    });
    run("constellation_at", &[], || {
        constellation_at(1.0, 0.2, JD, &[bad, bad])
    });
}

// not here: error_kind: reads an error value; it takes no number
// not here: error_kind_name: gives a text from an error kind; it takes no number
// not here: new_u: a constructor with uncertainty; the sweep of its plain function covers the inputs
// not here: note_text: gives a text; it takes no number
// not here: version: gives a text; it takes no number
