//! Replay of the parallax fixtures and the route P properties of the observer and the parallax.

mod common;

use core::f64::consts::FRAC_PI_2;

use ricemath_sky::angular_separation;
use ricemath_sky::constants::{EARTH_EQUATORIAL_RADIUS_KM, EARTH_FLATTENING};
use ricemath_sky::parallax::{ObserverPosition, geocentric_observer, topocentric_equatorial};

fn counts(r: common::Report) -> (usize, usize, usize) {
    (r.rows, r.error_rows, r.absent_rows)
}

#[test]
fn replay_geocentric_observer() {
    let r = common::replay("geocentric_observer", |v, a| {
        geocentric_observer(a[0], a[1])
            .map(|o| common::pick(v, &[("rho_sin", o.rho_sin), ("rho_cos", o.rho_cos)]))
    });
    assert_eq!(counts(r), (90, 10, 0));
}

#[test]
fn replay_topocentric_equatorial() {
    let r = common::replay("topocentric_equatorial", |v, a| {
        topocentric_equatorial(a[0], a[1], a[2], a[3], a[4], a[5]).map(|q| {
            common::pick(
                v,
                &[
                    ("right_ascension", q.right_ascension),
                    ("declination", q.declination),
                ],
            )
        })
    });
    assert_eq!(counts(r), (254, 14, 0));
}

/// Route P: at height 0, `(rho_sin / (1 - f))^2 + rho_cos^2 = 1` within `1e-15`.
#[test]
fn height_zero_lies_on_the_ellipsoid() {
    let one_minus_f = 1.0 - EARTH_FLATTENING;
    for latitude in [-FRAC_PI_2, -1.0, 0.0, 0.7, FRAC_PI_2] {
        let o: ObserverPosition = geocentric_observer(latitude, 0.0).unwrap();
        let scaled = o.rho_sin / one_minus_f;
        let ellipse = scaled * scaled + o.rho_cos * o.rho_cos;
        assert!((ellipse - 1.0).abs() < 1e-15, "{latitude} {ellipse}");
    }
}

/// Route P: a body at `1e12` km keeps its direction.
///
/// The geometric parallax is `a / distance` (about `6.4e-9` rad). The shift stays within
/// that parallax plus `1e-12` rad, and a body on the equator at hour angle `pi/2` is shifted
/// by about that full parallax.
#[test]
fn far_body_keeps_its_direction() {
    let distance_km = 1.0e12;
    let parallax = EARTH_EQUATORIAL_RADIUS_KM / distance_km;
    let ra = 1.0;
    let dec = 0.0;
    let lst = ra + FRAC_PI_2;
    let q = topocentric_equatorial(ra, dec, distance_km, 0.0, 0.0, lst).unwrap();
    let shift = angular_separation(ra, dec, q.right_ascension, q.declination).unwrap();
    assert!(shift > parallax * 0.5, "{shift} {parallax}");
    assert!(shift < parallax + 1e-12, "{shift} {parallax}");
}

/// Route P: the Moon at 384400 km, seen from latitude 0.9, moves in declination by less than
/// 1.1 degrees, and away from the zenith.
#[test]
fn moon_declination_shift_is_under_1_1_degrees() {
    let latitude = 0.9;
    let dec = 0.0;
    let q = topocentric_equatorial(0.5, dec, 384_400.0, latitude, 0.0, 0.5).unwrap();
    let shift = (q.declination - dec).abs();
    let degree = FRAC_PI_2 / 90.0;
    assert!(shift < 1.1 * degree, "{shift}");
    assert!(shift > 0.5 * degree, "{shift}");
    let from_zenith = (dec - latitude).abs();
    let topocentric_from_zenith = (q.declination - latitude).abs();
    assert!(
        topocentric_from_zenith > from_zenith,
        "{topocentric_from_zenith} {from_zenith}"
    );
}

/// Route P: a body on the geocentric radius through the observer (the parallax zenith) keeps
/// its direction to `1e-12` rad.
#[test]
fn zenith_object_keeps_its_direction() {
    for latitude in [-1.4, -0.2, 0.0, 0.9, FRAC_PI_2] {
        for height_m in [0.0, 1_500.0] {
            let o = geocentric_observer(latitude, height_m).unwrap();
            let dec = o.rho_sin.atan2(o.rho_cos);
            let lst = 1.3;
            let q = topocentric_equatorial(lst, dec, 15_000.0, latitude, height_m, lst).unwrap();
            let shift = angular_separation(lst, dec, q.right_ascension, q.declination).unwrap();
            assert!(shift < 1e-12, "{latitude} {height_m} {shift}");
        }
    }
}
