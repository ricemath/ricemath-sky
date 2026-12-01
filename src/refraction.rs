//! Atmospheric refraction from the apparent and from the true altitude, with the pressure and temperature factor.
//!
//! Status: planned. Row `REFRACTION` writes this module and its test file `tests/refraction.rs`, and
//! sets `status: implemented` in `spec/refraction.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn refraction_from_apparent(altitude: f64, pressure_hpa: f64, temperature_c: f64) -> Result<f64, Error>
//! pub fn refraction_from_true(altitude: f64, pressure_hpa: f64, temperature_c: f64) -> Result<f64, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv`, the functions of the same names.
//!
//! Inputs, in this order: `altitude` (radians) finite in `[-2 pi / 180, pi / 2]` (name
//! `"altitude"`); `pressure_hpa` finite and at least 0 (name `"pressure_hpa"`);
//! `temperature_c` finite and above -273 (name `"temperature_c"`). With `h` the altitude in
//! degrees (`altitude * 180 / pi`) and the factor `k = (pressure_hpa / 1010) (283 / (273 + temperature_c))`:
//!
//! ```text
//! refraction_from_apparent:  R = max(0, 1 / tan(h + 7.31 / (h + 4.4)))    arcminutes, times k
//! refraction_from_true:      R = max(0, 1.02 / tan(h + 10.3 / (h + 5.11))) arcminutes, times k
//! result in radians: R / 60 * pi / 180
//! ```
//!
//! The tangent argument is in degrees (convert with `* pi / 180`, not with `deg_to_rad`: keep
//! the operation order of the fixture mirror: degrees sum first, then the conversion). Near
//! 90 degrees the cotangent form becomes slightly negative: the `max(0, ..)` gives 0 there.
//! `true altitude = apparent - refraction_from_apparent`; `apparent = true +
//! refraction_from_true`. The two forms agree to 0.1 arcminute at 1010 hPa and 10 C.
//! Tolerance: `1e-17 + 64 eps R` rad.
