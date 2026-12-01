//! The observer on the Earth ellipsoid, and the topocentric (parallax-corrected) right ascension and declination of a near body.
//!
//! Status: planned. Row `TOPOCENTRIC-PARALLAX` writes this module and its test file `tests/parallax.rs`, and
//! sets `status: implemented` in `spec/parallax.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn geocentric_observer(latitude: f64, height_m: f64) -> Result<ObserverPosition, Error>
//! pub fn topocentric_equatorial(right_ascension: f64, declination: f64, distance_km: f64, latitude: f64, height_m: f64, local_sidereal_time: f64) -> Result<Equatorial, Error>
//! ```
//!
//! Types to write in this module (keep the names and the fields):
//!
//! ```text
//! /// The position of an observer in Earth equatorial radii: `rho sin(phi')` and `rho cos(phi')`.
//! #[derive(Clone, Copy, Debug, PartialEq)]
//! pub struct ObserverPosition {
//!     /// rho sin(phi'), the distance from the equator plane.
//!     pub rho_sin: f64,
//!     /// rho cos(phi'), the distance from the polar axis.
//!     pub rho_cos: f64,
//! }
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv`, the functions of the same names.
//!
//! Inputs, in the order of the arguments: `latitude` and `declination` with
//! `crate::error::check_latitude`; `height_m` finite in `[-10000, 100000]` metres (name
//! `"height_m"`); `right_ascension` and `local_sidereal_time` with
//! `crate::error::check_finite`; `distance_km` finite and at least 10000 km (name
//! `"distance_km"`). Use the constants `EARTH_EQUATORIAL_RADIUS_KM` (a = 6378.14 km) and
//! `EARTH_FLATTENING` (f = 1 / 298.257) of `crate::constants`.
//!
//! ```text
//! geocentric_observer:  u = atan2((1 - f) sin(phi), cos(phi));  h = height_m / (1000 a)
//!     rho_sin = (1 - f) sin(u) + h sin(phi),   rho_cos = cos(u) + h cos(phi)
//! topocentric_equatorial:  s = a / distance_km,  H = local_sidereal_time - right_ascension
//!     x = cos(dec) cos(H) - rho_cos s,  y = cos(dec) sin(H),  z = sin(dec) - rho_sin s
//!     right ascension' = wrap_tau(local_sidereal_time - atan2(y, x)),  declination' = atan2(z, hypot(x, y))
//! ```
//!
//! The vector form in the hour-angle frame has no quadrant fault for a body near the
//! observer (the arctangent forms with a ratio do). The result type `Equatorial` is
//! `crate::frames::Equatorial`. Tolerances: `1e-15` (observer), `1e-14 + 8 eps / cos(dec')` rad
//! (right ascension), `1e-14` rad (declination).
