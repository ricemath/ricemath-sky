//! The phase angle, the illuminated fraction and the position angle of the bright limb of the Moon from given positions.
//!
//! Status: planned. Row `ILLUMINATION-GEOMETRY` writes this module and its test file `tests/illumination.rs`, and
//! sets `status: implemented` in `spec/illumination.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn phase_angle(elongation: f64, sun_distance_km: f64, moon_distance_km: f64) -> Result<f64, Error>
//! pub fn illuminated_fraction(phase_angle: f64) -> Result<f64, Error>
//! pub fn bright_limb_angle(sun_right_ascension: f64, sun_declination: f64, moon_right_ascension: f64, moon_declination: f64) -> Result<f64, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv`, the functions of the same names.
//!
//! Inputs, in the order of the arguments: `elongation` and `phase_angle` finite in
//! `[0, pi]`; `sun_distance_km`, `moon_distance_km` finite and greater than 0; the right
//! ascensions finite (`crate::error::check_finite`); the declinations with
//! `crate::error::check_latitude`. Each error has the argument name.
//!
//! ```text
//! phase_angle:          i = atan2(R sin(psi), Delta - R cos(psi))        (R the Sun, Delta the Moon distance)
//! illuminated_fraction: k = cos(i / 2)^2
//! bright_limb_angle:    chi = atan2(cos(d0) sin(a0 - a), sin(d0) cos(d) - cos(d0) sin(d) cos(a0 - a)), in [0, 2 pi)
//!                       (a0, d0 the Sun, a, d the Moon; measured from the north towards the east)
//! ```
//!
//! The textbook fraction `(1 + cos(i)) / 2` cancels near the new Moon (`i` near pi): the
//! fixture rows at `i = pi - 1e-6` and `pi - 1e-9` reject it; `cos(i / 2)^2` keeps the
//! relative accuracy. Tolerances: `1e-12` rad (phase angle), `16 eps k` (fraction),
//! `1e-14 + 8 eps / sin(separation)` rad (limb).
