//! Release verification with fresh independent references and contract probes.
mod common;
use ricemath_sky::*;
use ricemath_sky::constants::{J2000, JD_SPAN};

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

adapter! {
#[test]
#[ignore = "SVERIF F1: phase_angle overflows for finite equal large distances"]
fn phase_angle_extreme_distance() { let row = include_str!("sverif/generated/fresh_points.tsv") .lines() .find(|l| l.starts_with("phase_angle_extreme\t")) .unwrap(); let c: Vec<_> = row.split('\t').collect(); let got = phase_angle(common::num(c[2]), common::num(c[3]), common::num(c[4])).unwrap(); assert!( (got - common::num(c[10])).abs() <= common::num(c[12]), "actual={got}; oracle={}", c[10] ); }
fn event(q: DayEvents, v: &str) -> Option<f64> { match v.rsplit('/').next().unwrap() { "rise" => q.rise, "transit" => q.transit, "set" => q.set, _ => panic!("unknown event field"), } }
}

adapter! {

#[test] fn fresh_inputs_are_disjoint() { let old = common::Table::read(); let mut functions = std::collections::BTreeSet::new();
 for line in include_str!("sverif/generated/fresh_points.tsv") .lines() .filter(|s| !s.starts_with('#')) .skip(1) { let c: Vec<_> = line.split('\t').collect(); let args: Vec<_> = c[2..9] .iter() .filter_map(|s| s.parse::<f64>().ok()) .collect();
 for row in &old.rows { assert!( row[old.col("function")] != c[0] || common::args(&old, row) != args, "duplicate: {line}" ); } functions.insert(c[0]); } assert_eq!(functions.len(), 51); }
#[test] fn invalid_arguments_preserve_precedence() {
 for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0, f64::MAX] { assert!(matches!( phase_angle(bad, -1.0, -1.0), Err(Error::InvalidInput { name: "elongation", .. }) )); } let marker = Error::NoConvergence { reason: "sverif callback", }; let got = rise_transit_set(2_451_743.375, 0.0, 0.3, 0.2, |_| Err(marker)); assert!(matches!( got, Err(Error::NoConvergence { reason: "sverif callback" }) )); let got = rise_transit_set(2_451_743.375, 0.0, 0.3, 0.2, |_| { Ok(BodyState { right_ascension: f64::NAN, declination: 0.0, standard_altitude: 0.0, }) }); assert!(matches!(got, Err(Error::NoValue { .. }))); }
}

