//! Replay tests for inverse frame rotations and parallactic angle.

use core::f64::consts::{FRAC_PI_2, TAU};

use ricemath_sky::frames::{
    ecliptic_to_equatorial, equatorial_to_ecliptic, equatorial_to_horizontal,
    horizontal_to_equatorial, parallactic_angle,
};

fn wrapped_error(a: f64, b: f64) -> f64 {
    let d = (a - b).rem_euclid(TAU);
    d.min(TAU - d)
}

#[test]
fn replay_frame_inverse_rows() {
    for line in include_str!("data/frame_inverses.tsv").lines() {
        if line.starts_with('#') || line.starts_with("function\t") || line.is_empty() {
            continue;
        }
        let fields: Vec<_> = line.split('\t').collect();
        let parse = |i: usize| fields[i].parse::<f64>().unwrap();
        let function = fields[0];
        if fields[9] != "-" {
            let error_name = fields[9].strip_prefix("InvalidInput:").unwrap();
            let result = match function {
                "equatorial_to_ecliptic" => {
                    equatorial_to_ecliptic(parse(1), parse(2), parse(3)).map(|_| 0.0)
                }
                "horizontal_to_equatorial" => {
                    horizontal_to_equatorial(parse(1), parse(2), parse(3)).map(|_| 0.0)
                }
                "parallactic_angle" => parallactic_angle(parse(1), parse(2), parse(3)),
                _ => panic!("unknown function {function}"),
            };
            assert!(
                matches!(result, Err(ricemath_sky::Error::InvalidInput { name, .. }) if name == error_name)
            );
            continue;
        }
        let (got, want, tol, period) = match function {
            "equatorial_to_ecliptic" => {
                let out = equatorial_to_ecliptic(parse(1), parse(2), parse(3)).unwrap();
                (
                    if fields[4] == "longitude" {
                        out.longitude
                    } else {
                        out.latitude
                    },
                    parse(5),
                    parse(6),
                    fields[7] == "tau",
                )
            }
            "horizontal_to_equatorial" => {
                let out = horizontal_to_equatorial(parse(1), parse(2), parse(3)).unwrap();
                (
                    if fields[4] == "hour_angle" {
                        out.hour_angle
                    } else {
                        out.declination
                    },
                    parse(5),
                    parse(6),
                    fields[7] == "tau",
                )
            }
            "parallactic_angle" => (
                parallactic_angle(parse(1), parse(2), parse(3)).unwrap(),
                parse(5),
                parse(6),
                false,
            ),
            _ => panic!("unknown function {function}"),
        };
        let error = if period {
            wrapped_error(got, want)
        } else {
            (got - want).abs()
        };
        assert!(error <= tol, "{function} row {line}: error {error} > {tol}");
        let x = parse(8);
        let x_error = if period {
            wrapped_error(got, x)
        } else {
            (got - x).abs()
        };
        assert!(
            x_error <= tol + (x - want).abs(),
            "{function} route X row {line}: error {x_error}"
        );
    }
}

#[test]
fn inverse_rotations_return_input() {
    for &(ra, dec, obl) in &[
        (0.0, 0.0, 0.409),
        (TAU - 1e-12, 0.2, -1.5),
        (1.4, FRAC_PI_2, 1.5),
    ] {
        let e = equatorial_to_ecliptic(ra, dec, obl).unwrap();
        let q = ecliptic_to_equatorial(e.longitude, e.latitude, obl).unwrap();
        if dec.abs() < FRAC_PI_2 {
            assert!(wrapped_error(q.right_ascension, ra) < 1e-13);
        }
        assert!((q.declination - dec).abs() < 1e-13);
    }
    for &(az, alt, lat) in &[
        (0.0, 0.0, 0.409),
        (TAU - 1e-12, 0.4, -1.5),
        (1.7, FRAC_PI_2, 0.7),
    ] {
        let e = horizontal_to_equatorial(az, alt, lat).unwrap();
        let h = equatorial_to_horizontal(e.hour_angle, e.declination, lat).unwrap();
        if alt.abs() < FRAC_PI_2 {
            assert!(wrapped_error(h.azimuth, az) < 1e-13);
        }
        assert!((h.altitude - alt).abs() < 1e-13);
    }
}

#[test]
fn parallactic_angle_is_zero_on_meridian() {
    for &(latitude, declination) in &[(0.8, 0.2), (-0.7, -1.0), (1.2, 0.0)] {
        assert!(parallactic_angle(0.0, declination, latitude).unwrap().abs() < 1e-15);
    }
}

#[test]
fn inverse_functions_reject_invalid_inputs_in_order() {
    use ricemath_sky::Error;
    assert!(matches!(
        equatorial_to_ecliptic(f64::NAN, 0.0, 0.0),
        Err(Error::InvalidInput {
            name: "right_ascension",
            ..
        })
    ));
    assert!(matches!(
        horizontal_to_equatorial(f64::NAN, 0.0, 0.0),
        Err(Error::InvalidInput {
            name: "azimuth",
            ..
        })
    ));
    assert!(matches!(
        parallactic_angle(0.0, 0.0, 2.0),
        Err(Error::InvalidInput {
            name: "latitude",
            ..
        })
    ));
}
