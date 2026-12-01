//! Replays all fixture routes and writes a deterministic validation report.

#[path = "../tests/common/mod.rs"]
mod common;

use core::fmt::Write as _;
use ricemath_sky::{
    BodyState, Error, Quarter, Twilight, angular_separation, bright_limb_angle, calendar_date,
    delta_t, ecliptic_to_equatorial, equatorial_to_horizontal, geocentric_observer,
    greenwich_apparent_sidereal_time, greenwich_mean_sidereal_time, illuminated_fraction,
    julian_day, mean_obliquity, moon_illumination, moon_position, moon_rise_set, next_moon_quarter,
    nutation, phase_angle, refraction_from_apparent, refraction_from_true, rise_transit_set,
    sun_position, sun_rise_set, topocentric_equatorial, tt_from_ut1, twilight, ut1_from_tt,
};

fn arguments<const N: usize>(a: &[f64]) -> Result<&[f64; N], Error> {
    a.try_into().map_err(|_| Error::NoValue {
        reason: "wrong fixture argument count",
    })
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let path = std::env::args_os().nth(1).ok_or("expected output path")?;
    let mut entries = Vec::new();
    report_frames(&mut entries);
    report_illumination(&mut entries);
    report_moon(&mut entries);
    report_moon_events(&mut entries);
    report_parallax(&mut entries);
    report_phases(&mut entries);
    report_refraction(&mut entries);
    report_riseset(&mut entries);
    report_sun(&mut entries);
    report_sun_events(&mut entries);
    report_time(&mut entries);
    let counts = common::row_counts();
    if entries.len() != 27
        || counts.len() != entries.len()
        || entries
            .iter()
            .any(|(name, report)| counts.get(*name) != Some(&report.rows))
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
}

