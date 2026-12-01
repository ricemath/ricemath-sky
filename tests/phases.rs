//! Replay and route P checks for lunar illumination and principal phase times.
mod common;

use ricemath_sky::phases::{Quarter, moon_illumination, next_moon_quarter};

fn index(quarter: Quarter) -> u32 {
    match quarter {
        Quarter::New => 0,
        Quarter::FirstQuarter => 1,
        Quarter::Full => 2,
        Quarter::LastQuarter => 3,
        _ => panic!("unknown quarter"),
    }
}

#[test]
fn replay_moon_illumination() {
    let r = common::replay("moon_illumination", |v, a| {
        moon_illumination(a[0]).map(|m| {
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
    assert_eq!((r.rows, r.error_rows, r.absent_rows), (123, 12, 0));
}

#[test]
fn replay_next_moon_quarter() {
    let r = common::replay("next_moon_quarter", |v, a| {
        next_moon_quarter(a[0]).map(|q| {
            if v == "quarter" {
                f64::from(index(q.quarter))
            } else {
                q.jd_tt
            }
        })
    });
    assert_eq!((r.rows, r.error_rows, r.absent_rows), (64, 8, 0));
}

/// Given an epoch, advancing just past each event visits all four phases cyclically.
#[test]
fn quarters_follow_cyclically() {
    for start in [2_451_545.0, 2_460_000.0] {
        let mut from = start;
        let first = next_moon_quarter(from).unwrap();
        for offset in 0..4 {
            let q = next_moon_quarter(from).unwrap();
            assert_eq!(index(q.quarter), (index(first.quarter) + offset) % 4);
            assert!(q.jd_tt > from);
            from = q.jd_tt + 1e-3;
        }
    }
}

/// Given consecutive principal phases, new and full illumination obey geometric bounds.
#[test]
fn new_and_full_illumination_and_synodic_month() {
    for start in [2_451_545.0, 2_460_000.0] {
        let mut from = start;
        let mut previous_new = None;
        let mut new_count = 0;
        let mut full_count = 0;
        for _ in 0..8 {
            let q = next_moon_quarter(from).unwrap();
            let fraction = moon_illumination(q.jd_tt).unwrap().illuminated_fraction;
            match q.quarter {
                Quarter::New => {
                    assert!(fraction < 0.01);
                    if let Some(previous) = previous_new {
                        let month = q.jd_tt - previous;
                        assert!((29.2..29.9).contains(&month));
                    }
                    previous_new = Some(q.jd_tt);
                    new_count += 1;
                }
                Quarter::Full => {
                    assert!(fraction > 0.99);
                    full_count += 1;
                }
                _ => {}
            }
            from = q.jd_tt + 1e-3;
        }
        assert_eq!((new_count, full_count), (2, 2));
    }
}

/// Given an epoch, its next quarter lies less than eight days ahead.
#[test]
fn next_quarter_within_eight_days() {
    for start in [2_451_545.0, 2_460_000.0] {
        let q = next_moon_quarter(start).unwrap();
        assert!(q.jd_tt > start && q.jd_tt - start < 8.0);
    }
}

/// Given a phase time, a start just before it recovers the same quarter across the wrap.
#[test]
fn searches_just_before_each_quarter() {
    let mut from = 2_451_545.0;
    for _ in 0..4 {
        let q = next_moon_quarter(from).unwrap();
        let before = next_moon_quarter(q.jd_tt - 1e-3).unwrap();
        assert_eq!(before.quarter, q.quarter);
        assert!((before.jd_tt - q.jd_tt).abs() < 1e-8);
        from = q.jd_tt + 1e-3;
    }
}
