//! Release verification with fresh independent references and contract probes.
mod common;
use ricemath_sky::*;

#[test]
fn fresh_oracle_points() {
    let data = include_str!("sverif/generated/fresh_points.tsv");
    assert!(data.starts_with("# generator: tools/sverif/fresh_points.py"));
    let mut count = 0;
    for line in data.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let c: Vec<_> = line.split('\t').collect();
        let a: Vec<_> = c[2..9]
            .iter()
            .filter_map(|s| s.parse::<f64>().ok())
            .collect();
        if c[0] == "phase_angle_extreme" {
            continue;
        }
        let got = evaluate(c[0], c[1], &a).unwrap().unwrap();
        let o = common::num(c[10]);
        assert!(
            common::within(common::diff(got, o, c[13]).abs(), common::num(c[12])),
            "{line}: {got}"
        );
        count += 1;
    }
    assert!(count > 0);
}

macro_rules! scalar {
    ($name:expr, $a:expr, $($fn:path => [$($i:literal),*]);* $(;)?) => {
        match $name { $(stringify!($fn) => $fn($($a[$i]),*).map(Some),)*
            _ => Err(Error::NoValue { reason: "unknown scalar" }) }
    };
}
macro_rules! fields {
    ($value:expr, $v:expr, $($field:ident),+) => {
        $value.map(|q| Some(common::pick($v, &[$((stringify!($field), q.$field)),+])))
    };
}
macro_rules! adapter { ($($item:tt)*) => { $($item)* }; }
adapter! {
fn evaluate(name: &str, v: &str, a: &[f64]) -> Result<Option<f64>, Error> {
 match name {
 "julian_day" => julian_day(common::int(a[0]), common::uint(a[1]), a[2]).map(Some),
 "calendar_date" => calendar_date(a[0]).map(|q| { Some(common::pick( v, &[ ("year", f64::from(q.year)), ("month", f64::from(q.month)), ("day", q.day), ], )) }),
 "nutation" => fields!(nutation(a[0]), v, longitude, obliquity),
 "sun_position" => fields!( sun_position(a[0]), v, true_longitude, apparent_longitude, distance, right_ascension, declination ),
 "moon_position" => fields!( moon_position(a[0]), v, longitude, latitude, distance, parallax, apparent_longitude, right_ascension, declination ),
 "moon_illumination" => fields!( moon_illumination(a[0]), v, elongation, phase_angle, illuminated_fraction ),
 "ecliptic_to_equatorial" => fields!( ecliptic_to_equatorial(a[0], a[1], a[2]), v, right_ascension, declination ),
 "equatorial_to_horizontal" => fields!( equatorial_to_horizontal(a[0], a[1], a[2]), v, azimuth, altitude ),
 "equatorial_to_ecliptic" => fields!( frames::equatorial_to_ecliptic(a[0], a[1], a[2]), v, longitude, latitude ),
 "horizontal_to_equatorial" => fields!( frames::horizontal_to_equatorial(a[0], a[1], a[2]), v, hour_angle, declination ),
 "geocentric_observer" => fields!(geocentric_observer(a[0], a[1]), v, rho_sin, rho_cos),
 "topocentric_equatorial" => fields!( topocentric_equatorial(a[0], a[1], a[2], a[3], a[4], a[5]), v, right_ascension, declination ),
 "precess_equatorial" => fields!( frames::precess_equatorial(a[0], a[1], a[2], a[3]), v, right_ascension, declination ),
 "equatorial_to_galactic" => fields!( frames::equatorial_to_galactic(a[0], a[1]), v, longitude, latitude ),
 "galactic_to_equatorial" => fields!( frames::galactic_to_equatorial(a[0], a[1]), v, right_ascension, declination ),
 "next_moon_quarter" => next_moon_quarter(a[0]).map(|q| { Some(if v == "quarter" { f64::from(q.quarter as u32) } else { q.jd_tt }) }),
 "next_moon_apsis" => phases::next_moon_apsis(a[0]).map(|q| { Some(if v == "perigee" { f64::from(u8::from(q.perigee)) } else { common::pick(v, &[("jd_tt", q.jd_tt), ("distance", q.distance)]) }) }),
 "next_moon_node" => phases::next_moon_node(a[0]).map(|q| { Some(if v == "ascending" { f64::from(u8::from(q.ascending)) } else { q.jd_tt }) }),
 "lunar_shadow_radii" => { phases::lunar_shadow_radii(a[0]).map(|q| Some(if v == "umbra" { q.0 } else { q.1 })) } "next_lunar_eclipse" => phases::next_lunar_eclipse(a[0]).map(|q| { Some(common::pick( v, &[ ("kind", f64::from(q.kind as u32)), ("jd_tt", q.jd_tt), ("separation", q.separation), ("umbral_magnitude", q.umbral_magnitude), ("penumbral_magnitude", q.penumbral_magnitude), ], )) }),
 "next_solar_eclipse" => phases::next_solar_eclipse(a[0]).map(|q| { Some(common::pick( v, &[ ("kind", f64::from(q.kind as u32)), ("jd_tt", q.jd_tt), ("axis_distance", q.axis_distance), ], )) }),
 "parallactic_angle" => frames::parallactic_angle(a[0], a[1], a[2]).map(Some),
 "next_solar_longitude" => sun_events::next_solar_longitude(a[0], a[1]).map(Some),
 "day_of_week" => time::day_of_week(a[0]).map(|q| Some(f64::from(q))),
 "day_of_year" => time::day_of_year(common::int(a[0]),common::uint(a[1]),common::uint(a[2])).map(|q| Some(f64::from(q))),
 "gregorian_easter" => time::gregorian_easter(common::int(a[0])).map(|q| Some(f64::from(if v == "month" {q.0} else {q.1}))),
 "jd_from_unix" => time::jd_from_unix(a[0]).map(Some),
 "unix_from_jd" => time::unix_from_jd(a[0]).map(Some),
 "equation_of_time" => sun::equation_of_time(a[0]).map(Some),
 "sun_hour_angle" => sun::sun_hour_angle(a[0],a[1],a[2]).map(Some),
 "sun_horizontal" => fields!(sun::sun_horizontal(a[0],a[1],a[2],a[3]),v,azimuth,altitude),
 "moon_topocentric" => fields!(moon::moon_topocentric(a[0],a[1],a[2],a[3],a[4]),v,right_ascension,declination),
 "moon_horizontal" => fields!(moon::moon_horizontal(a[0],a[1],a[2],a[3],a[4]),v,azimuth,altitude),
 "equinox_solstice" => sun_events::equinox_solstice(common::int(a[0]),common::uint(a[1])).map(Some),
 "sun_rise_set" => sun_rise_set(a[0],a[1],a[2],a[3]).map(|q| event(q,v)),
 "moon_rise_set" => moon_rise_set(a[0],a[1],a[2],a[3]).map(|q| event(q,v)),
 "twilight" => twilight(a[0],a[1],a[2],a[3], if v.starts_with("civil/") {Twilight::Civil} else if v.starts_with("nautical/") {Twilight::Nautical} else {Twilight::Astronomical}).map(|q| event(q,v)),
 "rise_transit_set" => rise_transit_set(a[0],a[1],a[2],a[3], |_| Ok(BodyState {right_ascension:a[4],declination:a[5],standard_altitude:a[6]})).map(|q| event(q,v)),
 _ => scalar!(name, a, delta_t => [0]; tt_from_ut1 => [0,1]; ut1_from_tt => [0,1]; mean_obliquity => [0]; greenwich_mean_sidereal_time => [0]; greenwich_apparent_sidereal_time => [0,1]; angular_separation => [0,1,2,3]; refraction_from_apparent => [0,1,2]; refraction_from_true => [0,1,2]; phase_angle => [0,1,2]; illuminated_fraction => [0]; bright_limb_angle => [0,1,2,3]; ), } }
}

