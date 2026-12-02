//! Checks of the fixture file itself: it holds every function of the plan, each value row has a
//! bound, and the hard cases of `PLAN.md` have rows.

mod common;

use std::collections::HashMap;

use common::{Table, num};

const PLAN: [&str; 27] = [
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

#[test]
fn the_file_holds_the_plan() {
    let counts = common::row_counts();
    assert_plan_inventory(&counts);
}

fn assert_plan_inventory(counts: &HashMap<String, usize>) {
    let mut names: Vec<&str> = counts.keys().map(String::as_str).collect();
    names.sort_unstable();
    assert_eq!(names, PLAN.to_vec());
    // C10 describes the original inventory; denser oracle grids may add rows.
    assert!(
        counts.values().sum::<usize>() >= 3484,
        "too few fixture rows"
    );
}

#[test]
fn the_plan_accepts_the_reported_dense_row_count() {
    let mut counts: HashMap<String, usize> =
        PLAN.iter().map(|name| ((*name).to_owned(), 1)).collect();
    *counts.get_mut("sun_position").unwrap() += 33_058 - PLAN.len();
    assert_plan_inventory(&counts);
}

#[test]
#[should_panic(expected = "too few fixture rows")]
fn the_plan_rejects_an_inventory_below_the_original_size() {
    let mut counts: HashMap<String, usize> =
        PLAN.iter().map(|name| ((*name).to_owned(), 1)).collect();
    *counts.get_mut("sun_position").unwrap() += 3483 - PLAN.len();
    assert_plan_inventory(&counts);
}

#[test]
fn value_rows_have_a_bound_and_error_rows_have_none() {
    let t = Table::read();
    let (cf, cv, ce, co, ct, cp) = (
        t.col("function"),
        t.col("variant"),
        t.col("error"),
        t.col("o"),
        t.col("tol"),
        t.col("period"),
    );
    for r in &t.rows {
        if r[ce] == "-" {
            let tol = num(&r[ct]);
            assert!(num(&r[co]).is_finite(), "{r:?}");
            // Integer fields are exact; a Julian day of 0 has tol 4 eps |o| = 0.
            let exact = matches!(r[cv].as_str(), "year" | "month" | "quarter");
            assert!(
                if exact {
                    tol.to_bits() == 0
                } else {
                    (0.0..1e-5).contains(&tol)
                },
                "{r:?}"
            );
            assert!(r[cp] == "-" || r[cp] == "tau", "{r:?}");
        } else {
            assert_eq!(r[co], "-", "{r:?} of {}", r[cf]);
        }
    }
}

/// The hard cases of `PLAN.md` (design point C10) have rows.
#[test]
fn the_hard_cases_have_rows() {
    let t = Table::read();
    let (cf, ca1, ca2, ce, co) = (
        t.col("function"),
        t.col("a1"),
        t.col("a2"),
        t.col("error"),
        t.col("o"),
    );
    let has = |f: &dyn Fn(&Vec<String>) -> bool| t.rows.iter().any(f);
    // A latitude at the pole (the asin form fails) and dates at the ends of the range.
    assert!(has(
        &|r| r[cf] == "ecliptic_to_equatorial" && r[ca2] == "1.5707963267948966"
    ));
    assert!(has(
        &|r| r[cf] == "greenwich_mean_sidereal_time" && r[ca1] == "2816795.0"
    ));
    assert!(has(&|r| r[cf] == "moon_position" && r[ca1] == "2086295.0"));
    // A tiny and a near-pi separation.
    assert!(has(&|r| r[cf] == "angular_separation"
        && r[ce] == "-"
        && num(&r[co]) < 1e-9));
    // The fraction near the new Moon (the textbook form cancels).
    assert!(has(&|r| r[cf] == "illuminated_fraction"
        && r[ce] == "-"
        && num(&r[co]) > 0.0
        && num(&r[co]) < 1e-12));
    // Polar day and night, days without a moonrise.
    for f in [
        "sun_rise_set",
        "twilight",
        "moon_rise_set",
        "rise_transit_set",
    ] {
        assert!(has(&|r| r[cf] == f && r[ce] == "Absent"), "{f}");
    }
    // The year 0, a negative year, and the delta-T join at 1900.
    assert!(has(&|r| r[cf] == "julian_day" && r[ca1] == "0.0"));
    assert!(has(&|r| r[cf] == "julian_day" && r[ca1] == "-9999.0"));
    assert!(has(&|r| r[cf] == "delta_t" && r[ca1] == "1900.0"));
}
