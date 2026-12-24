//! The `_u` and `_propagate` forms of the rise and set functions: bits of the value, zero
//! `std_dev` for exact inputs, the gradient against a central difference of the plain function,
//! and the jump at the edge of the day.

use ricemath_sky::moon_events::{moon_rise_set, moon_rise_set_propagate, moon_rise_set_u};
use ricemath_sky::sun_events::{
    Twilight, sun_rise_set, sun_rise_set_propagate, sun_rise_set_u, twilight, twilight_propagate,
    twilight_u,
};
use ricemath_sky::uncertain::Measured;

const START: f64 = 2_460_310.5;
const DT: f64 = 69.0;
const LAT: f64 = 0.9;
const LON: f64 = 0.1;

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

#[test]
fn moon_bits_and_zero_std() {
    let p = moon_rise_set(START, DT, LAT, LON).unwrap();
    let u = moon_rise_set_u(
        Measured::exact(START),
        Measured::exact(DT),
        Measured::exact(LAT),
        Measured::exact(LON),
    )
    .unwrap();
    for (a, b) in [(p.rise, u.rise), (p.transit, u.transit), (p.set, u.set)] {
        assert_eq!(a.is_some(), b.is_some());
        if let (Some(a), Some(b)) = (a, b) {
            let b = b.unwrap();
            assert_eq!(a.to_bits(), b.value.to_bits());
            assert_eq!(b.std_dev, 0.0);
        }
    }
}

#[test]
fn sun_and_twilight_bits() {
    let ex = Measured::exact;
    let p = sun_rise_set(START, DT, LAT, LON).unwrap();
    let u = sun_rise_set_u(ex(START), ex(DT), ex(LAT), ex(LON)).unwrap();
    assert_eq!(
        p.rise.unwrap().to_bits(),
        u.rise.unwrap().unwrap().value.to_bits()
    );
    let p = twilight(START, DT, LAT, LON, Twilight::Nautical).unwrap();
    let u = twilight_u(ex(START), ex(DT), ex(LAT), ex(LON), Twilight::Nautical).unwrap();
    assert_eq!(
        p.set.unwrap().to_bits(),
        u.set.unwrap().unwrap().value.to_bits()
    );
}

fn check_gradient(f: impl Fn([f64; 4]) -> Option<f64>, g: [f64; 4]) {
    let x = [START, DT, LAT, LON];
    let steps = [1.0, 1.0, 1e-3, 1e-3];
    assert_eq!(g[0], 0.0);
    for k in 1..4 {
        let (mut a, mut b) = (x, x);
        a[k] -= steps[k];
        b[k] += steps[k];
        let fd = (f(b).unwrap() - f(a).unwrap()) / (2.0 * steps[k]);
        assert!(
            (fd - g[k]).abs() <= 1e-4 * (1.0 + fd.abs()) + 1e-6,
            "input {k}: {fd} against {}",
            g[k]
        );
    }
}

#[test]
fn gradients_match_central_differences() {
    let x = [START, DT, LAT, LON];
    let u = [1e-6; 4];
    let r = moon_rise_set_propagate(x, u, None).unwrap();
    check_gradient(
        |x| moon_rise_set(x[0], x[1], x[2], x[3]).unwrap().rise,
        r[0].unwrap().unwrap().gradient,
    );
    check_gradient(
        |x| moon_rise_set(x[0], x[1], x[2], x[3]).unwrap().transit,
        r[1].unwrap().unwrap().gradient,
    );
    let r = sun_rise_set_propagate(x, u, None).unwrap();
    check_gradient(
        |x| sun_rise_set(x[0], x[1], x[2], x[3]).unwrap().set,
        r[2].unwrap().unwrap().gradient,
    );
    let r = twilight_propagate(x, u, None, Twilight::Civil).unwrap();
    check_gradient(
        |x| {
            twilight(x[0], x[1], x[2], x[3], Twilight::Civil)
                .unwrap()
                .rise
        },
        r[0].unwrap().unwrap().gradient,
    );
}

#[test]
fn event_near_the_edge_of_the_day_is_unavailable() {
    let p = sun_rise_set(START, DT, LAT, LON).unwrap();
    let start = p.rise.unwrap() - 0.005;
    let u = sun_rise_set_u(m(start, 0.01), m(DT, 0.0), m(LAT, 0.0), m(LON, 0.0)).unwrap();
    assert!(u.rise.unwrap().is_err());
    // The same event with an exact start is normal.
    let u = sun_rise_set_u(m(start, 0.0), m(DT, 0.0), m(LAT, 1e-6), m(LON, 0.0)).unwrap();
    assert!(u.rise.unwrap().is_ok());
}

#[test]
fn next_solar_longitude_bits_gradient_and_jump() {
    use ricemath_sky::sun_events::{
        next_solar_longitude, next_solar_longitude_propagate, next_solar_longitude_u,
    };
    let jd = 2_460_000.5;
    let plain = next_solar_longitude(jd, 1.0).unwrap();
    let u = next_solar_longitude_u(Measured::exact(jd), m(1.0, 0.0)).unwrap();
    assert_eq!(u.value.to_bits(), plain.to_bits());
    assert_eq!(u.std_dev, 0.0);
    let g = next_solar_longitude_propagate([jd, 1.0], [0.0, 1e-6], None)
        .unwrap()
        .gradient;
    let h = 1e-3;
    let fd = (next_solar_longitude(jd, 1.0 + h).unwrap()
        - next_solar_longitude(jd, 1.0 - h).unwrap())
        / (2.0 * h);
    assert_eq!(g[0], 0.0);
    assert!((fd - g[1]).abs() < 1e-4 * fd.abs());
    // The start day within 2 standard deviations of the crossing: unavailable.
    let r = next_solar_longitude_u(m(plain - 0.001, 0.01), m(1.0, 0.0));
    assert!(r.is_err());
}
