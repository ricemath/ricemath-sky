//! Replay of the refraction fixtures (routes O and X) and the route P properties.

mod common;

use ricemath_sky::refraction::{refraction_from_apparent, refraction_from_true};

fn counts(r: common::Report) -> (usize, usize, usize) {
    (r.rows, r.error_rows, r.absent_rows)
}

#[test]
fn replay_refraction_from_apparent() {
    let r = common::replay("refraction_from_apparent", |_, a| {
        refraction_from_apparent(a[0], a[1], a[2])
    });
    assert_eq!(counts(r), (67, 7, 0));
}

#[test]
fn replay_refraction_from_true() {
    let r = common::replay("refraction_from_true", |_, a| {
        refraction_from_true(a[0], a[1], a[2])
    });
    assert_eq!(counts(r), (67, 7, 0));
}

/// Ten altitudes, in radians, from 0 to 80 degrees.
fn altitudes_0_to_80() -> [f64; 10] {
    [0.0_f64, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0]
        .map(|step| (80.0 * step / 9.0).to_radians())
}

/// Route P: the refraction falls as the altitude rises.
#[test]
fn refraction_falls_as_the_altitude_rises() {
    let mut previous_apparent = f64::MAX;
    let mut previous_true = f64::MAX;
    for altitude in altitudes_0_to_80() {
        let apparent = refraction_from_apparent(altitude, 1_010.0, 10.0).unwrap();
        let from_true = refraction_from_true(altitude, 1_010.0, 10.0).unwrap();
        assert!(
            apparent < previous_apparent,
            "{altitude}: {apparent} not below {previous_apparent}"
        );
        assert!(
            from_true < previous_true,
            "{altitude}: {from_true} not below {previous_true}"
        );
        previous_apparent = apparent;
        previous_true = from_true;
    }
}

/// Route P: the refraction is 0 at pressure 0 and at 90 degrees.
#[test]
fn refraction_is_zero_without_air_and_at_the_zenith() {
    for degrees in [-2.0_f64, 0.0, 15.0, 45.0, 80.0, 90.0] {
        let altitude = degrees.to_radians();
        for temperature in [-40.0_f64, 10.0, 35.0] {
            let apparent = refraction_from_apparent(altitude, 0.0, temperature).unwrap();
            let from_true = refraction_from_true(altitude, 0.0, temperature).unwrap();
            assert!(
                apparent.abs() <= 1e-17,
                "apparent {degrees} C {temperature}: {apparent}"
            );
            assert!(
                from_true.abs() <= 1e-17,
                "true {degrees} C {temperature}: {from_true}"
            );
        }
    }
    for (pressure, temperature) in [(1_010.0, 10.0), (700.0, -40.0), (1_030.0, 35.0)] {
        let zenith = 90.0_f64.to_radians();
        let apparent = refraction_from_apparent(zenith, pressure, temperature).unwrap();
        let from_true = refraction_from_true(zenith, pressure, temperature).unwrap();
        assert!(
            apparent.abs() <= 1e-17,
            "apparent zenith {pressure}: {apparent}"
        );
        assert!(
            from_true.abs() <= 1e-17,
            "true zenith {pressure}: {from_true}"
        );
    }
}

/// Route P: at the horizon, 1010 hPa and 10 C, Bennett's form is 33 to 36 arcminutes.
#[test]
fn horizon_apparent_refraction_is_between_33_and_36_arcmin() {
    let horizon = refraction_from_apparent(0.0, 1_010.0, 10.0).unwrap();
    let arcmin = horizon.to_degrees() * 60.0;
    assert!(arcmin > 33.0 && arcmin < 36.0, "{arcmin} arcmin");
}

/// Route P: the refraction doubles when the pressure doubles, to 4 eps.
#[test]
fn refraction_doubles_when_the_pressure_doubles() {
    for degrees in [-2.0_f64, 0.0, 10.0, 45.0, 80.0, 89.0, 90.0] {
        let altitude = degrees.to_radians();
        for (pressure, temperature) in [(505.0, 10.0), (700.0, -40.0), (515.0, -272.9)] {
            let low = refraction_from_apparent(altitude, pressure, temperature).unwrap();
            let high = refraction_from_apparent(altitude, pressure * 2.0, temperature).unwrap();
            assert!(
                (high - 2.0 * low).abs() <= 4.0 * f64::EPSILON,
                "apparent {degrees} deg, {pressure} hPa: {low} {high}"
            );
            let low_true = refraction_from_true(altitude, pressure, temperature).unwrap();
            let high_true = refraction_from_true(altitude, pressure * 2.0, temperature).unwrap();
            assert!(
                (high_true - 2.0 * low_true).abs() <= 4.0 * f64::EPSILON,
                "true {degrees} deg, {pressure} hPa: {low_true} {high_true}"
            );
        }
    }
}

/// Route P: the two forms are inverse to 0.1 arcminute at 1010 hPa and 10 C.
#[test]
fn the_two_forms_are_inverse_to_a_tenth_of_an_arcminute() {
    let bound = (0.1_f64 / 60.0).to_radians();
    for degrees in 0_u8..=80 {
        let apparent = f64::from(degrees).to_radians();
        let from_apparent = refraction_from_apparent(apparent, 1_010.0, 10.0).unwrap();
        let airless = apparent - from_apparent;
        let from_true = refraction_from_true(airless, 1_010.0, 10.0).unwrap();
        assert!(
            (from_true - from_apparent).abs() <= bound,
            "{degrees}: apparent {from_apparent}, recovered {from_true}"
        );

        let true_alt = f64::from(degrees).to_radians();
        let added = refraction_from_true(true_alt, 1_010.0, 10.0).unwrap();
        let seen = true_alt + added;
        let back = refraction_from_apparent(seen, 1_010.0, 10.0).unwrap();
        assert!(
            (back - added).abs() <= bound,
            "{degrees}: true {added}, recovered {back}"
        );
    }
}
