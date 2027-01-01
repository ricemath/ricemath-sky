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
mod numeric_slope;

pub mod batch;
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
    angular_separation, angular_separation_f32, angular_separation_ratio, ecliptic_to_equatorial,
    ecliptic_to_equatorial_f32, ecliptic_to_equatorial_ratio, equatorial_to_horizontal,
    equatorial_to_horizontal_f32, equatorial_to_horizontal_ratio, greenwich_apparent_sidereal_time,
    greenwich_apparent_sidereal_time_f32, greenwich_apparent_sidereal_time_ratio,
    greenwich_mean_sidereal_time, greenwich_mean_sidereal_time_f32,
    greenwich_mean_sidereal_time_ratio, mean_obliquity, mean_obliquity_f32, mean_obliquity_ratio,
    nutation, nutation_f32, nutation_ratio,
};
pub use illumination::{
    bright_limb_angle, bright_limb_angle_f32, bright_limb_angle_ratio, illuminated_fraction,
    illuminated_fraction_f32, illuminated_fraction_ratio, phase_angle, phase_angle_f32,
    phase_angle_ratio,
};
pub use moon::{MoonPosition, moon_position, moon_position_f32, moon_position_ratio};
pub use moon_events::moon_rise_set;
pub use parallax::{
    ObserverPosition, geocentric_observer, geocentric_observer_f32, geocentric_observer_ratio,
    topocentric_equatorial, topocentric_equatorial_f32, topocentric_equatorial_ratio,
};
pub use phases::{
    MoonIllumination, MoonQuarter, Quarter, moon_illumination, moon_illumination_f32,
    moon_illumination_ratio, next_moon_quarter, next_moon_quarter_f32, next_moon_quarter_ratio,
};
pub use refraction::{
    refraction_from_apparent, refraction_from_apparent_f32, refraction_from_apparent_ratio,
    refraction_from_true, refraction_from_true_f32, refraction_from_true_ratio,
};
pub use riseset::{BodyState, DayEvents, rise_transit_set};
pub use sun::{SunPosition, sun_position, sun_position_f32, sun_position_ratio};
pub use sun_events::{
    Twilight, sun_rise_set, sun_rise_set_f32, sun_rise_set_ratio, twilight, twilight_f32,
    twilight_ratio,
};
pub use time::{
    calendar_date, calendar_date_f32, calendar_date_ratio, delta_t, delta_t_f32, delta_t_ratio,
    julian_day, julian_day_f32, julian_day_ratio, tt_from_ut1, tt_from_ut1_f32, tt_from_ut1_ratio,
    ut1_from_tt, ut1_from_tt_f32, ut1_from_tt_ratio,
};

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
