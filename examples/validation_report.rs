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
}

fn report_frames(
    entries: &mut Vec<(&'static str, common::Report)>,
) -> Result<(), Box<dyn core::error::Error>> {
    record!(entries, replay, "mean_obliquity", |_, a| {
        let &[a0] = arguments(a)?;
        mean_obliquity(a0)
    });
    record!(entries, replay, "nutation", |v, a| {
        let &[a0] = arguments(a)?;
        nutation(a0).and_then(|n| {
            common::pick(v, &[("longitude", n.longitude), ("obliquity", n.obliquity)])
        })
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

fn report_illumination(
    entries: &mut Vec<(&'static str, common::Report)>,
) -> Result<(), Box<dyn core::error::Error>> {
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

fn report_moon(
    entries: &mut Vec<(&'static str, common::Report)>,
) -> Result<(), Box<dyn core::error::Error>> {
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

fn report_moon_events(
    entries: &mut Vec<(&'static str, common::Report)>,
) -> Result<(), Box<dyn core::error::Error>> {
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

fn report_parallax(
    entries: &mut Vec<(&'static str, common::Report)>,
) -> Result<(), Box<dyn core::error::Error>> {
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

fn report_phases(
    entries: &mut Vec<(&'static str, common::Report)>,
) -> Result<(), Box<dyn core::error::Error>> {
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

fn report_refraction(
    entries: &mut Vec<(&'static str, common::Report)>,
) -> Result<(), Box<dyn core::error::Error>> {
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

fn report_riseset(
    entries: &mut Vec<(&'static str, common::Report)>,
) -> Result<(), Box<dyn core::error::Error>> {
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

fn report_sun(
    entries: &mut Vec<(&'static str, common::Report)>,
) -> Result<(), Box<dyn core::error::Error>> {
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

fn report_sun_events(
    entries: &mut Vec<(&'static str, common::Report)>,
) -> Result<(), Box<dyn core::error::Error>> {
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

fn report_time(
    entries: &mut Vec<(&'static str, common::Report)>,
) -> Result<(), Box<dyn core::error::Error>> {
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

/// Checked fixture replay for the report executable.
mod common {
    use core::f64::consts::{PI, TAU};
    use ricemath_sky::Error;
    use std::collections::HashMap;
    use std::io::Write as _;

    type Failure = Box<dyn core::error::Error>;

    struct Table {
        columns: Vec<String>,
        rows: Vec<Vec<String>>,
    }

    impl Table {
        fn read() -> Result<Self, Failure> {
            let path =
                std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/values.tsv");
            let text = std::fs::read_to_string(path)?;
            let mut lines = text.lines().filter(|line| !line.starts_with('#'));
            let columns: Vec<_> = lines
                .next()
                .ok_or("values.tsv: no column line")?
                .split('\t')
                .map(str::to_string)
                .collect();
            let rows = lines
                .map(|line| {
                    let fields: Vec<_> = line.split('\t').map(str::to_string).collect();
                    if fields.len() != columns.len() {
                        return Err(format!("values.tsv: bad row {line:?}").into());
                    }
                    Ok(fields)
                })
                .collect::<Result<_, Failure>>()?;
            Ok(Self { columns, rows })
        }

        fn field<'a>(&self, row: &'a [String], column: &str) -> Result<&'a str, Failure> {
            let index = self
                .columns
                .iter()
                .position(|name| name == column)
                .ok_or_else(|| format!("values.tsv: no column {column}"))?;
            row.get(index)
                .map(String::as_str)
                .ok_or_else(|| "values.tsv: short row".into())
        }

        fn args(&self, row: &[String]) -> Result<Vec<f64>, Failure> {
            let mut args = Vec::new();
            for column in ["a1", "a2", "a3", "a4", "a5", "a6", "a7"] {
                if let Some(value) = opt(self.field(row, column)?)? {
                    args.push(value);
                }
            }
            Ok(args)
        }
    }

    fn num(field: &str) -> Result<f64, Failure> {
        Ok(field.parse()?)
    }

    fn opt(field: &str) -> Result<Option<f64>, Failure> {
        if field == "-" {
            Ok(None)
        } else {
            num(field).map(Some)
        }
    }

    pub(super) fn int(value: f64) -> Result<i32, Error> {
        format!("{value}").parse().map_err(|_| Error::NoValue {
            reason: "not an integer fixture argument",
        })
    }

    pub(super) fn uint(value: f64) -> Result<u32, Error> {
        format!("{value}").parse().map_err(|_| Error::NoValue {
            reason: "not an unsigned integer fixture argument",
        })
    }

    pub(super) fn pick(variant: &str, fields: &[(&str, f64)]) -> Result<f64, Error> {
        let name = variant.rsplit('/').next().unwrap_or(variant);
        fields
            .iter()
            .find(|(field, _)| *field == name)
            .map(|(_, value)| *value)
            .ok_or(Error::NoValue {
                reason: "no matching result field",
            })
    }

    fn diff(y: f64, o: f64, period: &str) -> f64 {
        let d = y - o;
        if period == "tau" {
            let r = d.rem_euclid(TAU);
            if r > PI { r - TAU } else { r }
        } else {
            d
        }
    }

    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub(super) struct Report {
        pub(super) rows: usize,
        pub(super) error_rows: usize,
        pub(super) absent_rows: usize,
        pub(super) x_rows: usize,
        pub(super) worst: f64,
    }

    pub(super) fn replay<F: Fn(&str, &[f64]) -> Result<f64, Error>>(
        function: &str,
        f: F,
    ) -> Result<Report, Failure> {
        replay_events(function, |v, a| f(v, a).map(Some))
    }

    pub(super) fn replay_events<F: Fn(&str, &[f64]) -> Result<Option<f64>, Error>>(
        function: &str,
        f: F,
    ) -> Result<Report, Failure> {
        let table = Table::read()?;
        let mut report = Report::default();
        let mut failures = Vec::new();
        for row in &table.rows {
            if table.field(row, "function")? != function {
                continue;
            }
            report.rows += 1;
            let args = table.args(row)?;
            let variant = table.field(row, "variant")?;
            let at = format!("{function} variant={variant} args={args:?}");
            let got = f(variant, &args);
            match table.field(row, "error")? {
                "Absent" => {
                    report.absent_rows += 1;
                    if !matches!(got, Ok(None)) {
                        failures.push(format!("{at}: expected no event, got {got:?}"));
                    }
                }
                "-" => check_value(&table, row, got, &at, &mut report, &mut failures)?,
                error => {
                    report.error_rows += 1;
                    let ok = match error.strip_prefix("InvalidInput:") {
                        Some(want) => {
                            matches!(got, Err(Error::InvalidInput { name, .. }) if name == want)
                        }
                        None => matches!(got, Err(Error::NoValue { .. })),
                    };
                    if !ok {
                        failures.push(format!("{at}: expected {error}, got {got:?}"));
                    }
                }
            }
        }
        if report.rows == 0 {
            return Err(format!("values.tsv: no rows of {function}").into());
        }
        if !failures.is_empty() {
            return Err(format!(
                "values.tsv: {} failed rows:\n{}",
                failures.len(),
                failures.join("\n")
            )
            .into());
        }
        writeln!(std::io::stderr(), "values.tsv {function}: {report:?}")?;
        Ok(report)
    }

    fn within(error: f64, bound: f64) -> bool {
        error <= bound
    }

    fn check_value(
        table: &Table,
        row: &[String],
        got: Result<Option<f64>, Error>,
        at: &str,
        report: &mut Report,
        failures: &mut Vec<String>,
    ) -> Result<(), Failure> {
        let o = num(table.field(row, "o")?)?;
        let y = match got {
            Ok(Some(y)) => y,
            other => {
                failures.push(format!("{at}: expected {o:e}, got {other:?}"));
                return Ok(());
            }
        };
        let tol = num(table.field(row, "tol")?)?;
        let period = table.field(row, "period")?;
        let err = diff(y, o, period).abs();
        if tol > 0.0 {
            report.worst = report.worst.max(err / tol);
        }
        if !within(err, tol) {
            failures.push(format!(
                "{at}: route O: got {y:e}, oracle {o:e}, error {err:e}, bound {tol:e}"
            ));
        }
        if let Some(x) = opt(table.field(row, "x")?)? {
            report.x_rows += 1;
            let dx = diff(y, x, period).abs();
            if !within(dx, tol + diff(x, o, period).abs()) {
                failures.push(format!("{at}: route X: got {y:e}, numpy {x:e}"));
            }
        }
        Ok(())
    }

    pub(super) fn row_counts() -> Result<HashMap<String, usize>, Failure> {
        let table = Table::read()?;
        let mut counts = HashMap::new();
        for row in &table.rows {
            *counts
                .entry(table.field(row, "function")?.to_string())
                .or_insert(0) += 1;
        }
        Ok(counts)
    }

    #[cfg(test)]
    mod tests {
        use super::{Table, pick, replay, replay_events, within};

        #[test]
        fn malformed_fixture_access_returns_errors() {
            // Given missing columns or short rows, when accessed, then replay gets an error.
            let table = Table {
                columns: vec!["a1".into()],
                rows: Vec::new(),
            };
            assert!(table.field(&[], "a1").is_err());
            assert!(table.field(&["1".into()], "missing").is_err());
            assert!(table.args(&["invalid".into()]).is_err());
        }

        #[test]
        fn unknown_result_fields_return_errors() {
            // Given an unknown field, when selected, then it returns an error without panicking.
            assert!(pick("civil/rise", &[("set", 1.0)]).is_err());
            assert_eq!(pick("civil/rise", &[("rise", 1.0)]), Ok(1.0));
        }

        #[test]
        fn replay_rejects_wrong_results_and_missing_functions() {
            // Given wrong results or an unknown function, when replayed, then validation fails.
            assert!(replay("tt_from_ut1", |_, _| Ok(f64::NAN)).is_err());
            assert!(replay_events("tt_from_ut1", |_, _| Ok(None)).is_err());
            assert!(replay("unknown_function", |_, _| Ok(0.0)).is_err());
            assert!(!within(f64::NAN, 1.0));
            assert!(within(1.0, 1.0));
        }
    }
}
