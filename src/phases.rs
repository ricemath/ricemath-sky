//! The illumination of the Moon at a time, and the time of the next quarter (new, first quarter, full, last quarter).
//!
//! Status: planned. Row `MOON-PHASES` writes this module and its test file `tests/phases.rs`, and
//! sets `status: implemented` in `spec/phases.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn moon_illumination(jd_tt: f64) -> Result<MoonIllumination, Error>
//! pub fn next_moon_quarter(jd_tt: f64) -> Result<MoonQuarter, Error>
//! ```
//!
//! Types to write in this module (keep the names and the fields):
//!
//! ```text
//! /// The illumination of the Moon seen from the centre of the Earth.
//! #[derive(Clone, Copy, Debug, PartialEq)]
//! pub struct MoonIllumination {
//!     /// The angle between the Sun and the Moon, radians in [0, pi].
//!     pub elongation: f64,
//!     /// The phase angle (Sun - Moon - Earth), radians in [0, pi].
//!     pub phase_angle: f64,
//!     /// The illuminated fraction of the disk, in [0, 1].
//!     pub illuminated_fraction: f64,
//! }
//!
//! /// A principal phase of the Moon.
//! #[derive(Clone, Copy, Debug, PartialEq, Eq)]
//! #[non_exhaustive]
//! pub enum Quarter {
//!     /// The apparent longitudes of the Moon and the Sun are equal.
//!     New,
//!     /// The Moon is 90 degrees east of the Sun.
//!     FirstQuarter,
//!     /// 180 degrees.
//!     Full,
//!     /// 270 degrees.
//!     LastQuarter,
//! }
//!
//! /// The next principal phase after a time.
//! #[derive(Clone, Copy, Debug, PartialEq)]
//! pub struct MoonQuarter {
//!     /// Which phase.
//!     pub quarter: Quarter,
//!     /// Its time, TT Julian day.
//!     pub jd_tt: f64,
//! }
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv`, the functions of the same names.
//!
//! Inputs: `jd_tt` with `crate::error::check_jd("jd_tt", ..)`. Errors of the position
//! functions are returned as they are.
//!
//! ```text
//! moon_illumination: s = sun_position(jd_tt), m = moon_position(jd_tt)
//!     elongation = angular_separation(s.apparent_longitude, 0, m.apparent_longitude, m.latitude)
//!     phase_angle = crate::illumination::phase_angle(elongation, s.distance * ASTRONOMICAL_UNIT_KM, m.distance)
//!     illuminated_fraction = crate::illumination::illuminated_fraction(phase_angle)
//! next_moon_quarter:
//!     q(t) = wrap_tau(moon_position(t).apparent_longitude - sun_position(t).apparent_longitude)
//!     k = 1 + (the number of j in 1, 2, 3 with q(start) >= j pi / 2);  target = k pi / 2
//!     g(t) = q(t) - target reduced to (-pi, pi]
//!     a = start; step b = a + 1 day (at most 10 steps) until g(a) < 0 <= g(b)
//!     bisection on the sign of g while b - a > 2^-30 day; jd_tt = (a + b) / 2
//!     quarter = [New, FirstQuarter, Full, LastQuarter][k mod 4]
//! ```
//!
//! Fixture variants: `elongation`, `phase_angle`, `illuminated_fraction`; `quarter` (the index
//! 0 to 3 of `Quarter` as a number, exact) and `jd_tt`. Tolerances: `3e-10` rad, `2e-10`
//! (fraction), `1e-8` day.