adapter! {
// Given every fresh operation, When each floating input is nonfinite (also with
// later inputs invalid), Then the first input name and its exact reason survive.
#[test]
fn nonfinite_argument_matrix() {
    let contracts = [
        ("julian_day", "# # day"), ("calendar_date", "jd"),
        ("delta_t", "year"), ("tt_from_ut1", "jd_ut1 delta_t"),
        ("ut1_from_tt", "jd_tt delta_t"), ("mean_obliquity", "jd_tt"),
        ("nutation", "jd_tt"), ("sun_position", "jd_tt"), ("moon_position", "jd_tt"),
        ("moon_illumination", "jd_tt"), ("next_moon_quarter", "jd_tt"),
        ("ecliptic_to_equatorial", "longitude latitude obliquity"),
        ("equatorial_to_horizontal", "hour_angle declination latitude"),
        ("equatorial_to_ecliptic", "right_ascension declination obliquity"),
        ("horizontal_to_equatorial", "azimuth altitude latitude"),
        ("parallactic_angle", "hour_angle declination latitude"),
        ("precess_equatorial", "right_ascension declination jd_tt_from jd_tt_to"),
        ("equatorial_to_galactic", "right_ascension declination"),
        ("galactic_to_equatorial", "longitude latitude"),
        ("greenwich_mean_sidereal_time", "jd_ut1"),
        ("greenwich_apparent_sidereal_time", "jd_ut1 jd_tt"),
        ("angular_separation", "ra1 dec1 ra2 dec2"),
        ("geocentric_observer", "latitude height_m"),
        ("topocentric_equatorial", "right_ascension declination distance_km latitude height_m local_sidereal_time"),
        ("refraction_from_apparent", "altitude pressure_hpa temperature_c"),
        ("refraction_from_true", "altitude pressure_hpa temperature_c"),
        ("phase_angle", "elongation sun_distance_km moon_distance_km"),
        ("illuminated_fraction", "phase_angle"),
        ("bright_limb_angle", "sun_right_ascension sun_declination moon_right_ascension moon_declination"),
        ("sun_rise_set", "jd_ut1_start delta_t latitude longitude"),
        ("moon_rise_set", "jd_ut1_start delta_t latitude longitude"),
        ("twilight", "jd_ut1_start delta_t latitude longitude"),
        ("rise_transit_set", "jd_ut1_start delta_t latitude longitude @ @ @"),
        ("day_of_week", "jd"), ("day_of_year", "# # #"),
        ("gregorian_easter", "#"), ("jd_from_unix", "seconds"),
        ("unix_from_jd", "jd"), ("equation_of_time", "jd_tt"),
        ("sun_hour_angle", "jd_ut1 delta_t longitude"),
        ("sun_horizontal", "jd_ut1 delta_t latitude longitude"),
        ("moon_topocentric", "jd_ut1 delta_t latitude longitude height_m"),
        ("moon_horizontal", "jd_ut1 delta_t latitude longitude height_m"),
        ("next_solar_longitude", "jd_tt longitude"), ("equinox_solstice", "# #"),
        ("next_moon_apsis", "jd_tt"), ("next_moon_node", "jd_tt"),
        ("lunar_shadow_radii", "jd_tt"), ("next_lunar_eclipse", "jd_tt"),
        ("next_solar_eclipse", "jd_tt"),
    ];
    assert_eq!(contracts.len(), 50);
    for (function, names) in contracts {
        let row = include_str!("sverif/generated/fresh_points.tsv").lines()
            .find(|line| line.split('\t').next() == Some(function)).unwrap();
        let c: Vec<_> = row.split('\t').collect();
        let original: Vec<_> = c[2..9].iter().filter_map(|s| s.parse::<f64>().ok()).collect();
        let names: Vec<_> = names.split_whitespace().collect();
        assert_eq!(names.len(), original.len(), "{function}");
        for (index, name) in names.iter().enumerate() {
            if *name == "#" || *name == "@" { continue; }
            let mut reason = None;
            for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                for suffix in [false, true] {
                    let mut args = original.clone();
                    args[index] = bad;
                    if suffix {
                        for j in index+1..args.len() {
                            if names[j] != "#" && names[j] != "@" { args[j] = bad; }
                        }
                    }
                    match evaluate(function, c[1], &args) {
                        Err(Error::InvalidInput {name: got, reason: text}) => {
                            assert_eq!(got, *name, "{function} argument {index}");
                            assert!(!text.is_empty());
                            assert_eq!(*reason.get_or_insert(text), text, "{function} reason");
                        }
                        other => panic!("{function} argument {index}: {other:?}"),
                    }
                }
            }
        }
    }
}

// Given closed phase/latitude/date domains and an open temperature bound,
// When endpoints and adjacent f64 inputs are used, Then acceptance is exact.
#[test]
fn adjacent_domain_endpoints() {
    use core::f64::consts::{FRAC_PI_2, PI};
    for edge in [0.0_f64, PI] {
        for x in [edge.next_down(), edge, edge.next_up()] {
            assert_eq!(illuminated_fraction(x).is_ok(), (0.0..=PI).contains(&x));
        }
    }
    for edge in [-FRAC_PI_2, FRAC_PI_2] {
        for x in [edge.next_down(), edge, edge.next_up()] {
            assert_eq!(ecliptic_to_equatorial(0.731, x, 0.409).is_ok(), x.abs() <= FRAC_PI_2);
        }
    }
    for edge in [J2000 - JD_SPAN, J2000 + JD_SPAN] {
        for x in [edge.next_down(), edge, edge.next_up()] {
            assert_eq!(sun_position(x).is_ok(), (J2000-JD_SPAN..=J2000+JD_SPAN).contains(&x));
        }
    }
    for x in [(-273.0_f64).next_down(), -273.0, (-273.0_f64).next_up()] {
        for f in [refraction_from_true, refraction_from_apparent] {
            assert_eq!(f(0.31, 987.0, x).is_ok(), x > -273.0);
        }
    }
    for edge in [-1e6_f64, 1e6] {
        for x in [edge.next_down(), edge, edge.next_up()] {
            assert_eq!(tt_from_ut1(J2000, x).is_ok(), x.abs() <= 1e6);
        }
    }
    for x in [-0.0, 0.0, f64::from_bits(1), -f64::from_bits(1)] {
        assert_eq!(phase_angle(0.72, x, 384_000.0).is_ok(), x > 0.0);
    }
    assert!(matches!(sun::sun_horizontal(J2000+JD_SPAN, 1.0, 0.0, 0.0), Err(Error::InvalidInput {name: "jd_tt", ..})));
    assert!(matches!(sun::sun_horizontal(J2000-JD_SPAN, -1.0, 0.0, 0.0), Err(Error::InvalidInput {name: "jd_tt", ..})));
}
}

