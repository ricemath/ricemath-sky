//! Replays all fixture routes and writes a deterministic validation report.

#[path = "validation/fixture_inventory.rs"]
mod fixture_inventory;

use core::fmt::Write as _;
use ricemath_sky::{
    BodyState, Error, Quarter, Twilight, angular_separation, bright_limb_angle, calendar_date,
    delta_t, ecliptic_to_equatorial, equatorial_to_horizontal, geocentric_observer,
    greenwich_apparent_sidereal_time, greenwich_mean_sidereal_time, illuminated_fraction,
    julian_day, mean_obliquity, moon_illumination, moon_position, moon_rise_set, next_moon_quarter,
    nutation, phase_angle, refraction_from_apparent, refraction_from_true, rise_transit_set,
    sun_position, sun_rise_set, topocentric_equatorial, tt_from_ut1, twilight, ut1_from_tt,
};

macro_rules! record {
    ($entries:expr, $route:ident, $name:literal, $adapter:expr) => {
        $entries.push(($name, common::$route($name, $adapter)?));
    };
}

fn arguments<const N: usize>(a: &[f64]) -> Result<&[f64; N], Error> {
    a.try_into().map_err(|_| Error::NoValue {
        reason: "wrong fixture argument count",
    })
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let path = std::env::args_os().nth(1).ok_or("expected output path")?;
    let mut entries = Vec::new();
    report_frames(&mut entries)?;
    report_illumination(&mut entries)?;
    report_moon(&mut entries)?;
    report_moon_events(&mut entries)?;
    report_parallax(&mut entries)?;
    report_phases(&mut entries)?;
    report_refraction(&mut entries)?;
    report_riseset(&mut entries)?;
    report_sun(&mut entries)?;
    report_sun_events(&mut entries)?;
    report_time(&mut entries)?;
    let counts = common::row_counts()?;
    if !fixture_inventory::covers_plan(&counts)
        || entries.len() != fixture_inventory::PLAN.len()
        || counts.len() != entries.len()
        || entries
            .iter()
            .any(|(name, report)| counts.get(*name) != Some(&report.rows))
        || counts
            .keys()
            .any(|name| entries.iter().filter(|(n, _)| n == name).count() != 1)
    {
        return Err("report must cover every fixture function".into());
    }
    let mut json = String::from("[\n");
    for (i, (name, r)) in entries.iter().enumerate() {
        let comma = if i + 1 == entries.len() { "" } else { "," };
        writeln!(
            json,
            "  {{\"name\":\"{name}\",\"rows\":{},\"error_rows\":{},\"absent_rows\":{},\"x_rows\":{},\"worst\":{:.3e}}}{comma}",
            r.rows, r.error_rows, r.absent_rows, r.x_rows, r.worst
        )?;
    }
    json.push_str("]\n");
    std::fs::write(path, json)?;
    Ok(())
    Ok(())
}

