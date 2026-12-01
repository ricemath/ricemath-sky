//! Sunrise, solar transit and sunset, and civil, nautical and astronomical twilight.
//!
//! Status: planned. Row `SUN-RISE-SET-TWILIGHT` writes this module and its test file `tests/sun_events.rs`, and
//! sets `status: implemented` in `spec/sun_events.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn sun_rise_set(jd_ut1_start: f64, delta_t: f64, latitude: f64, longitude: f64) -> Result<DayEvents, Error>
//! pub fn twilight(jd_ut1_start: f64, delta_t: f64, latitude: f64, longitude: f64, kind: Twilight) -> Result<DayEvents, Error>
//! ```
//!
//! Types to write in this module (keep the names and the fields):
//!
//! ```text
//! /// The kind of twilight: the depression of the centre of the Sun below the horizon.
//! #[derive(Clone, Copy, Debug, PartialEq, Eq)]
//! #[non_exhaustive]
//! pub enum Twilight {
//!     /// 6 degrees.
//!     Civil,
//!     /// 12 degrees.
//!     Nautical,
//!     /// 18 degrees.
//!     Astronomical,
//! }
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv`, the functions of the same names.
//!
//! Both functions call `crate::riseset::rise_transit_set` with the body function
//! `|jd_tt| crate::sun::sun_position(jd_tt)` mapped to a `BodyState` (apparent right ascension
//! and declination) and the standard altitude `crate::constants::SUN_RISE_SET_ALTITUDE`
//! (-50 arcminutes) or `-6`, `-12`, `-18` degrees (`* pi / 180`) for the twilight kinds. The
//! input checks and the errors are those of `rise_transit_set`. `DayEvents` is
//! `crate::riseset::DayEvents`: for twilight, `rise` is the start of the morning twilight
//! (dawn), `set` the end of the evening twilight (dusk), `transit` the solar noon.
//!
//! Fixture variants: `rise`, `transit`, `set` (sunrise) and `civil/rise` .. `astronomical/set`
//! (twilight); polar day and night give `Absent` rows (`None`). Tolerance as
//! `rise_transit_set`.
