//! The position of the Sun: true and apparent ecliptic longitude, distance, apparent right ascension and declination.
//!
//! Status: planned. Row `SUN-POSITION` writes this module and its test file `tests/sun.rs`, and
//! sets `status: implemented` in `spec/sun.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn sun_position(jd_tt: f64) -> Result<SunPosition, Error>
//! ```
//!
//! Types to write in this module (keep the names and the fields):
//!
//! ```text
//! /// The position of the Sun at a TT Julian day (geocentric, equinox of the date).
//! #[derive(Clone, Copy, Debug, PartialEq)]
//! pub struct SunPosition {
//!     /// The true (geometric) ecliptic longitude, radians in [0, 2 pi).
//!     pub true_longitude: f64,
//!     /// The apparent ecliptic longitude (aberration and nutation), radians in [0, 2 pi).
//!     pub apparent_longitude: f64,
//!     /// The distance from the Earth, astronomical units.
//!     pub distance: f64,
//!     /// The apparent right ascension, radians in [0, 2 pi).
//!     pub right_ascension: f64,
//!     /// The apparent declination, radians.
//!     pub declination: f64,
//! }
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv`, the functions of the same names.
//!
//! Inputs: `jd_tt` with `crate::error::check_jd("jd_tt", ..)` (finite, at most 365250 days
//! from J2000.0). Then, with `T = (jd_tt - 2451545) / 36525` and all angles in degrees until
//! the conversion:
//!
//! ```text
//! L0 = 280.46646 + 36000.76983 T + 0.0003032 T^2          (mean longitude)
//! M  = 357.52911 + 35999.05029 T - 0.0001537 T^2          (mean anomaly)
//! e  = 0.016708634 - 0.000042037 T - 0.0000001267 T^2     (eccentricity)
//! C  = (1.914602 - 0.004817 T - 0.000014 T^2) sin(M) + (0.019993 - 0.000101 T) sin(2M) + 0.000289 sin(3M)
//! true longitude = fmod(L0, 360) + C;  true anomaly v = M + C
//! distance R = 1.000001018 (1 - e^2) / (1 + e cos(v))       (au)
//! Omega = 125.04 - 1934.136 T
//! apparent longitude = true longitude - 0.00569 - 0.00478 sin(Omega)
//! obliquity = mean_obliquity(jd_tt) + 0.00256 deg cos(Omega)
//! (right ascension, declination) = ecliptic_to_equatorial(apparent longitude, 0, obliquity)
//! ```
//!
//! Method: each sine or cosine argument goes through `crate::math::deg_to_rad` (whole turns
//! removed first); `sin(M)`, `sin(2M)`, `sin(3M)` use the reduced `M`; `v` in radians is
//! `deg_to_rad(M) + C * pi / 180`. Both longitudes go to `[0, 2 pi)` by
//! `crate::math::wrap_tau` of `deg_to_rad(...)`. The right ascension and the declination come
//! from `crate::frames::ecliptic_to_equatorial` and `crate::frames::mean_obliquity`.
//!
//! Accuracy of the model (not of the code): about 0.01 degree in longitude for the years 1900
//! to 2100 (the stated accuracy of this short series); the fixtures test the code against the
//! model, to `1e-11` rad for the angles and `2e-13` au for the distance.