fn report_frames(entries: &mut Vec<(&'static str, common::Report)>) {
    entries.push((
        "mean_obliquity",
        common::replay("mean_obliquity", |_, a| {
            let &[a0] = arguments(a)?;
            mean_obliquity(a0)
        }),
    ));
    entries.push((
        "nutation",
        common::replay("nutation", |v, a| {
            let &[a0] = arguments(a)?;
            nutation(a0)
                .map(|n| common::pick(v, &[("longitude", n.longitude), ("obliquity", n.obliquity)]))
        }),
    ));
    entries.push((
        "ecliptic_to_equatorial",
        common::replay("ecliptic_to_equatorial", |v, a| {
            let &[a0, a1, a2] = arguments(a)?;
            ecliptic_to_equatorial(a0, a1, a2).map(|q| {
                common::pick(
                    v,
                    &[
                        ("right_ascension", q.right_ascension),
                        ("declination", q.declination),
                    ],
                )
            })
        }),
    ));
    entries.push((
        "equatorial_to_horizontal",
        common::replay("equatorial_to_horizontal", |v, a| {
            let &[a0, a1, a2] = arguments(a)?;
            equatorial_to_horizontal(a0, a1, a2)
                .map(|h| common::pick(v, &[("azimuth", h.azimuth), ("altitude", h.altitude)]))
        }),
    ));
    entries.push((
        "greenwich_mean_sidereal_time",
        common::replay("greenwich_mean_sidereal_time", |_, a| {
            let &[a0] = arguments(a)?;
            greenwich_mean_sidereal_time(a0)
        }),
    ));
    entries.push((
        "greenwich_apparent_sidereal_time",
        common::replay("greenwich_apparent_sidereal_time", |_, a| {
            let &[a0, a1] = arguments(a)?;
            greenwich_apparent_sidereal_time(a0, a1)
        }),
    ));
    entries.push((
        "angular_separation",
        common::replay("angular_separation", |_, a| {
            let &[a0, a1, a2, a3] = arguments(a)?;
            angular_separation(a0, a1, a2, a3)
        }),
    ));
}

fn report_illumination(entries: &mut Vec<(&'static str, common::Report)>) {
    entries.push((
        "phase_angle",
        common::replay("phase_angle", |_, a| {
            let &[a0, a1, a2] = arguments(a)?;
            phase_angle(a0, a1, a2)
        }),
    ));
    entries.push((
        "illuminated_fraction",
        common::replay("illuminated_fraction", |_, a| {
            let &[a0] = arguments(a)?;
            illuminated_fraction(a0)
        }),
    ));
    entries.push((
        "bright_limb_angle",
        common::replay("bright_limb_angle", |_, a| {
            let &[a0, a1, a2, a3] = arguments(a)?;
            bright_limb_angle(a0, a1, a2, a3)
        }),
    ));
}

fn report_moon(entries: &mut Vec<(&'static str, common::Report)>) {
    entries.push((
        "moon_position",
        common::replay("moon_position", |v, a| {
            let &[a0] = arguments(a)?;
            moon_position(a0).map(|m| {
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
        }),
    ));
}

fn report_moon_events(entries: &mut Vec<(&'static str, common::Report)>) {
    entries.push((
        "moon_rise_set",
        common::replay_events("moon_rise_set", |v, a| {
            let &[a0, a1, a2, a3] = arguments(a)?;
            moon_rise_set(a0, a1, a2, a3).map(|e| match v {
                "rise" => e.rise,
                "transit" => e.transit,
                _ => e.set,
            })
        }),
    ));
}

fn report_parallax(entries: &mut Vec<(&'static str, common::Report)>) {
    entries.push((
        "geocentric_observer",
        common::replay("geocentric_observer", |v, a| {
            let &[a0, a1] = arguments(a)?;
            geocentric_observer(a0, a1)
                .map(|o| common::pick(v, &[("rho_sin", o.rho_sin), ("rho_cos", o.rho_cos)]))
        }),
    ));
    entries.push((
        "topocentric_equatorial",
        common::replay("topocentric_equatorial", |v, a| {
            let &[a0, a1, a2, a3, a4, a5] = arguments(a)?;
            topocentric_equatorial(a0, a1, a2, a3, a4, a5).map(|q| {
                common::pick(
                    v,
                    &[
                        ("right_ascension", q.right_ascension),
                        ("declination", q.declination),
                    ],
                )
            })
        }),
    ));
}

fn report_phases(entries: &mut Vec<(&'static str, common::Report)>) {
    entries.push((
        "moon_illumination",
        common::replay("moon_illumination", |v, a| {
            let &[a0] = arguments(a)?;
            moon_illumination(a0).map(|m| {
                common::pick(
                    v,
                    &[
                        ("elongation", m.elongation),
                        ("phase_angle", m.phase_angle),
                        ("illuminated_fraction", m.illuminated_fraction),
                    ],
                )
            })
        }),
    ));
    entries.push((
        "next_moon_quarter",
        common::replay("next_moon_quarter", |v, a| {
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
        }),
    ));
}

fn report_refraction(entries: &mut Vec<(&'static str, common::Report)>) {
    entries.push((
        "refraction_from_apparent",
        common::replay("refraction_from_apparent", |_, a| {
            let &[a0, a1, a2] = arguments(a)?;
            refraction_from_apparent(a0, a1, a2)
        }),
    ));
    entries.push((
        "refraction_from_true",
        common::replay("refraction_from_true", |_, a| {
            let &[a0, a1, a2] = arguments(a)?;
            refraction_from_true(a0, a1, a2)
        }),
    ));
}

fn report_riseset(entries: &mut Vec<(&'static str, common::Report)>) {
    entries.push((
        "rise_transit_set",
        common::replay_events("rise_transit_set", |v, a| {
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
        }),
    ));
}

fn report_sun(entries: &mut Vec<(&'static str, common::Report)>) {
    entries.push((
        "sun_position",
        common::replay("sun_position", |v, a| {
            let &[a0] = arguments(a)?;
            sun_position(a0).map(|s| {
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
        }),
    ));
}

fn report_sun_events(entries: &mut Vec<(&'static str, common::Report)>) {
    entries.push((
        "sun_rise_set",
        common::replay_events("sun_rise_set", |v, a| {
            let &[a0, a1, a2, a3] = arguments(a)?;
            sun_rise_set(a0, a1, a2, a3).map(|e| match v {
                "rise" => e.rise,
                "transit" => e.transit,
                _ => e.set,
            })
        }),
    ));
    entries.push((
        "twilight",
        common::replay_events("twilight", |v, a| {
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
        }),
    ));
}

fn report_time(entries: &mut Vec<(&'static str, common::Report)>) {
    entries.push((
        "julian_day",
        common::replay("julian_day", |_, a| {
            let &[a0, a1, a2] = arguments(a)?;
            julian_day(common::int(a0), common::uint(a1), a2)
        }),
    ));
    entries.push((
        "calendar_date",
        common::replay("calendar_date", |v, a| {
            let &[a0] = arguments(a)?;
            calendar_date(a0).map(|d| {
                common::pick(
                    v,
                    &[
                        ("year", f64::from(d.year)),
                        ("month", f64::from(d.month)),
                        ("day", d.day),
                    ],
                )
            })
        }),
    ));
    entries.push((
        "delta_t",
        common::replay("delta_t", |_, a| {
            let &[a0] = arguments(a)?;
            delta_t(a0)
        }),
    ));
    entries.push((
        "tt_from_ut1",
        common::replay("tt_from_ut1", |_, a| {
            let &[a0, a1] = arguments(a)?;
            tt_from_ut1(a0, a1)
        }),
    ));
    entries.push((
        "ut1_from_tt",
        common::replay("ut1_from_tt", |_, a| {
            let &[a0, a1] = arguments(a)?;
            ut1_from_tt(a0, a1)
        }),
    ));
}