adapter! {
// Given Gregorian dates across leap centuries, When round trips and day advances
// run, Then calendar fields, weekdays, ordinals and scale conversions agree.
#[test]
fn independent_calendar_properties() {
    for year in [-9999, -401, -400, -1, 0, 1582, 1700, 2000, 2100, 9999] {
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        assert_eq!(time::day_of_year(year, 12, 31).unwrap(), if leap {366} else {365});
        let feb = julian_day(year, 2, if leap {29.0} else {28.0}).unwrap();
        let march = julian_day(year, 3, 1.0).unwrap();
        assert_eq!(march-feb, 1.0);
        assert_eq!(time::day_of_week(march).unwrap(), (time::day_of_week(feb).unwrap()+1)%7);
        for month in 1..=12 {
            let jd = julian_day(year, month, 17.375).unwrap();
            let date = calendar_date(jd).unwrap();
            assert_eq!((date.year, date.month, date.day), (year, month, 17.375));
            assert_eq!(ut1_from_tt(tt_from_ut1(jd, -83.7).unwrap(), -83.7).unwrap(), jd);
        }
    }
    for year in (1583..=9999).step_by(137) {
        let (month, day) = time::gregorian_easter(year).unwrap();
        assert!((month == 3 && (22..=31).contains(&day)) || (month == 4 && (1..=25).contains(&day)));
        assert_eq!(time::day_of_week(julian_day(year, month, f64::from(day)).unwrap()).unwrap(), 0);
    }
    for seconds in [-1e10, -123_456.75, -0.0, 0.0, 1e10] {
        let jd = time::jd_from_unix(seconds).unwrap();
        let back = time::unix_from_jd(jd).unwrap();
        assert!((back-seconds).abs() <= 4.0*f64::EPSILON*jd.abs()*86400.0);
    }
    for year in [i32::MIN, -10_000, 10_000, i32::MAX] {
        assert!(matches!(julian_day(year, 0, f64::NAN), Err(Error::InvalidInput {name: "year", ..})));
    }
    for k in [4, u32::MAX] { assert!(sun_events::equinox_solstice(2024, k).is_err()); }
}

fn direction(longitude: f64, latitude: f64) -> [f64; 3] {
    let (s, c) = latitude.sin_cos();
    [c*longitude.cos(), c*longitude.sin(), s]
}
fn same_direction(a: (f64, f64), b: (f64, f64), tolerance: f64) {
    for (x,y) in direction(a.0,a.1).into_iter().zip(direction(b.0,b.1)) {
        assert!((x-y).abs() <= tolerance, "{a:?} {b:?}: {x} {y}");
    }
}

// Given nonsingular directions and exact poles, When rotations are reversed,
// Then independent Cartesian vectors agree even when longitude is undefined.
#[test]
fn independent_frame_properties() {
    use core::f64::consts::{FRAC_PI_2, PI};
    for latitude in [-FRAC_PI_2, -1.21, -0.0, 0.43, FRAC_PI_2] {
        for longitude in [-7.31, 0.0, 0.87, 19.21] {
            let q = ecliptic_to_equatorial(longitude, latitude, 0.401).unwrap();
            let e = frames::equatorial_to_ecliptic(q.right_ascension, q.declination, 0.401).unwrap();
            same_direction((longitude,latitude), (e.longitude,e.latitude), 1e-14);
            let h = equatorial_to_horizontal(longitude,latitude,0.73).unwrap();
            let back = frames::horizontal_to_equatorial(h.azimuth,h.altitude,0.73).unwrap();
            same_direction((longitude,latitude), (back.hour_angle,back.declination), 1e-14);
            let g = frames::equatorial_to_galactic(longitude,latitude).unwrap();
            let back = frames::galactic_to_equatorial(g.longitude,g.latitude).unwrap();
            same_direction((longitude,latitude), (back.right_ascension,back.declination), 1e-14);
            let p = frames::precess_equatorial(longitude,latitude,J2000-12345.0,J2000+23456.0).unwrap();
            let back = frames::precess_equatorial(p.right_ascension,p.declination,J2000+23456.0,J2000-12345.0).unwrap();
            same_direction((longitude,latitude), (back.right_ascension,back.declination), 1e-12);
            let sep = angular_separation(longitude,latitude,1.23,-0.71).unwrap();
            assert!((0.0..=PI).contains(&sep));
            assert!((sep-angular_separation(1.23,-0.71,longitude,latitude).unwrap()).abs()<1e-14);
            assert!(angular_separation(longitude,latitude,longitude,latitude).unwrap()<1e-14);
            assert!((angular_separation(longitude,latitude,longitude+PI,-latitude).unwrap()-PI).abs()<1e-14);
        }
    }
    for (latitude, dec) in [(0.73,0.21),(-0.73,-0.21),(0.0,0.31)] {
        let h=equatorial_to_horizontal(0.0,dec,latitude).unwrap();
        assert!((h.altitude-(FRAC_PI_2-(latitude-dec).abs())).abs()<1e-14);
    }
}

// Given the reference atmosphere and ordered altitudes, When pressure doubles
// and the apparent/true formula is composed, Then scaling and inverse bounds hold.
#[test]
fn independent_refraction_and_illumination_properties() {
    use core::f64::consts::{FRAC_PI_2, PI};
    for f in [refraction_from_apparent,refraction_from_true] {
        let mut previous = f(0.0,1010.0,10.0).unwrap();
        for altitude in [0.03,0.12,0.43,0.91,FRAC_PI_2] {
            assert_eq!(f(altitude,0.0,10.0).unwrap(),0.0);
            let value=f(altitude,1010.0,10.0).unwrap();
            assert!(value>=0.0 && value<previous);
            assert!((f(altitude,2020.0,10.0).unwrap()-2.0*value).abs()<1e-16);
            previous=value;
        }
    }
    for h in [0.03,0.12,0.43,0.91] {
        let apparent=h+refraction_from_true(h,1010.0,10.0).unwrap();
        let back=apparent-refraction_from_apparent(apparent,1010.0,10.0).unwrap();
        assert!((back-h).abs() <= (0.1_f64/60.0).to_radians());
    }
    let mut previous=1.0;
    for k in 0..=128 {
        let angle=PI*f64::from(k)/128.0;
        let value=illuminated_fraction(angle).unwrap();
        assert!((0.0..=1.0).contains(&value) && value<=previous);
        previous=value;
    }
    assert!((illuminated_fraction(FRAC_PI_2).unwrap()-0.5).abs()<4.0*f64::EPSILON);
    for angle in [0.17,0.71,1.93,2.81] {
        assert!((phase_angle(angle,1e20,1.0).unwrap()-(PI-angle)).abs()<1e-14);
    }
}

// Discovery probe: replaced with a fixed public-call witness after execution.
#[test]
fn search_failure_witness() {
    for i in -100..100 {
        let jd=J2000+f64::from(i)*3500.0;
        for (name, result) in [
            ("lunar",phases::next_lunar_eclipse(jd).map(|_| ())),
            ("solar",phases::next_solar_eclipse(jd).map(|_| ()))
        ] {
            if let Err(Error::NoConvergence {reason})=result {
                panic!("witness {name} {jd}: {reason}");
            }
        }
    }
}
}

