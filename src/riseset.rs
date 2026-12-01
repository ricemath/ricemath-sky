//! The search for the rise, upper transit and set of a body within one day, for any body function.
//!
//! Status: planned. Row `RISE-TRANSIT-SET-SEARCH` writes this module and its test file `tests/riseset.rs`, and
//! sets `status: implemented` in `spec/riseset.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn rise_transit_set<F: Fn(f64) -> Result<BodyState, Error>>(jd_ut1_start: f64, delta_t: f64, latitude: f64, longitude: f64, body: F) -> Result<DayEvents, Error>
//! ```
//!
//! Types to write in this module (keep the names and the fields):
//!
//! ```text
//! /// The apparent place of a body at one time, and the altitude that defines its rise and set.
//! #[derive(Clone, Copy, Debug, PartialEq)]
//! pub struct BodyState {
//!     /// The apparent right ascension, radians.
//!     pub right_ascension: f64,
//!     /// The apparent declination, radians.
//!     pub declination: f64,
//!     /// The geometric altitude of the centre at the rise and the set, radians (for example
//!     /// `crate::constants::SUN_RISE_SET_ALTITUDE`).
//!     pub standard_altitude: f64,
//! }
//!
//! /// The events of one day: each is a UT1 Julian day, or `None` when it does not happen.
//! #[derive(Clone, Copy, Debug, PartialEq)]
//! pub struct DayEvents {
//!     /// The first rise in the day.
//!     pub rise: Option<f64>,
//!     /// The first upper transit (hour angle 0) in the day.
//!     pub transit: Option<f64>,
//!     /// The first set in the day.
//!     pub set: Option<f64>,
//! }
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv`, the functions of the same names.
//!
//! Inputs, in this order: `jd_ut1_start` with `crate::error::check_jd`; `delta_t` (seconds,
//! TT - UT1) with `crate::error::check_delta_t`; `latitude` with
//! `crate::error::check_latitude`; `longitude` (east positive) finite and at most `2 pi` in
//! magnitude (name `"longitude"`). The body function gets a TT Julian day and gives a
//! `BodyState`; its error is returned as it is; a state with a non-finite value or
//! `|declination| > pi/2` gives `Error::NoValue`.
//!
//! Method (the fixtures define the result by it; keep it):
//!
//! ```text
//! t_i = jd_ut1_start + i / 24, i = 0 ..= 24                 (25 samples, one day)
//! at a UT1 time t: s = body(t + delta_t / 86400)
//!     H(t) = longitude + greenwich_apparent_sidereal_time(t, t + delta_t / 86400) - s.right_ascension,
//!            reduced to (-pi, pi]
//!     g(t) = equatorial_to_horizontal(H, s.declination, latitude).altitude - s.standard_altitude
//! rise:    the first i with g(t_i) < 0 <= g(t_i+1)
//! set:     the first i with g(t_i) >= 0 > g(t_i+1)
//! transit: the first i with H(t_i) < 0 <= H(t_i+1) and H(t_i+1) - H(t_i) < pi
//! each bracket [a, b]: bisection on the sign of g (or H) while b - a > 2^-30 day; the result is (a + b) / 2
//! ```
//!
//! Two crossings within one hour (a grazing body) are not found: that is the stated
//! definition. The fixture rows avoid samples within 1e-7 rad of a tie. Tolerance:
//! `1e-8 + 1e-11 / |g'|` day (`g'` in rad per day at the root).