fn report_frames(entries: &mut Vec<(&'static str, common::Report)>) -> Result<(), Box<dyn core::error::Error>> {
    record!(entries, replay, "mean_obliquity", |_, a| {
        let &[a0] = arguments(a)?;
        mean_obliquity(a0)
    });
    record!(entries, replay, "nutation", |v, a| {
        let &[a0] = arguments(a)?;
        nutation(a0)
            .and_then(|n| common::pick(v, &[("longitude", n.longitude), ("obliquity", n.obliquity)]))
    });
    record!(entries, replay, "ecliptic_to_equatorial", |v, a| {
        let &[a0, a1, a2] = arguments(a)?;
        ecliptic_to_equatorial(a0, a1, a2).and_then(|q| {
            common::pick(
                v,
                &[
                    ("right_ascension", q.right_ascension),
                    ("declination", q.declination),
                ],
            )
        })
    });
    record!(entries, replay, "equatorial_to_horizontal", |v, a| {
        let &[a0, a1, a2] = arguments(a)?;
        equatorial_to_horizontal(a0, a1, a2)
            .and_then(|h| common::pick(v, &[("azimuth", h.azimuth), ("altitude", h.altitude)]))
    });
    record!(entries, replay, "greenwich_mean_sidereal_time", |_, a| {
        let &[a0] = arguments(a)?;
        greenwich_mean_sidereal_time(a0)
    });
    record!(
        entries,
        replay,
        "greenwich_apparent_sidereal_time",
        |_, a| {
            let &[a0, a1] = arguments(a)?;
            greenwich_apparent_sidereal_time(a0, a1)
        }
    );
    record!(entries, replay, "angular_separation", |_, a| {
        let &[a0, a1, a2, a3] = arguments(a)?;
        angular_separation(a0, a1, a2, a3)
    });
    Ok(())
}

fn report_illumination(entries: &mut Vec<(&'static str, common::Report)>) -> Result<(), Box<dyn core::error::Error>> {
    record!(entries, replay, "phase_angle", |_, a| {
        let &[a0, a1, a2] = arguments(a)?;
        phase_angle(a0, a1, a2)
    });
    record!(entries, replay, "illuminated_fraction", |_, a| {
        let &[a0] = arguments(a)?;
        illuminated_fraction(a0)
    });
    record!(entries, replay, "bright_limb_angle", |_, a| {
        let &[a0, a1, a2, a3] = arguments(a)?;
        bright_limb_angle(a0, a1, a2, a3)
    });
    Ok(())
}

fn report_moon(entries: &mut Vec<(&'static str, common::Report)>) -> Result<(), Box<dyn core::error::Error>> {
    record!(entries, replay, "moon_position", |v, a| {
        let &[a0] = arguments(a)?;
        moon_position(a0).and_then(|m| {
            common::pick(
                v,
                &[
                    ("longitude", m.longitude),
                    ("latitude", m.latitude),
                    ("distance", m.distance),
                    ("parallax", m.parallax),
                    ("apparent_longitude", m.apparent_longitude),
                    ("right_ascension", m.right_ascension),
                    ("declination", m.declination),
                ],
            )
        })
    });
    Ok(())
}

fn report_moon_events(entries: &mut Vec<(&'static str, common::Report)>) -> Result<(), Box<dyn core::error::Error>> {
    record!(entries, replay_events, "moon_rise_set", |v, a| {
        let &[a0, a1, a2, a3] = arguments(a)?;
        moon_rise_set(a0, a1, a2, a3).map(|e| match v {
            "rise" => e.rise,
            "transit" => e.transit,
            _ => e.set,
        })
    });
    Ok(())
}

fn report_parallax(entries: &mut Vec<(&'static str, common::Report)>) -> Result<(), Box<dyn core::error::Error>> {
    record!(entries, replay, "geocentric_observer", |v, a| {
        let &[a0, a1] = arguments(a)?;
        geocentric_observer(a0, a1)
            .and_then(|o| common::pick(v, &[("rho_sin", o.rho_sin), ("rho_cos", o.rho_cos)]))
    });
    record!(entries, replay, "topocentric_equatorial", |v, a| {
        let &[a0, a1, a2, a3, a4, a5] = arguments(a)?;
        topocentric_equatorial(a0, a1, a2, a3, a4, a5).and_then(|q| {
            common::pick(
                v,
                &[
                    ("right_ascension", q.right_ascension),
                    ("declination", q.declination),
                ],
            )
        })
    });
    Ok(())
}

fn report_phases(entries: &mut Vec<(&'static str, common::Report)>) -> Result<(), Box<dyn core::error::Error>> {
    record!(entries, replay, "moon_illumination", |v, a| {
        let &[a0] = arguments(a)?;
        moon_illumination(a0).and_then(|m| {
            common::pick(
                v,
                &[
                    ("elongation", m.elongation),
                    ("phase_angle", m.phase_angle),
                    ("illuminated_fraction", m.illuminated_fraction),
                ],
            )
        })
    });
    record!(entries, replay, "next_moon_quarter", |v, a| {
        let &[a0] = arguments(a)?;
        next_moon_quarter(a0).map(|q| {
            if v == "quarter" {
                match q.quarter {
                    Quarter::New => 0.0,
                    Quarter::FirstQuarter => 1.0,
                    Quarter::Full => 2.0,
                    Quarter::LastQuarter => 3.0,
                    _ => f64::NAN,
                }
            } else {
                q.jd_tt
            }
        })
    });
    Ok(())
}

fn report_refraction(entries: &mut Vec<(&'static str, common::Report)>) -> Result<(), Box<dyn core::error::Error>> {
    record!(entries, replay, "refraction_from_apparent", |_, a| {
        let &[a0, a1, a2] = arguments(a)?;
        refraction_from_apparent(a0, a1, a2)
    });
    record!(entries, replay, "refraction_from_true", |_, a| {
        let &[a0, a1, a2] = arguments(a)?;
        refraction_from_true(a0, a1, a2)
    });
    Ok(())
}

fn report_riseset(entries: &mut Vec<(&'static str, common::Report)>) -> Result<(), Box<dyn core::error::Error>> {
    record!(entries, replay_events, "rise_transit_set", |v, a| {
        let &[a0, a1, a2, a3, a4, a5, a6] = arguments(a)?;
        rise_transit_set(a0, a1, a2, a3, |_| {
            Ok(BodyState {
                right_ascension: a4,
                declination: a5,
                standard_altitude: a6,
            })
        })
        .map(|e| match v {
            "rise" => e.rise,
            "transit" => e.transit,
            _ => e.set,
        })
    });
    Ok(())
}

fn report_sun(entries: &mut Vec<(&'static str, common::Report)>) -> Result<(), Box<dyn core::error::Error>> {
    record!(entries, replay, "sun_position", |v, a| {
        let &[a0] = arguments(a)?;
        sun_position(a0).and_then(|s| {
            common::pick(
                v,
                &[
                    ("true_longitude", s.true_longitude),
                    ("apparent_longitude", s.apparent_longitude),
                    ("distance", s.distance),
                    ("right_ascension", s.right_ascension),
                    ("declination", s.declination),
                ],
            )
        })
    });
    Ok(())
}

fn report_sun_events(entries: &mut Vec<(&'static str, common::Report)>) -> Result<(), Box<dyn core::error::Error>> {
    record!(entries, replay_events, "sun_rise_set", |v, a| {
        let &[a0, a1, a2, a3] = arguments(a)?;
        sun_rise_set(a0, a1, a2, a3).map(|e| match v {
            "rise" => e.rise,
            "transit" => e.transit,
            _ => e.set,
        })
    });
    record!(entries, replay_events, "twilight", |v, a| {
        let &[a0, a1, a2, a3] = arguments(a)?;
        let (kind_name, field) = v.split_once('/').ok_or(Error::NoValue {
            reason: "missing twilight kind",
        })?;
        let kind = match kind_name {
            "civil" => Twilight::Civil,
            "nautical" => Twilight::Nautical,
            "astronomical" => Twilight::Astronomical,
            _ => {
                return Err(Error::NoValue {
                    reason: "unknown twilight kind",
                });
            }
        };
        twilight(a0, a1, a2, a3, kind).map(|e| match field {
            "rise" => e.rise,
            "transit" => e.transit,
            _ => e.set,
        })
    });
    Ok(())
}

fn report_time(entries: &mut Vec<(&'static str, common::Report)>) -> Result<(), Box<dyn core::error::Error>> {
    record!(entries, replay, "julian_day", |_, a| {
        let &[a0, a1, a2] = arguments(a)?;
        julian_day(common::int(a0)?, common::uint(a1)?, a2)
    });
    record!(entries, replay, "calendar_date", |v, a| {
        let &[a0] = arguments(a)?;
        calendar_date(a0).and_then(|d| {
            common::pick(
                v,
                &[
                    ("year", f64::from(d.year)),
                    ("month", f64::from(d.month)),
                    ("day", d.day),
                ],
            )
        })
    });
    record!(entries, replay, "delta_t", |_, a| {
        let &[a0] = arguments(a)?;
        delta_t(a0)
    });
    record!(entries, replay, "tt_from_ut1", |_, a| {
        let &[a0, a1] = arguments(a)?;
        tt_from_ut1(a0, a1)
    });
    record!(entries, replay, "ut1_from_tt", |_, a| {
        let &[a0, a1] = arguments(a)?;
        ut1_from_tt(a0, a1)
    });
    Ok(())
}
