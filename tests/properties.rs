//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use core::f64::consts::{PI, TAU};
use ricemath_sky::frames::{
    angular_separation, ecliptic_to_equatorial, equatorial_to_ecliptic, equatorial_to_galactic,
    equatorial_to_horizontal, galactic_to_equatorial, horizontal_to_equatorial, precess_equatorial,
};
use ricemath_sky::illumination::illuminated_fraction;
use ricemath_sky::moon::moon_position;
use ricemath_sky::parallax::geocentric_observer;
use ricemath_sky::phases::moon_illumination;
use ricemath_sky::sun::sun_position;
use ricemath_sky::time::{calendar_date, delta_t, julian_day, tt_from_ut1, ut1_from_tt};

const CASES: u32 = 2000;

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

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

/// The two numbers are at most `tolerance` apart.
fn near(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance,
        "{what}: {got:e}, not {want:e}"
    );
}

/// The two angles are at most `tolerance` apart on the circle.
fn near_angle(what: &str, got: f64, want: f64, tolerance: f64) {
    let d = (got - want).rem_euclid(TAU);
    assert!(d.min(TAU - d) <= tolerance, "{what}: {got:e}, not {want:e}");
}

const T2000: f64 = 2_451_545.0;
const HALF_PI: f64 = PI / 2.0;
/// Away from the poles, where a longitude has no meaning.
const DEC: (f64, f64) = (-1.4, 1.4);

#[test]
fn calendar_date_inverts_julian_day() {
    let count = core::cell::Cell::new(0_u32);
    law(13, [(1.0, 28.0)], |[d]| {
        let n = count.get();
        count.set(n + 1);
        let (y, m) = (1950 + i32::try_from(n % 150).unwrap(), 1 + n % 12);
        let jd = julian_day(y, m, d).unwrap();
        let date = calendar_date(jd).unwrap();
        assert_eq!((date.year, date.month), (y, m));
        near("day", date.day, d, 1e-6);
    });
}

#[test]
fn time_scales_are_inverse_and_delta_t_is_smooth() {
    law(
        17,
        [(T2000 - 30000.0, T2000 + 30000.0), (0.0, 200.0)],
        |[jd, dt]| {
            let tt = tt_from_ut1(jd, dt).unwrap();
            near("ut1", ut1_from_tt(tt, dt).unwrap(), jd, 1e-8);
        },
    );
    law(19, [(1900.0, 2100.0)], |[y]| {
        let step = delta_t(y + 0.01).unwrap() - delta_t(y).unwrap();
        assert!(step.abs() < 1.0, "delta_t jumps by {step} at {y}");
    });
}

#[test]
fn frame_round_trips() {
    law(23, [(0.0, TAU), DEC, (0.40, 0.42)], |[a, d, e]| {
        let ecl = equatorial_to_ecliptic(a, d, e).unwrap();
        let back = ecliptic_to_equatorial(ecl.longitude, ecl.latitude, e).unwrap();
        near_angle("ra", back.right_ascension, a, 1e-9);
        near("dec", back.declination, d, 1e-9);
    });
    law(29, [(0.0, TAU), DEC, (-1.2, 1.2)], |[h, d, lat]| {
        let hz = equatorial_to_horizontal(h, d, lat).unwrap();
        let back = horizontal_to_equatorial(hz.azimuth, hz.altitude, lat).unwrap();
        near_angle("hour angle", back.hour_angle, h, 1e-8);
        near("dec", back.declination, d, 1e-9);
    });
    law(31, [(0.0, TAU), DEC], |[a, d]| {
        let g = equatorial_to_galactic(a, d).unwrap();
        let back = galactic_to_equatorial(g.longitude, g.latitude).unwrap();
        near_angle("ra", back.right_ascension, a, 1e-8);
        near("dec", back.declination, d, 1e-8);
    });
    law(
        37,
        [(0.0, TAU), DEC, (T2000 - 20000.0, T2000 + 20000.0)],
        |[a, d, t]| {
            let there = precess_equatorial(a, d, T2000, t).unwrap();
            let back =
                precess_equatorial(there.right_ascension, there.declination, t, T2000).unwrap();
            near_angle("ra", back.right_ascension, a, 1e-8);
            near("dec", back.declination, d, 1e-8);
        },
    );
}

#[test]
fn angular_separation_is_symmetric_and_bounded() {
    law(
        41,
        [(0.0, TAU), DEC, (0.0, TAU), DEC],
        |[a1, d1, a2, d2]| {
            let s = angular_separation(a1, d1, a2, d2).unwrap();
            // The two orders differ by rounding only: one unit in the last place.
            near(
                "symmetry",
                s,
                angular_separation(a2, d2, a1, d1).unwrap(),
                1e-14,
            );
            assert!((0.0..=PI).contains(&s), "separation {s}");
            near(
                "self",
                angular_separation(a1, d1, a1, d1).unwrap(),
                0.0,
                1e-12,
            );
        },
    );
}

#[test]
fn illuminated_fraction_is_ordered_and_complementary() {
    law(43, [(0.0, PI)], |[i]| {
        let k = illuminated_fraction(i).unwrap();
        assert!((0.0..=1.0).contains(&k));
        near(
            "complement",
            k + illuminated_fraction(PI - i).unwrap(),
            1.0,
            1e-14,
        );
        assert!(illuminated_fraction(i + 0.001).unwrap_or(0.0) <= k + 1e-15 || i + 0.001 > PI);
    });
}

#[test]
fn observer_is_symmetric_in_latitude() {
    law(47, [(-HALF_PI, HALF_PI), (0.0, 8000.0)], |[lat, h]| {
        let n = geocentric_observer(lat, h).unwrap();
        let s = geocentric_observer(-lat, h).unwrap();
        near("rho_cos", n.rho_cos, s.rho_cos, 1e-14);
        near("rho_sin", n.rho_sin, -s.rho_sin, 1e-14);
        assert!(n.rho_cos.hypot(n.rho_sin) > 0.99);
    });
}

#[test]
fn sun_and_moon_stay_in_their_ranges() {
    law(53, [(T2000 - 30000.0, T2000 + 30000.0)], |[t]| {
        let sun = sun_position(t).unwrap();
        assert!((0.0..TAU).contains(&sun.apparent_longitude), "{sun:?}");
        assert!((0.98..1.02).contains(&sun.distance), "{sun:?}");
        let moon = moon_position(t).unwrap();
        assert!((350_000.0..410_000.0).contains(&moon.distance), "{moon:?}");
        assert!(moon.latitude.abs() < 0.1, "{moon:?}");
        let lit = moon_illumination(t).unwrap();
        assert!((0.0..=1.0).contains(&lit.illuminated_fraction), "{lit:?}");
        near(
            "fraction",
            lit.illuminated_fraction,
            illuminated_fraction(lit.phase_angle).unwrap(),
            1e-12,
        );
    });
}