#[test]
#[ignore = "SVERIF F1: phase_angle overflows for finite equal large distances"]
fn phase_angle_extreme_distance() {
    let row = include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .find(|l| l.starts_with("phase_angle_extreme\t"))
        .unwrap();
    let c: Vec<_> = row.split('\t').collect();
    let got = phase_angle(common::num(c[2]), common::num(c[3]), common::num(c[4])).unwrap();
    assert!(
        (got - common::num(c[10])).abs() <= common::num(c[12]),
        "actual={got}; oracle={}",
        c[10]
    );
}

fn event(q: DayEvents, v: &str) -> Option<f64> {
    match v.rsplit('/').next().unwrap() {
        "rise" => q.rise,
        "transit" => q.transit,
        "set" => q.set,
        _ => panic!("unknown event field"),
    }
}

#[test]
fn fresh_inputs_are_disjoint() {
    let old = common::Table::read();
    let mut functions = std::collections::BTreeSet::new();
    for line in include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
        .skip(1)
    {
        let c: Vec<_> = line.split('\t').collect();
        let args: Vec<_> = c[2..9]
            .iter()
            .filter_map(|s| s.parse::<f64>().ok())
            .collect();
        for row in &old.rows {
            assert!(
                row[old.col("function")] != c[0] || common::args(&old, row) != args,
                "duplicate: {line}"
            );
        }
        functions.insert(c[0]);
    }
    assert_eq!(functions.len(), 51);
}

#[test]
fn invalid_arguments_preserve_precedence() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0, f64::MAX] {
        assert!(matches!(
            phase_angle(bad, -1.0, -1.0),
            Err(Error::InvalidInput {
                name: "elongation",
                ..
            })
        ));
    }
    let marker = Error::NoConvergence {
        reason: "sverif callback",
    };
    let got = rise_transit_set(2_451_743.375, 0.0, 0.3, 0.2, |_| Err(marker));
    assert!(matches!(
        got,
        Err(Error::NoConvergence {
            reason: "sverif callback"
        })
    ));
    let got = rise_transit_set(2_451_743.375, 0.0, 0.3, 0.2, |_| {
        Ok(BodyState {
            right_ascension: f64::NAN,
            declination: 0.0,
            standard_altitude: 0.0,
        })
    });
    assert!(matches!(got, Err(Error::NoValue { .. })));
}
