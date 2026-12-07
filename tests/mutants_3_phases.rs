//! Tests that pin the bisection stop width and the total or annular decision of `phases`.
//!
//! A bisection that starts at `a0` with a width of a power of two days and stops when the
//! width is `2^-30` day ends on a bracket of two units in the last place (ulp is `2^-31` day
//! for Julian days in `[2^21, 2^22)`). Its midpoint is then `a0` plus an odd number of ulps.
//! One more halving gives a one-ulp bracket whose midpoint rounds to an even mantissa.
use ricemath_sky::constants::{ASTRONOMICAL_UNIT_KM, EARTH_EQUATORIAL_RADIUS_KM};
use ricemath_sky::phases::{
    SolarEclipseKind, next_lunar_eclipse, next_moon_apsis, next_moon_node, next_moon_quarter,
    next_solar_eclipse,
};
use ricemath_sky::{Quarter, moon_position, sun_position};

const START: f64 = 2_451_545.0;
const SUN_RADIUS_KM: f64 = 695_700.0;
const MOON_RADIUS_KM: f64 = 1_737.4;

/// Number of ulps from `base` up to `x`; both are in the same binade.
fn ulps_above(x: f64, base: f64) -> u64 {
    assert!(x >= base && x < 4_194_304.0 && base >= 2_097_152.0);
    x.to_bits() - base.to_bits()
}

fn is_odd_offset(x: f64, base: f64) -> bool {
    ulps_above(x, base) % 2 == 1
}

#[test]
fn start_has_an_even_mantissa() {
    // Given the start J2000.0, when its last mantissa bit is read, then it is 0, so the
    // width tests below see the extra halving of a changed stop test.
    assert_eq!(START.to_bits() % 2, 0);
}

#[test]
fn quarter_bisection_stops_at_two_ulps() {
    // Given starts at J2000.0 plus whole days, when the next quarter is found, then the
    // result is the start plus an odd number of ulps (midpoint of a 2^-30 day bracket).
    for days in [0.0, 3.0, 11.0, 17.0, 26.0] {
        let start = START + days;
        let q = next_moon_quarter(start).unwrap();
        assert!(is_odd_offset(q.jd_tt, start), "{days}: {}", q.jd_tt);
    }
}

#[test]
fn node_and_apsis_bisection_stop_at_two_ulps() {
    // Given starts at J2000.0 plus whole days, when nodes and apsides are found, then each
    // result is the start plus an odd number of ulps.
    for days in [0.0, 5.0, 13.0, 21.0] {
        let start = START + days;
        let n = next_moon_node(start).unwrap();
        assert!(is_odd_offset(n.jd_tt, start), "node {days}: {}", n.jd_tt);
        let a = next_moon_apsis(start).unwrap();
        assert!(is_odd_offset(a.jd_tt, start), "apsis {days}: {}", a.jd_tt);
    }
}

/// The principal phases of `kind` met by the documented scan from `start`: each search
/// restarts 1e-7 day after the previous quarter.
fn phases_of(kind: Quarter, start: f64, count: usize) -> Vec<f64> {
    let (mut cursor, mut out) = (start, Vec::new());
    while out.len() < count {
        let q = next_moon_quarter(cursor).unwrap();
        cursor = q.jd_tt + 1e-7;
        if q.quarter == kind {
            out.push(q.jd_tt);
        }
    }
    out
}

fn bracket_start(phases: &[f64], t: f64) -> f64 {
    let p = phases
        .iter()
        .copied()
        .find(|p| (p - t).abs() < 0.25)
        .unwrap();
    p - 0.25
}

/// The eclipse phase found from a start one day before `phase`, on an odd mantissa: the
/// scan then restarts 1e-7 day (215 ulps) after each quarter, so the phase has an even one.
fn odd_start_before(phase: f64) -> f64 {
    f64::from_bits((phase - 1.0).to_bits() | 1)
}

