//! The replay helper accepts the oracle and rejects wrong results: each `should_panic` test
//! gives the helper a broken result and expects the panic with the list of failed rows. The
//! accept test feeds the helper the fixture values themselves (no function of the crate), so
//! it proves that the bounds of the fixtures hold for exact data, for every function of the
//! plan. Two tests show that a textbook form fails the bounds where the stable form of the
//! crate passes (design point C7 of `PLAN.md`).

mod common;

use core::f64::consts::PI;

use common::{Table, num, opt};
use ricemath_sky::Error;
use ricemath_sky::frames::{ecliptic_to_equatorial, greenwich_mean_sidereal_time};
use ricemath_sky::time::{calendar_date, delta_t};

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_a_small_amount() {
    common::replay("greenwich_mean_sidereal_time", |_, a| {
        greenwich_mean_sidereal_time(a[0]).map(|v| v + 1e-11)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_missing_input_check() {
    common::replay("delta_t", |_, a| delta_t(a[0].clamp(-9999.0, 9999.0)));
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_name() {
    common::replay("calendar_date", |_, a| {
        calendar_date(a[0])
            .map(|d| d.day)
            .map_err(|_| Error::InvalidInput {
                name: "x",
                reason: "test",
            })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_event_that_should_be_absent() {
    common::replay_events("sun_rise_set", |_, _| Ok(Some(0.0)));
}

/// The textbook form of the declination, `asin(sin b cos e + cos b sin e sin l)`, loses half
/// of the digits near a pole: the rows with a latitude near `pi/2` reject it.
#[test]
#[should_panic(expected = "failed rows")]
fn the_asin_declination_fails_near_the_poles() {
    common::replay("ecliptic_to_equatorial", |v, a| {
        let (l, b, e) = (a[0], a[1], a[2]);
        if v == "declination" {
            ecliptic_to_equatorial(l, b, e)?;
            Ok((b.sin() * e.cos() + b.cos() * e.sin() * l.sin()).asin())
        } else {
            ecliptic_to_equatorial(l, b, e).map(|q| q.right_ascension)
        }
    });
}

/// The sidereal time with `360.98564736629 d` in one product loses digits at the ends of the
/// range: the rows far from J2000.0 reject it.
#[test]
#[should_panic(expected = "failed rows")]
fn the_unsplit_sidereal_time_fails_far_from_j2000() {
    common::replay("greenwich_mean_sidereal_time", |_, a| {
        greenwich_mean_sidereal_time(a[0])?;
        let d = a[0] - 2_451_545.0;
        let t = d / 36_525.0;
        let th = 280.460_618_37 + 360.985_647_366_29 * d + 0.000_387_933 * t * t
            - t * t * t / 38_710_000.0;
        Ok(th.rem_euclid(360.0) * PI / 180.0)
    });
}

/// Every value row of every function, fed with its own oracle value (moved by half of its tolerance), passes the route O and route X checks of the helper.
#[test]
fn the_oracle_values_pass_their_own_bounds() {
    let t = Table::read();
    let (cf, cv, ce, co, ct) = (
        t.col("function"),
        t.col("variant"),
        t.col("error"),
        t.col("o"),
        t.col("tol"),
    );
    let mut functions: Vec<String> = t.rows.iter().map(|r| r[cf].clone()).collect();
    functions.sort();
    functions.dedup();
    let mut seen = 0;
    for function in functions {
        let rows: Vec<&Vec<String>> = t.rows.iter().filter(|r| r[cf] == function).collect();
        let report = common::replay_events(&function, |v, a| {
            let row = rows
                .iter()
                .find(|r| {
                    r[cv] == v
                        && common::args(&t, r)
                            .iter()
                            .map(|x| x.to_bits())
                            .eq(a.iter().map(|x| x.to_bits()))
                })
                .unwrap_or_else(|| panic!("{function}: row not found"));
            match row[ce].as_str() {
                "-" => Ok(Some(num(&row[co]) + 0.5 * num(&row[ct]))),
                "Absent" => Ok(None),
                "NoValue" => Err(Error::NoValue { reason: "fixture" }),
                e => Err(Error::InvalidInput {
                    name: e
                        .strip_prefix("InvalidInput:")
                        .map_or("?", |n| &*n.to_string().leak()),
                    reason: "fixture",
                }),
            }
        });
        assert!(report.worst <= 1.0, "{function}: {report:?}");
        assert!(opt("-").is_none());
        seen += 1;
    }
    assert_eq!(seen, 27);
}
