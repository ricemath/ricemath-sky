//! Tests of the frame functions (seed): the replay of every fixture row with the routes O and X,
//! and route P properties (inverse rotations, the sidereal day, symmetry of the separation).

mod common;

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use ricemath_sky::frames::{
    angular_separation, ecliptic_to_equatorial, equatorial_to_horizontal,
    greenwich_apparent_sidereal_time, greenwich_mean_sidereal_time, mean_obliquity, nutation,
};

fn counts(r: common::Report) -> (usize, usize, usize) {
    (r.rows, r.error_rows, r.x_rows)
}

#[test]
fn replay_obliquity_and_nutation() {
    let r = common::replay("mean_obliquity", |_, a| mean_obliquity(a[0]));
    assert_eq!(counts(r), (32, 4, 0));
    let r = common::replay("nutation", |v, a| {
        nutation(a[0])
            .map(|n| common::pick(v, &[("longitude", n.longitude), ("obliquity", n.obliquity)]))
    });
    assert_eq!(counts(r), (64, 8, 0));
}

#[test]
fn replay_rotations() {
    let r = common::replay("ecliptic_to_equatorial", |v, a| {
        ecliptic_to_equatorial(a[0], a[1], a[2]).map(|q| {
            common::pick(
                v,
                &[
                    ("right_ascension", q.right_ascension),
                    ("declination", q.declination),
                ],
            )
        })
    });
    assert_eq!(counts(r), (332, 12, 320));
    let r = common::replay("equatorial_to_horizontal", |v, a| {
        equatorial_to_horizontal(a[0], a[1], a[2])
            .map(|h| common::pick(v, &[("azimuth", h.azimuth), ("altitude", h.altitude)]))
    });
    assert_eq!(counts(r), (564, 12, 552));
}

#[test]
fn replay_sidereal_time_and_separation() {
    let r = common::replay("greenwich_mean_sidereal_time", |_, a| {
        greenwich_mean_sidereal_time(a[0])
    });
    assert_eq!(counts(r), (42, 4, 38));
    let r = common::replay("greenwich_apparent_sidereal_time", |_, a| {
        greenwich_apparent_sidereal_time(a[0], a[1])
    });
    assert_eq!(counts(r), (44, 6, 0));
    let r = common::replay("angular_separation", |_, a| {
        angular_separation(a[0], a[1], a[2], a[3])
    });
    assert_eq!(counts(r), (33, 4, 29));
}

/// Route P: the rotation by `-e` takes the equatorial direction back to the ecliptic one.
#[test]
fn ecliptic_rotation_is_inverse() {
    for (l, b) in [(0.3, 0.1), (2.0, -1.0), (5.5, 1.4), (4.0, 0.0)] {
        let q = ecliptic_to_equatorial(l, b, 0.409).unwrap();
        let back = ecliptic_to_equatorial(q.right_ascension, q.declination, -0.409).unwrap();
        assert!((back.declination - b).abs() < 1e-14, "{l} {b}");
        let d = (back.right_ascension - l).rem_euclid(TAU);
        assert!(d.min(TAU - d) < 1e-14, "{l} {b}");
    }
}

/// Route P: an object on the meridian has the azimuth 0 or pi and the altitude
/// `pi/2 - |latitude - declination|`.
#[test]
fn meridian_altitude() {
    for (dec, lat) in [(0.2, 0.9), (-0.5, 0.3), (1.0, -0.2)] {
        let h = equatorial_to_horizontal(0.0, dec, lat).unwrap();
        let want = FRAC_PI_2 - f64::abs(lat - dec);
        assert!((h.altitude - want).abs() < 1e-15, "{dec} {lat}");
        assert!(h.azimuth.min((h.azimuth - PI).abs()) < 1e-15, "{dec} {lat}");
    }
}

/// Route P: one mean solar day adds 2 pi * 0.00273790935 to the sidereal time (to 1e-9).
#[test]
fn sidereal_day() {
    let a = greenwich_mean_sidereal_time(2_460_000.5).unwrap();
    let b = greenwich_mean_sidereal_time(2_460_001.5).unwrap();
    let step = (b - a).rem_euclid(TAU);
    assert!((step - TAU * 0.002_737_909_35).abs() < 1e-9, "{step}");
}

/// Route P: the separation is symmetric, is the latitude difference on a meridian, and is
/// `pi` for two opposite directions.
#[test]
fn separation_properties() {
    let s1 = angular_separation(0.4, 0.2, 2.9, -0.7).unwrap();
    let s2 = angular_separation(2.9, -0.7, 0.4, 0.2).unwrap();
    assert!((s1 - s2).abs() < 1e-15);
    let m = angular_separation(1.0, 0.1, 1.0, 0.6).unwrap();
    assert!((m - 0.5).abs() < 1e-15);
    let o = angular_separation(1.0, 0.3, 1.0 + PI, -0.3).unwrap();
    assert!((o - PI).abs() < 1e-15);
}

/// Route P: the obliquity falls by about 46.8 arcseconds per century near J2000.0.
#[test]
fn obliquity_rate() {
    let a = mean_obliquity(2_451_545.0 - 18_262.5).unwrap();
    let b = mean_obliquity(2_451_545.0 + 18_262.5).unwrap();
    let rate = (a - b) * 206_264.806;
    assert!((rate - 46.815).abs() < 0.01, "{rate}");
}