#[test]
fn eclipse_bisections_stop_at_two_ulps() {
    // Given eclipses from J2000.0 and a restart one day before each eclipse phase on an odd
    // mantissa, when the eclipse is found again, then the phase has an even mantissa and the
    // result is that phase minus 0.25 day plus an odd number of ulps.
    let fulls = phases_of(Quarter::Full, START, 40);
    let news = phases_of(Quarter::New, START, 40);
    let (mut start, mut solar_start) = (START, START);
    for _ in 0..3 {
        let e = next_lunar_eclipse(start).unwrap();
        assert!(is_odd_offset(e.jd_tt, bracket_start(&fulls, e.jd_tt)));
        let s = odd_start_before(bracket_start(&fulls, e.jd_tt) + 0.25);
        let q = next_moon_quarter(s).unwrap();
        assert_eq!(q.quarter, Quarter::Full);
        assert_eq!(q.jd_tt.to_bits() % 2, 0);
        let again = next_lunar_eclipse(s).unwrap();
        assert!(
            is_odd_offset(again.jd_tt, q.jd_tt - 0.25),
            "lunar {}",
            again.jd_tt
        );
        start = e.jd_tt;

        let e = next_solar_eclipse(solar_start).unwrap();
        assert!(is_odd_offset(e.jd_tt, bracket_start(&news, e.jd_tt)));
        let s = odd_start_before(bracket_start(&news, e.jd_tt) + 0.25);
        let q = next_moon_quarter(s).unwrap();
        assert_eq!(q.quarter, Quarter::New);
        assert_eq!(q.jd_tt.to_bits() % 2, 0);
        let again = next_solar_eclipse(s).unwrap();
        assert!(
            is_odd_offset(again.jd_tt, q.jd_tt - 0.25),
            "solar {}",
            again.jd_tt
        );
        solar_start = e.jd_tt;
    }
}

fn vector(longitude: f64, latitude: f64, r: f64) -> [f64; 3] {
    [
        r * latitude.cos() * longitude.cos(),
        r * latitude.cos() * longitude.sin(),
        r * latitude.sin(),
    ]
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn norm(a: [f64; 3]) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

/// Route P: where the line from the Sun through the Moon first meets the Earth sphere,
/// the ratio of the Moon angular radius to the Sun angular radius.
fn central_size_ratio(jd: f64) -> f64 {
    let m = moon_position(jd).unwrap();
    let s = sun_position(jd).unwrap();
    let moon = vector(m.apparent_longitude, m.latitude, m.distance);
    let sun = vector(s.apparent_longitude, 0.0, s.distance * ASTRONOMICAL_UNIT_KM);
    let w = sub(moon, sun);
    let d = w.map(|c| c / norm(w));
    // |moon + t d|^2 = R^2, smallest root t > 0.
    let half_b = moon[0] * d[0] + moon[1] * d[1] + moon[2] * d[2];
    let c = norm(moon).powi(2) - EARTH_EQUATORIAL_RADIUS_KM.powi(2);
    let disc = half_b * half_b - c;
    assert!(disc > 0.0);
    let t = -half_b - disc.sqrt();
    let point = [moon[0] + t * d[0], moon[1] + t * d[1], moon[2] + t * d[2]];
    let to_moon = norm(sub(moon, point));
    let to_sun = norm(sub(sun, point));
    (MOON_RADIUS_KM / to_moon).asin() / (SUN_RADIUS_KM / to_sun).asin()
}

#[test]
fn central_eclipse_kind_follows_the_disk_sizes_at_the_surface() {
    // Given central solar eclipses over 30 years, when the disks are compared at the first
    // surface point of the shadow axis, then the kind is Total exactly when the Moon disk
    // is the larger one, and both kinds occur, some within 1.5 percent of equal size.
    let (mut start, mut seen, mut close) = (START, [0_u32; 2], 0_u32);
    while start < START + 30.0 * 365.25 {
        let e = next_solar_eclipse(start).unwrap();
        start = e.jd_tt;
        if e.kind == SolarEclipseKind::Partial {
            continue;
        }
        let ratio = central_size_ratio(e.jd_tt);
        if (ratio - 1.0).abs() < 1e-9 {
            continue;
        }
        close += u32::from((ratio - 1.0).abs() < 0.015);
        let total = ratio > 1.0;
        assert_eq!(
            e.kind == SolarEclipseKind::Total,
            total,
            "{} {ratio}",
            e.jd_tt
        );
        seen[usize::from(total)] += 1;
    }
    assert!(seen[0] > 0 && seen[1] > 0 && close > 0, "{seen:?} {close}");
}
