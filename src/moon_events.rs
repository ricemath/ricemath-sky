//! Moonrise, lunar transit and moonset.
//!
//! Status: planned. Row `MOON-RISE-SET` writes this module and its test file `tests/moon_events.rs`, and
//! sets `status: implemented` in `spec/moon_events.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn moon_rise_set(jd_ut1_start: f64, delta_t: f64, latitude: f64, longitude: f64) -> Result<DayEvents, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv`, the functions of the same names.
//!
//! Calls `crate::riseset::rise_transit_set` with the body function of
//! `crate::moon::moon_position` (apparent right ascension and declination) and the standard
//! altitude `0.7275 parallax - 0.5667 degree` (`parallax` of the same `MoonPosition`, the
//! degrees times `pi / 180`). The input checks and the errors are those of
//! `rise_transit_set`. `DayEvents` is `crate::riseset::DayEvents`. The Moon rises about 50
//! minutes later each day: some days have no moonrise or no moonset (`Absent` rows, `None`).
//! Tolerance as `rise_transit_set`.