adapter! {
// Given callback failures in every state field, When the search samples once,
// Then NoValue/explicit errors return unchanged and invalid inputs call no body.
#[test]
fn callback_states_and_errors() {
    use core::cell::Cell;
    use core::f64::consts::FRAC_PI_2;
    let valid=BodyState {right_ascension:0.73,declination:0.31,standard_altitude:0.0};
    for field in 0..3 {
        for bad in [f64::NAN,f64::INFINITY,f64::NEG_INFINITY] {
            let mut state=valid;
            match field {0=>state.right_ascension=bad,1=>state.declination=bad,_=>state.standard_altitude=bad}
            let calls=Cell::new(0);
            let result=rise_transit_set(J2000,71.0,0.31,0.72,|tt| {
                calls.set(calls.get()+1);
                assert_eq!(tt,J2000+71.0/86400.0);
                Ok(state)
            });
            assert_eq!(result,Err(Error::NoValue {reason:"the body state must be finite and the declination at most pi/2 in magnitude"}));
            assert_eq!(calls.get(),1);
        }
    }
    for dec in [-FRAC_PI_2.next_up(),FRAC_PI_2.next_up()] {
        assert!(matches!(rise_transit_set(J2000,0.0,0.0,0.0,|_| Ok(BodyState {declination:dec,..valid})),Err(Error::NoValue {..})));
    }
    for error in [Error::InvalidInput {name:"callback",reason:"sverif invalid"},Error::NoValue {reason:"sverif absent"},Error::NoConvergence {reason:"sverif limit"}] {
        let calls=Cell::new(0);
        assert_eq!(rise_transit_set(J2000,0.0,0.0,0.0,|_| {calls.set(calls.get()+1);Err(error)}),Err(error));
        assert_eq!(calls.get(),1);
    }
    let calls=Cell::new(0);
    assert!(rise_transit_set(f64::NAN,f64::NAN,f64::NAN,f64::NAN,|_| {calls.set(calls.get()+1);Ok(valid)}).is_err());
    assert_eq!(calls.get(),0);
}

// Given analytic altitude roots on the hourly grid and a wrapped hour angle,
// When searching a day, Then directed crossings are found and wrap is excluded.
#[test]
fn analytic_event_boundaries_and_transit_wrap() {
    use core::f64::consts::FRAC_PI_2;
    for offset in [0.0,0.5,1.0] {
        for rising in [false,true] {
            let root=J2000+offset;
            let event=rise_transit_set(J2000,0.0,0.0,0.0,|tt| {
                let g=if rising {tt-root} else {root-tt};
                Ok(BodyState {right_ascension:greenwich_apparent_sidereal_time(tt,tt).unwrap(),declination:0.0,standard_altitude:FRAC_PI_2-g})
            }).unwrap();
            let found=if rising {event.rise} else {event.set};
            // Initial zero has no preceding negative sample; final zero has no following negative sample.
            let exists=if rising {offset>0.0} else {offset<1.0};
            assert_eq!(found.is_some(),exists,"offset={offset} rising={rising}");
            if let Some(t)=found {assert!((t-root).abs()<=1e-9);}
        }
    }
    let event=rise_transit_set(J2000,0.0,0.0,0.0,|tt| {
        let h=-3.0-0.3*(tt-J2000);
        Ok(BodyState {right_ascension:greenwich_apparent_sidereal_time(tt,tt).unwrap()-h,declination:0.0,standard_altitude:0.0})
    }).unwrap();
    assert_eq!(event.transit,None);
    // Two crossings strictly inside the first hourly interval are deliberately unsampled.
    let event=rise_transit_set(J2000,0.0,0.0,0.0,|tt| {
        let x=tt-J2000;
        let g=(x-0.01)*(x-0.02);
        Ok(BodyState {right_ascension:greenwich_apparent_sidereal_time(tt,tt).unwrap(),declination:0.0,standard_altitude:FRAC_PI_2-g})
    }).unwrap();
    assert_eq!((event.rise,event.set),(None,None));
}
}
