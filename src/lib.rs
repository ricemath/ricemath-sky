//! Practical astronomy in `f64`: time scales, frames, the Sun and the Moon, rise, transit and
//! set, twilight, and the phases of the Moon.
//!
//! Citation: source: none (no external source text was read); locator: missing; read: none.
//!
//! The crate gives the Julian day of a calendar date and back, the difference `TT - UT1`
//! (delta T) of a stated rule, the obliquity of the ecliptic and the nutation, the change of
//! ecliptic, equatorial and horizontal coordinates, the sidereal time, the position of the Sun
//! (to about 0.01 degree) and of the Moon (a truncated lunar series, to about 10 arcseconds),
//! the parallax of a near body and the atmospheric refraction, the times of rise, transit and
//! set of a body (and of twilight), and the illumination and the quarters of the Moon. Every
//! function returns a value or an [`Error`]. No ephemeris file is read.
//!
//! Units: angles in radians (a right ascension, an azimuth or a sidereal time in
//! `[0, 2 pi)`), times as Julian days (the time scale is in the argument name: `jd_tt` is TT,
//! `jd_ut1` is UT1), delta T in seconds, distances in kilometres (the Moon, the observer) or
//! astronomical units (the Sun). Longitudes are positive to the east.
//!
//! All model functions and result types are available both in their modules and at the crate root.
//!
//! ```
//! use ricemath_sky::{
//!     sun_position, moon_position, geocentric_observer, topocentric_equatorial,
//!     refraction_from_apparent, refraction_from_true, rise_transit_set, phase_angle,
//!     illuminated_fraction, bright_limb_angle, sun_rise_set, twilight, moon_rise_set,
//!     moon_illumination, next_moon_quarter, SunPosition, MoonPosition, ObserverPosition,
//!     BodyState, DayEvents, Twilight, Quarter, MoonIllumination, MoonQuarter,
//! };
//! let sun: SunPosition = sun_position(2_451_545.0)?;
//! let moon: MoonPosition = moon_position(2_451_545.0)?;
//! assert!(sun.distance > 0.0 && moon.distance > 0.0);
//! # Ok::<(), ricemath_sky::Error>(())
//! ```
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_sky::{ecliptic_to_equatorial, julian_day, mean_obliquity};
//! let jd = julian_day(2000, 1, 1.5).unwrap();
//! assert_eq!(jd, 2_451_545.0);
//! let e = mean_obliquity(jd).unwrap();
//! let q = ecliptic_to_equatorial(0.0, 0.0, e).unwrap();
//! assert_eq!(q.declination, 0.0);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod error;
mod math;
mod number;

pub mod constants;
pub mod constellations;
pub mod frames;
pub mod illumination;
pub mod moon;
pub mod moon_events;
pub mod parallax;
pub mod phases;
pub mod planet_events;
pub mod refraction;
pub mod riseset;
pub mod sun;
pub mod sun_events;
pub mod time;
pub mod uncertain;
pub mod whole_task;

pub use error::Error;
pub use frames::{Equatorial, Horizontal, Nutation};
pub use number::{ExactNumber, Fraction};
pub use time::CalendarDate;

// Root-level functions and result types.
pub use frames::{
    angular_separation, ecliptic_to_equatorial, equatorial_to_horizontal,
    greenwich_apparent_sidereal_time, greenwich_mean_sidereal_time, mean_obliquity, nutation,
};
pub use illumination::{bright_limb_angle, illuminated_fraction, phase_angle};
pub use moon::{MoonPosition, moon_position};
pub use moon_events::moon_rise_set;
pub use parallax::{ObserverPosition, geocentric_observer, topocentric_equatorial};
pub use phases::{MoonIllumination, MoonQuarter, Quarter, moon_illumination, next_moon_quarter};
pub use refraction::{refraction_from_apparent, refraction_from_true};
pub use riseset::{BodyState, DayEvents, rise_transit_set};
pub use sun::{SunPosition, sun_position};
pub use sun_events::{Twilight, sun_rise_set, twilight};
pub use time::{calendar_date, delta_t, julian_day, tt_from_ut1, ut1_from_tt};

/// The crate version, from `Cargo.toml`.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(super::VERSION.starts_with("0."));
    }
}
