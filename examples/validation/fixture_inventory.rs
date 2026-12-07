//! Inventory rules shared by the validation report and its regression tests.

use std::collections::HashMap;

pub(super) const PLAN: [&str; 27] = [
    "angular_separation",
    "bright_limb_angle",
    "calendar_date",
    "delta_t",
    "ecliptic_to_equatorial",
    "equatorial_to_horizontal",
    "geocentric_observer",
    "greenwich_apparent_sidereal_time",
    "greenwich_mean_sidereal_time",
    "illuminated_fraction",
    "julian_day",
    "mean_obliquity",
    "moon_illumination",
    "moon_position",
    "moon_rise_set",
    "next_moon_quarter",
    "nutation",
    "phase_angle",
    "refraction_from_apparent",
    "refraction_from_true",
    "rise_transit_set",
    "sun_position",
    "sun_rise_set",
    "topocentric_equatorial",
    "tt_from_ut1",
    "twilight",
    "ut1_from_tt",
];

/// Check function coverage and the original minimum inventory, independent of grid density.
pub(super) fn covers_plan(counts: &HashMap<String, usize>) -> bool {
    counts.len() == PLAN.len()
        && PLAN
            .iter()
            .all(|name| counts.get(*name).is_some_and(|count| *count > 0))
        && counts.values().sum::<usize>() >= 3484
}
