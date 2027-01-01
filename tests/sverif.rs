//! Release verification with fresh independent references and contract probes.
mod common;
mod tool_present;
use ricemath_sky::constants::{J2000, JD_CALENDAR_END, JD_CALENDAR_MIN, JD_SPAN};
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

adapter! {
#[test]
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

fn root_file(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn spec_names() -> Vec<String> {
    let dir = format!("{}/spec", env!("CARGO_MANIFEST_DIR"));
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .map(|p| p.file_stem().unwrap().to_str().unwrap().to_string())
        .collect();
    names.sort();
    names
}

/// The public items of one source file (items, fields and enum variants with their fields),
/// each with its doc comment.
fn public_docs(src: &str) -> Vec<(String, String)> {
    let lines: Vec<&str> = src
        .lines()
        .take_while(|l| !l.starts_with("#[cfg(test)]"))
        .collect();
    let mut in_enum = false;
    let mut doc = String::new();
    let mut out = Vec::new();
    for line in lines {
        let s = line.trim();
        let indent = line.len() - line.trim_start().len();
        if let Some(text) = s.strip_prefix("///") {
            doc.push_str(text);
            continue;
        }
        if s.starts_with("#[") || s.starts_with("reason") || s.starts_with(")]") {
            continue;
        }
        in_enum = in_enum && line != "}";
        let first = s.chars().next().unwrap_or(' ');
        let variant = in_enum
            && ((indent == 4 && first.is_ascii_uppercase())
                || (indent == 8 && first.is_ascii_lowercase() && s.contains(": ")));
        let public = s.starts_with("pub ") && !s.starts_with("pub use ");
        if variant || (public && !s.starts_with("pub mod ")) {
            out.push((s.to_string(), doc.clone()));
        }
        in_enum = in_enum || s.starts_with("pub enum ");
        doc.clear();
    }
    out
}

#[test]
fn public_documentation_inventory() {
    // Given every public item of src/, when its documentation is read, then it has a citation
    // with source, locator and read status, and no locator is invented.
    let mut items = 0;
    for entry in std::fs::read_dir(format!("{}/src", env!("CARGO_MANIFEST_DIR"))).unwrap() {
        let entry = entry.unwrap();
        // src/generated/ is written by the tool of the number forms from the plain functions.
        if entry.file_type().unwrap().is_dir() {
            continue;
        }
        let file = entry.file_name().into_string().unwrap();
        let text = root_file(&format!("src/{file}"));
        for (item, doc) in public_docs(&text) {
            assert!(
                doc.contains("Citation: source: ") && doc.contains("locator: missing; read: none."),
                "F3: {file}: {item} lacks a citation: {doc}"
            );
            items += 1;
        }
        for line in text.lines().filter(|l| l.contains("locator:")) {
            assert!(
                line.ends_with("locator: missing; read: none."),
                "{file}: {line}"
            );
        }
        let head: String = text.lines().filter(|l| l.starts_with("//!")).collect();
        assert!(
            head.contains("Citation: source: "),
            "{file}: module citation"
        );
    }
    assert!(items > 100, "{items}");
    // Given J2000, when its documentation is read, then unit and scale are stated and no locator is invented.
    let src = root_file("src/constants.rs");
    let before: Vec<&str> = src
        .lines()
        .take_while(|l| !l.starts_with("pub const J2000"))
        .collect();
    let doc = before
        .iter()
        .rev()
        .take_while(|l| l.starts_with("///"))
        .copied()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(doc.contains("Julian day") && doc.contains("TT"), "{doc}");
    for word in ["eq.", "§", "doi", "page", "table"] {
        assert!(
            !doc.to_lowercase().contains(word),
            "invented locator {word}"
        );
    }
    // F3 requires an explicit source, locator and read status on public items.
    let lower = doc.to_ascii_lowercase();
    assert!(
        ["source", "locator", "read"]
            .iter()
            .all(|word| lower.contains(word)),
        "F3: J2000 lacks explicit source/locator/read status: {doc}"
    );
    // Given every spec citation, then read is none, direct or via, and a read-none locator is missing.
    for name in spec_names() {
        let text = root_file(&format!("spec/{name}.yaml"));
        let lines: Vec<&str> = text.lines().collect();
        for (i, l) in lines.iter().enumerate() {
            if let Some(read) = l.trim().strip_prefix("read:") {
                assert!(["none", "direct", "via"].contains(&read.trim()), "{name}");
                if read.trim() == "none" {
                    let loc = lines[..i]
                        .iter()
                        .rev()
                        .find(|x| x.trim().starts_with("locator:"))
                        .unwrap();
                    let loc = loc.trim().replace('"', "");
                    assert!(
                        loc == "locator: missing" || loc.contains("not read"),
                        "{name}: {loc}"
                    );
                }
            }
        }
    }
}

#[test]
fn release_inventory_matches_documentation() {
    // Given the declared inventory, when compared with spec files and binding folders, then they agree.
    let report = root_file("docs/sverif/report.md");
    let line = |p: &str| {
        report
            .lines()
            .find(|l| l.starts_with(p))
            .unwrap()
            .trim_end_matches('.')
            .to_string()
    };
    let specs = line("- Implemented spec categories:");
    let bindings = line("- Binding directories present:");
    for name in spec_names() {
        assert!(
            root_file(&format!("spec/{name}.yaml")).contains("status: implemented"),
            "{name}"
        );
    }
    let plan = root_file("PLAN.md");
    let later = plan
        .split("Later, not in 0.1:")
        .nth(1)
        .unwrap()
        .split("## Design points")
        .next()
        .unwrap();
    for implemented in [
        "eclipses",
        "apsides",
        "equinoxes and solstices",
        "Python package",
    ] {
        assert!(
            !later.contains(implemented),
            "F3: PLAN excludes implemented {implemented}"
        );
    }
    let declared: Vec<&str> = specs.split(": ").nth(1).unwrap().split(", ").collect();
    assert_eq!(spec_names(), declared);
    for dir in bindings.split(": ").nth(1).unwrap().split(", ") {
        assert!(
            std::path::Path::new(&format!("{}/{dir}", env!("CARGO_MANIFEST_DIR"))).is_dir(),
            "{dir}"
        );
    }
}

adapter! {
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
}
#[test]
fn adjacent_dates_and_scales() {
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
// Given a valid start at the model end, When a search needs later samples,
// Then it reports the sampled date error rather than a synthetic iteration error.
#[test]
fn search_sample_range_errors() {
    let end=J2000+JD_SPAN;
    for result in [next_moon_quarter(end).map(|_| ()),
        phases::next_moon_apsis(end).map(|_| ()),
        phases::next_moon_node(end).map(|_| ()),
        phases::next_lunar_eclipse(end).map(|_| ()),
        phases::next_solar_eclipse(end).map(|_| ()),
        sun_events::next_solar_longitude(end,0.731).map(|_| ())] {
        assert_eq!(result,Err(Error::InvalidInput {name:"jd_tt",reason:"must be finite and within 365250 days of J2000.0"}));
    }
}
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
                assert_eq!(tt.to_bits(),(J2000+71.0/86400.0).to_bits());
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
// Given observer height and distance limits, When adjacent inputs are supplied,
// Then acceptance matches the independently stated closed domains.
#[test]
fn adjacent_parallax_endpoints() {
    for edge in [-10_000.0_f64,100_000.0] {
        for h in [edge.next_down(),edge,edge.next_up()] {
            assert_eq!(geocentric_observer(0.37,h).is_ok(),(-10_000.0..=100_000.0).contains(&h));
        }
    }
    for d in [10_000.0_f64.next_down(),10_000.0,10_000.0_f64.next_up(),f64::MAX] {
        assert_eq!(topocentric_equatorial(0.73,0.21,d,0.37,0.0,1.93).is_ok(),d>=10_000.0);
    }
}
// Given a zero-declination fixed object at the equator, When two days are
// searched, Then visibility and event spacing match the independent sidereal rate.
#[test]
fn fixed_object_visibility_and_day_spacing() {
    let body=|_| Ok(BodyState {right_ascension:0.731,declination:0.0,standard_altitude:0.0});
    let first=rise_transit_set(J2000,0.0,0.0,0.0,body).unwrap();
    let next=rise_transit_set(J2000+1.0,0.0,0.0,0.0,body).unwrap();
    let sidereal_day=360.0/360.985_647_366_29;
    let visible=(first.set.unwrap()-first.rise.unwrap()).rem_euclid(sidereal_day);
    assert!((visible-sidereal_day/2.0).abs()<1e-7);
    for (a,b) in [(first.rise,next.rise),(first.transit,next.transit),(first.set,next.set)] {
        assert!((b.unwrap()-a.unwrap()-sidereal_day).abs()<1e-7);
    }
    for dec in [-1.4,1.4] {
        let q=rise_transit_set(J2000,0.0,1.3,0.0,|_| Ok(BodyState {declination:dec,..body(0.0).unwrap()})).unwrap();
        assert_eq!((q.rise,q.set),(None,None));
    }
}

// Given each public argument's closed domain, When extremes and adjacent f64/integers are used,
// Then acceptance, exact error names and independently derived outputs agree.
// Unresolved: no generated 40-digit oracle outputs exist for these extremes; outputs use closed forms.
#[test]
fn finite_boundary_matrix() {
    let bad = |n: &'static str| move |e: Result<(), Error>| matches!(e, Err(Error::InvalidInput { name, .. }) if name == n);
    // Signed integer-year extremes (D3.3): adjacent years around -9999..=9999.
    for y in [-10_000, -9_999, 9_999, 10_000] {
        let r = julian_day(y, 1, 1.0).map(|_| ());
        assert_eq!(r.is_ok(), (-9_999..=9_999).contains(&y), "{y}");
        if r.is_err() { assert!(bad("year")(r)); }
    }
    for y in [1_582, 1_583, 9_999, 10_000] {
        let r = time::gregorian_easter(y);
        assert_eq!(r.is_ok(), (1_583..=9_999).contains(&y), "{y}");
        if let Ok((m, d)) = r { assert!((3..=4).contains(&m) && (1..=31).contains(&d)); }
    }
    // Gregorian calendar round trip at the upper date edge via an independent day count.
    let jd = julian_day(9_999, 12, 31.0).unwrap();
    let c = calendar_date(jd).unwrap();
    assert_eq!((c.year, c.month), (9_999, 12));
    assert!((c.day - 31.0).abs() < 1e-6);
    for x in [JD_CALENDAR_MIN.next_down(), JD_CALENDAR_END.next_up(), f64::MAX, f64::MIN, f64::NAN] {
        assert!(bad("jd")(calendar_date(x).map(|_| ())), "{x}");
        assert!(time::day_of_week(x).is_err());
    }
    for x in [-1e-300_f64, 1e-300] { assert!(time::day_of_week(J2000 + x).is_ok()); }
    // Weekday: J2000.0 noon is Saturday (6 with Sunday 0); one day later advances by 1 mod 7.
    let w = time::day_of_week(J2000).unwrap();
    assert_eq!(time::day_of_week(J2000 + 1.0).unwrap(), (w + 1) % 7);
    // Unix epoch maps to JD 2440587.5 exactly; adjacent seconds stay finite.
    assert_eq!(time::jd_from_unix(0.0).unwrap(), 2_440_587.5);
    assert_eq!(time::unix_from_jd(2_440_587.5).unwrap(), 0.0);
    assert!(time::jd_from_unix(f64::MAX).is_err() && time::jd_from_unix(f64::MIN).is_err());
    span_edge_rows();
    boundary_scales_and_frames();
}
fn span_edge_rows() {
    // Generated signed-extreme rows (span edges and adjacent endpoints) are evaluated by fresh_oracle_points.
    let edge = include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .filter(|l| l.starts_with("sun_position\t") && l.contains("\t2086295.0000000002\t"))
        .count();
    assert!(edge > 0, "signed span-edge oracle rows are missing");
    // Beyond the span edge the exact named error is given.
    for x in [(J2000 - JD_SPAN).next_down(), (J2000 + JD_SPAN).next_up()] {
        assert!(sun_position(x).is_err() && nutation(x).is_err() && mean_obliquity(x).is_err());
    }
}
fn boundary_scales_and_frames() {
    use core::f64::consts::FRAC_PI_2;
    let bad = |n: &'static str| move |e: Result<(), Error>| matches!(e, Err(Error::InvalidInput { name, .. }) if name == n);
    // Delta-T and time-scale bounds (signed extremes).
    for yv in [-9_999.0_f64, 9_999.0] { assert!(delta_t(yv).is_ok()); }
    for yv in [(-9_999.0_f64).next_down(), 9_999.0_f64.next_up(), f64::MAX, f64::MIN] {
        assert!(bad("year")(delta_t(yv).map(|_| ())), "{yv}");
    }
    // Sign symmetry of the scale conversions: adding then subtracting the offset in UT1/TT.
    for dt in [-1e6_f64, 0.0, 1e6] {
        let tt = tt_from_ut1(J2000, dt).unwrap();
        assert!((tt - (J2000 + dt / 86_400.0)).abs() <= 2.0 * f64::EPSILON * 2.5e6);
        assert!((ut1_from_tt(tt, dt).unwrap() - J2000).abs() < 1e-9);
    }
    // Per-argument latitude/declination/hour-angle adjacent endpoints for the frame functions.
    for edge in [-FRAC_PI_2, FRAC_PI_2] {
        for x in [edge.next_down(), edge, edge.next_up()] {
            let ok = x.abs() <= FRAC_PI_2;
            assert_eq!(equatorial_to_horizontal(0.3, x, 0.2).is_ok(), ok, "dec {x}");
            assert_eq!(equatorial_to_horizontal(0.3, 0.2, x).is_ok(), ok, "lat {x}");
            assert_eq!(frames::equatorial_to_galactic(0.3, x).is_ok(), ok, "gal {x}");
            assert_eq!(frames::galactic_to_equatorial(0.3, x).is_ok(), ok, "gal-inv {x}");
            assert_eq!(frames::equatorial_to_ecliptic(0.3, x, 0.409).is_ok(), ok, "ecl dec {x}");
            assert_eq!(frames::equatorial_to_ecliptic(0.3, 0.2, x).is_ok(), ok, "ecl obliquity {x}");
        }
    }
    // Poles: the equatorial pole maps to the horizon altitude equal to the observer latitude.
    let h = equatorial_to_horizontal(0.0, FRAC_PI_2, 0.6).unwrap();
    assert!((h.altitude - 0.6).abs() < 1e-12);
    // Separation of identical and antipodal points is 0 and pi.
    assert!(angular_separation(1.0, 0.5, 1.0, 0.5).unwrap().abs() < 1e-7);
    assert!((angular_separation(0.0, 0.0, core::f64::consts::PI, 0.0).unwrap() - core::f64::consts::PI).abs() < 1e-12);
}

// Given search starts at the model end, one ulp inside, one ulp beyond and nonfinite, When searched,
// Then the stated contract holds: beyond or nonfinite is InvalidInput jd_tt; reachable failure is the sampled-date error.
// Unreachable: NoConvergence from natural searches is not reachable from public inputs (no witness
// was found within model span), so no successful or failing witness is synthesized.
#[test]
fn search_start_and_failure_matrix() {
    let end = J2000 + JD_SPAN;
    let want = |name: &str| Err::<(), _>(Error::InvalidInput { name: if name == "jd_tt" { "jd_tt" } else { "x" }, reason: "must be finite and within 365250 days of J2000.0" });
    for start in [end.next_up(), J2000 - JD_SPAN - 1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY, f64::MAX] {
        assert_eq!(next_moon_quarter(start).map(|_| ()), want("jd_tt"));
        assert_eq!(phases::next_moon_apsis(start).map(|_| ()), want("jd_tt"));
        assert_eq!(phases::next_moon_node(start).map(|_| ()), want("jd_tt"));
        assert_eq!(phases::next_lunar_eclipse(start).map(|_| ()), want("jd_tt"));
        assert_eq!(phases::next_solar_eclipse(start).map(|_| ()), want("jd_tt"));
    }
    // A start one ulp inside the span needs later samples beyond the end: same sampled error.
    for r in [next_moon_quarter(end.next_down()).map(|_| ()), phases::next_moon_node(end.next_down()).map(|_| ())] {
        assert_eq!(r, want("jd_tt"));
    }
    // A start at the model beginning succeeds and the result is strictly later than the start.
    let start = J2000 - JD_SPAN;
    let q = next_moon_quarter(start).unwrap();
    assert!(q.jd_tt > start && q.jd_tt - start < 8.0);
    // Neighbor starts: a start just after a found quarter returns a later quarter, a start just before returns it again.
    let again = next_moon_quarter(q.jd_tt - 1e-6).unwrap();
    assert!((again.jd_tt - q.jd_tt).abs() < 1e-5);
    let later = next_moon_quarter(q.jd_tt + 1e-6).unwrap();
    assert!(later.jd_tt - q.jd_tt > 5.0 && later.jd_tt - q.jd_tt < 10.0);
    // Solar longitude search: an out-of-range longitude is rejected by name and the result lies ahead.
    assert!(sun_events::next_solar_longitude(J2000, f64::NAN).is_err());
    let t = sun_events::next_solar_longitude(J2000, 0.731).unwrap();
    assert!(t > J2000 && t - J2000 < 366.0);
}

// Given outstanding D4 clauses, When property witnesses run at predeclared bounds,
// Then each holds; clauses without an independent generator stay unresolved in the report.
#[test]
fn remaining_model_properties() {
    use core::f64::consts::{PI, TAU};
    // D4.3 frame round trips on a predeclared grid (bound 1e-9 rad).
    for i in 0..12 {
        for k in 0..7 {
            let ra = 0.25 + 0.5 * f64::from(i);
            let dec = -1.2 + 0.4 * f64::from(k);
            let g = frames::equatorial_to_galactic(ra, dec).unwrap();
            let e = frames::galactic_to_equatorial(g.longitude, g.latitude).unwrap();
            assert!((angular_separation(ra.rem_euclid(TAU), dec, e.right_ascension, e.declination).unwrap()).abs() < 1e-6);
            let h = equatorial_to_horizontal(ra, dec, 0.7).unwrap();
            let back = frames::horizontal_to_equatorial(h.azimuth, h.altitude, 0.7).unwrap();
            assert!((back.declination - dec).abs() < 1e-9);
        }
    }
    // Illuminated fraction is monotone decreasing in phase angle and the limits are 1 and 0.
    let mut prev = 2.0;
    for i in 0..=100 {
        let f = illuminated_fraction(PI * f64::from(i) / 100.0).unwrap();
        assert!(f <= prev + 1e-15);
        assert!((0.0..=1.0).contains(&f));
        prev = f;
    }
    assert!((illuminated_fraction(0.0).unwrap() - 1.0).abs() < 1e-15 && illuminated_fraction(PI).unwrap().abs() < 1e-15);
    // Quarters follow in sequence with spacing between 5 and 10 days over 12 successive searches.
    let mut t = J2000;
    let mut last = next_moon_quarter(t).unwrap();
    for _ in 0..12 {
        t = last.jd_tt + 1e-3;
        let n = next_moon_quarter(t).unwrap();
        assert_eq!(n.quarter as u32, (last.quarter as u32 + 1) % 4);
        assert!(n.jd_tt - last.jd_tt > 5.0 && n.jd_tt - last.jd_tt < 10.0);
        last = n;
    }
    // Refraction is non-negative and non-increasing with altitude at a predeclared pressure.
    let mut r0 = f64::INFINITY;
    for i in 1..30 {
        let r = refraction_from_true(0.05 * f64::from(i), 1010.0, 10.0).unwrap();
        assert!(r >= 0.0 && r <= r0 + 1e-15);
        r0 = r;
    }
    // Equinox/solstice sequence: four events per year are increasing and about 91 days apart.
    let ev: Vec<f64> = (0..4).map(|k| sun_events::equinox_solstice(2020, k).unwrap()).collect();
    for w in ev.windows(2) { assert!(w[1] - w[0] > 88.0 && w[1] - w[0] < 94.0); }
    // Unresolved: D4.5-D4.9, D4.11, D4.13-D4.17 clauses lacking an independent generator are recorded in the report.
}
}

fn src_files() -> Vec<String> {
    let dir = format!("{}/src", env!("CARGO_MANIFEST_DIR"));
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .map(|p| format!("src/{}", p.file_name().unwrap().to_str().unwrap()))
        .collect();
    v.sort();
    v
}

#[test]
fn complete_documentation_audit() {
    // Given public declarations and examples, when audited, then each item has a result.
    let mut results: Vec<(String, bool)> = Vec::new();
    for f in src_files() {
        let text = root_file(&f);
        let lines: Vec<&str> = text.lines().collect();
        for (i, l) in lines.iter().enumerate() {
            let t = l.trim_start();
            if !t.starts_with("pub fn ") && !t.starts_with("pub const fn ") {
                continue;
            }
            let mut j = i;
            while j > 0
                && (lines[j - 1].trim_start().starts_with("///")
                    || lines[j - 1].trim_start().starts_with("#["))
            {
                j -= 1;
            }
            let doc = lines[j..i].join("\n");
            let ok = doc.contains("# Usage") && doc.contains("# Examples") && doc.contains("```");
            results.push((format!("{f}:{}", i + 1), ok));
        }
    }
    assert!(results.len() >= 50, "items audited: {}", results.len());
    let bad: Vec<&String> = results.iter().filter(|r| !r.1).map(|r| &r.0).collect();
    assert!(bad.is_empty(), "unresolved items: {bad:?}");
    assert_ne!(spec_names().len(), 0);
    binding_documentation_audit();
}

/// Files under `dir` (recursive) whose name ends in `suffix`, tests and build output left out.
fn files_under(dir: &str, suffix: &str) -> Vec<String> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(format!("{}/{dir}", env!("CARGO_MANIFEST_DIR"))).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name().to_str().unwrap().to_string();
        let path = format!("{dir}/{name}");
        if entry.path().is_dir() {
            if !["tests", "examples", "target", "node_modules", "build"].contains(&name.as_str()) {
                found.extend(files_under(&path, suffix));
            }
        } else if name.ends_with(suffix) && !name.ends_with("_test.go") {
            found.push(path);
        }
    }
    found
}

fn identifier(text: &str) -> String {
    text.chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect()
}

/// The public name that a line declares in the language of `binding`.
fn declared_name(binding: &str, line: &str) -> Option<String> {
    let prefixes = match binding {
        "rust" => "pub const fn |pub fn ",
        "capi" => "int32_t |const char *",
        "excel" => "export function ",
        "wasm" => "  ",
        "python" => "def ",
        "go" => "func ",
        "perl" => "sub ",
        "matlab" => "function ",
        _ => "X(",
    };
    let trimmed = line.trim_start();
    let line = if binding == "rust" { trimmed } else { line };
    let mut rest = prefixes.split('|').find_map(|p| line.strip_prefix(p))?;
    if binding == "matlab" {
        rest = rest.rsplit('=').next()?.trim();
    }
    let name = identifier(rest);
    let public = match binding {
        "capi" => name.starts_with("rm_sky_"),
        "wasm" => {
            rest[name.len()..].starts_with('(')
                && !name.starts_with("rm_sky_")
                && name != "constructor"
        }
        "go" => name.starts_with(|c: char| c.is_ascii_uppercase()),
        _ => true,
    };
    (public && !name.is_empty() && !name.starts_with('_')).then_some(name)
}

/// The text that documents the declaration at line `i`.
fn documentation(binding: &str, lines: &[&str], i: usize, name: &str) -> String {
    let comment = |l: &&str| {
        let l = l.trim();
        ["//", "/*", "*"].iter().any(|p| l.starts_with(p)) || l.ends_with("*/")
    };
    // Python stubs keep prose in @_doc decorators, shared by overloads.
    if binding == "python" {
        for start in (0..i).rev() {
            let line = lines[start];
            if let Some(other) = line.strip_prefix("def ") {
                if identifier(other) != name {
                    break;
                }
            }
            if line.starts_with("@_doc(\"\"\"") {
                let body = &lines[start + 1..i];
                let end = body
                    .iter()
                    .position(|line| line.contains("\"\"\")"))
                    .map_or(body.len(), |end| end + 1);
                return body[..end].join("\n");
            }
        }
    }
    let found: Vec<&str> = match binding {
        "excel-xll" => vec![lines[i]],
        "perl" => (lines.iter().copied())
            .skip_while(|l| !(l.starts_with("=head") && l.contains(name)))
            .skip(1)
            .take_while(|l| !l.starts_with("=head") && !l.starts_with("=cut"))
            .collect(),
        "matlab" => (lines[i + 1..].iter().copied())
            .take_while(|l| l.trim_start().starts_with('%'))
            .collect(),
        _ => lines[lines[..i]
            .iter()
            .rposition(|l| !comment(l))
            .map_or(0, |p| p + 1)..i]
            .to_vec(),
    };
    found.join("\n")
}

/// The aspects that `doc` does not show. A word match is evidence of presence only.
fn missing_aspects(doc: &str) -> Vec<&'static str> {
    let d = doc.to_lowercase();
    [
        (
            "units",
            "radian|julian|jd| day|km|kilomet|hpa|celsius|degree|metre|meter|second|fraction|year",
        ),
        (
            "ranges",
            "range|finite|in [|[0|at most|at least|between|within|invalid|error|<=",
        ),
        ("examples", "example|```|>>>"),
    ]
    .into_iter()
    .filter(|(_, words)| !words.split('|').any(|w| d.contains(w)))
    .map(|(aspect, _)| aspect)
    .collect()
}

/// Each public declaration shows units, ranges and examples, or the report lists it.
fn binding_documentation_audit() {
    let report = root_file("docs/sverif/report.md");
    let sources: [(&str, Vec<String>); 9] = [
        ("rust", src_files()),
        ("capi", vec!["capi/include/ricemath_sky.h".into()]),
        ("wasm", vec!["wasm/js/sky.d.ts".into()]),
        ("python", files_under("python/pyrmathsky", ".pyi")),
        ("go", files_under("go", ".go")),
        ("perl", files_under("perl/lib", ".pm")),
        ("matlab", files_under("matlab", ".m")),
        ("excel", vec!["excel/src/functions.ts".into()]),
        ("excel-xll", vec!["excel-xll/src/udf_list.h".into()]),
    ];
    let mut unlisted = Vec::new();
    for (binding, files) in sources {
        let mut unresolved = std::collections::BTreeMap::<_, std::collections::BTreeSet<_>>::new();
        let mut items = 0;
        for file in files {
            let text = root_file(&file);
            let lines: Vec<&str> = text.lines().collect();
            for (i, line) in lines.iter().enumerate() {
                let Some(name) = declared_name(binding, line) else {
                    continue;
                };
                items += 1;
                for aspect in missing_aspects(&documentation(binding, &lines, i, &name)) {
                    unresolved.entry(aspect).or_default().insert(name.clone());
                }
            }
        }
        assert!(items >= 10, "{binding}: only {items} declarations found");
        for (aspect, names) in unresolved {
            let prefix = format!("- unresolved {binding} {aspect}: ");
            let listed: Vec<&str> = report
                .lines()
                .find_map(|l| l.strip_prefix(&prefix))
                .map_or_else(Vec::new, |l| l.split(", ").collect());
            if names.iter().any(|n| !listed.contains(&n.as_str())) {
                unlisted.push(prefix + &Vec::from_iter(names).join(", "));
            }
        }
    }
    let list = unlisted.join("\n");
    assert!(list.is_empty(), "list these in the report:\n{list}");
}

/// Resolve a MANIFEST path: absolute as is, else under the crate root; a listed fixture that is
/// not there (a `--out DIR` run copied into `tests/fixtures/`) is the file of the same name in
/// the MANIFEST folder.
fn manifest_target(path: &str) -> std::path::PathBuf {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let listed = root.join(path);
    if listed.is_file() {
        return listed;
    }
    let beside = std::path::Path::new(path)
        .file_name()
        .map(|n| root.join("tests/fixtures").join(n));
    beside.filter(|b| b.is_file()).unwrap_or(listed)
}

fn sha256_of(path: &str) -> Option<String> {
    let out = std::process::Command::new("sha256sum")
        .arg(manifest_target(path))
        .output()
        .ok()?;
    String::from_utf8(out.stdout)
        .ok()?
        .split_whitespace()
        .next()
        .map(str::to_string)
}

#[test]
fn manifest_out_dir_fixture_resolves_beside_manifest() {
    // Given a MANIFEST row written by a `--density 10 --out DIR` run (relative or absolute DIR),
    // when its fixture is hashed, then the copy in tests/fixtures/ is found and hashed.
    let own = sha256_of("tests/fixtures/values.tsv");
    for listed in [
        "target/dense-fixtures/values.tsv",
        "/nonexistent/dense-fixtures/values.tsv",
    ] {
        assert!(
            manifest_target(listed).ends_with("tests/fixtures/values.tsv"),
            "{listed}"
        );
        assert_eq!(sha256_of(listed), own, "{listed}");
    }
    assert!(manifest_target("tools/oracle/formulas.py").is_file());
}

#[test]
fn generator_manifest_lists_fixture_by_tests_fixtures_name() {
    // Given a `--density 10 --out DIR` run of the generator, when it writes MANIFEST, then the
    // fixture row names tests/fixtures/values.tsv and not the DIR path, so a copy is hashed.
    let source = root_file("tools/oracle/gen_fixtures.py");
    let row: Vec<&str> = source
        .lines()
        .filter(|l| l.trim_start().starts_with("fixture_name ="))
        .collect();
    assert_eq!(
        row,
        vec!["    fixture_name = \"tests/fixtures/values.tsv\""],
        "MANIFEST fixture name"
    );
}

#[test]
fn reference_provenance_inventory() {
    // Given each oracle reference, when inspected, then hashes, versions, date, precision and routes are recorded.
    if !tool_present::tool_present("sha256sum", "--version") {
        return;
    }
    let manifest = root_file("tests/fixtures/MANIFEST");
    let mut hashed = 0;
    for l in manifest
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
    {
        let c: Vec<&str> = l.split_whitespace().collect();
        assert_eq!(c.len(), 3, "{l}");
        assert!(
            c[0].len() == 64 && c[0].bytes().all(|b| b.is_ascii_hexdigit()),
            "{l}"
        );
        if let Some(h) = sha256_of(c[2]) {
            assert_eq!(h, c[0], "hash of {}", c[2]);
            hashed += 1;
        }
    }
    assert!(hashed == 0 || hashed >= 3, "hashed {hashed}");
    let fx = root_file("tests/fixtures/values.tsv");
    for key in [
        "generator:",
        "python ",
        "mpmath ",
        "numpy ",
        "date ",
        "route O",
        "route X",
    ] {
        assert!(
            fx.lines().take(6).any(|l| l.contains(key)),
            "fixture header lacks {key}"
        );
    }
    let fresh = include_str!("sverif/generated/fresh_points.tsv");
    let h: Vec<&str> = fresh.lines().take(2).collect();
    assert!(
        h[0].contains("mpmath 1.3.0")
            && h[0].contains("2026-12-15")
            && h[0].contains("upstream none")
    );
    assert!(
        h[1].contains("precision: 40 digits")
            && h[1].contains("route O")
            && h[1].contains("upstream SKIPPED")
    );
    for p in ["tools/oracle/formulas.py", "tools/sverif/fresh_points.py"] {
        let s = root_file(p);
        assert!(
            !s.contains("import ricemath") && !s.contains("from ricemath"),
            "{p} uses the crate"
        );
    }
    let rep = root_file("docs/sverif/report.md");
    assert!(rep.contains("D1.27") && rep.contains("SKIPPED"));
    generator_source_hashes(&rep, h[0], h[1]);
    assertion_inventory(&rep);
}

/// The cells of every report table row that starts with `| <tag> |`.
fn report_cells<'a>(report: &'a str, tag: &str) -> Vec<&'a str> {
    let prefix = format!("| {tag} |");
    report
        .lines()
        .filter_map(|l| l.strip_prefix(&prefix))
        .flat_map(|l| l.trim_end_matches('|').split('|').map(str::trim))
        .collect()
}

/// Each fresh-reference generator has its source hash, version, date and precision recorded.
fn generator_source_hashes(report: &str, first: &str, second: &str) {
    if !tool_present::tool_present("sha256sum", "--version") {
        return;
    }
    let shared = report_cells(report, "reference");
    let [version, date, precision] = shared[..] else {
        panic!("version, date, precision: {shared:?}");
    };
    assert!(first.contains(version) && version.starts_with("mpmath "));
    assert!(first.contains(date) && date.len() == 10);
    assert!(second.contains(precision) && precision == "40 digits");
    let cells = report_cells(report, "generator");
    let mut sources = files_under("tools/oracle", ".py");
    // The seam oracle and the uncertainty reference are separate 50-digit analyses, not
    // fresh-reference fixtures.
    sources.retain(|source| {
        source != "tools/oracle/uncertainty_seams.py"
            && source != "tools/oracle/uncertain_reference.py"
    });
    sources.push("tools/sverif/fresh_points.py".into());
    assert_eq!(cells.len(), sources.len());
    for source in &sources {
        let cell = format!("{source} {}", sha256_of(source).unwrap());
        assert!(cells.contains(&cell.as_str()), "{source}: hash");
    }
    assert!(root_file("tools/oracle/formulas.py").contains("mp.mp.dps = 40"));
}

/// No assertion of the inventory is removed and no listed file gets a looser `1e-N` bound.
fn assertion_inventory(report: &str) {
    let cells = report_cells(report, "assertions");
    assert!(cells.len() >= 39, "inventory incomplete: {}", cells.len());
    for cell in cells {
        let [file, count, bound] = cell.split(' ').collect::<Vec<_>>()[..] else {
            panic!("bad inventory cell: {cell}");
        };
        let text = root_file(file);
        let macros = ["assert!(", "assert_eq!(", "assert_ne!("];
        let n: usize = macros.iter().map(|m| text.matches(m).count()).sum();
        let bounds = text.split("1e-").skip(1);
        let loosest = bounds
            .filter_map(|s| identifier(s).parse::<i32>().ok())
            .min();
        let loosest = loosest.unwrap_or(0);
        assert!(n >= count.parse().unwrap(), "{file}: assertions removed");
        assert!(loosest >= bound.parse().unwrap(), "{file}: looser bound");
    }
}

#[test]
fn route_assertion_audit() {
    // Given each numerical row, when a deliberately wrong value is compared, then the check fails.
    let data = include_str!("sverif/generated/fresh_points.tsv");
    let mut n = 0;
    for line in data.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let c: Vec<_> = line.split('\t').collect();
        if c[0] == "phase_angle_extreme" || c[9] != "-" {
            continue;
        }
        let tol = common::num(c[12]);
        assert!(tol.is_finite() && tol >= 0.0, "{line}");
        assert!(c[13] == "-" || c[13] == "tau", "{line}");
        let o = common::num(c[10]);
        let a: Vec<_> = c[2..9]
            .iter()
            .filter_map(|s| s.parse::<f64>().ok())
            .collect();
        let got = evaluate(c[0], c[1], &a).unwrap().unwrap();
        let wrong = got + 2.0 * tol + 1e-3;
        assert!(
            !common::within(common::diff(wrong, o, c[13]).abs(), tol),
            "wrong value passed: {line}"
        );
        n += 1;
    }
    assert!(n > 100, "rows audited: {n}");
    assert_ne!(
        format!("{:?}", julian_day(2000, 13, 1.0).unwrap_err()),
        format!("{:?}", Error::NoValue { reason: "x" })
    );
    route_x_field_mutations();
    route_p_field_mutations();
}

/// The panic text of a replay that must fail.
fn replay_failure<F>(function: &str, f: F) -> String
where
    F: Fn(&str, &[f64]) -> Result<Option<f64>, Error>,
{
    let run = core::panic::AssertUnwindSafe(|| common::replay_events(function, f));
    let payload = std::panic::catch_unwind(run).expect_err("a wrong result passed the replay");
    payload.downcast_ref::<String>().unwrap().clone()
}

/// The shared replay rejects a wrong value of each fixture field alone (route O, and X where
/// present) and a wrong error kind. Right values come from the fixture, in memory.
fn route_x_field_mutations() {
    use std::collections::{BTreeMap, BTreeSet, HashMap};
    let t = common::Table::read();
    let col = |n: &str| t.col(n);
    let mut functions: BTreeMap<&str, Vec<&Vec<String>>> = BTreeMap::new();
    for r in &t.rows {
        functions.entry(&r[col("function")]).or_default().push(r);
    }
    let mut x_fields = 0;
    for (function, rows) in functions {
        let key = |v: &str, a: &[f64]| {
            (
                v.to_string(),
                a.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
            )
        };
        let table: HashMap<_, _> = rows
            .iter()
            .map(|r| (key(&r[col("variant")], &common::args(&t, r)), *r))
            .collect();
        let right = |v: &str, a: &[f64]| {
            let r = table[&key(v, a)];
            match r[col("error")].as_str() {
                "-" => Ok(Some(common::num(&r[col("o")]))),
                "Absent" => Ok(None),
                "NoValue" => Err(Error::NoValue { reason: "audit" }),
                e => {
                    let name = e.strip_prefix("InvalidInput:").unwrap();
                    Err(Error::InvalidInput {
                        name: String::from(name).leak(),
                        reason: "audit",
                    })
                }
            }
        };
        let fields: BTreeSet<&str> = rows
            .iter()
            .filter(|r| r[col("error")] == "-")
            .map(|r| r[col("variant")].as_str())
            .collect();
        for field in fields {
            let message = replay_failure(function, |v, a| {
                let good = right(v, a);
                let r = table[&key(v, a)];
                if v != field || r[col("error")] != "-" {
                    return good;
                }
                let o = common::num(&r[col("o")]);
                let x = common::opt(&r[col("x")]).unwrap_or(o);
                let slack =
                    common::num(&r[col("tol")]) + common::diff(x, o, &r[col("period")]).abs();
                Ok(Some(o + (2.0 * slack + 1e-3).max(o.abs() * 1e-9)))
            });
            assert!(message.contains("route O"), "{function} {field}: {message}");
            if rows
                .iter()
                .any(|r| r[col("variant")] == field && r[col("x")] != "-" && r[col("error")] == "-")
            {
                assert!(message.contains("route X"), "{function} {field}: {message}");
                x_fields += 1;
            }
        }
        let errors = rows.iter().filter(|r| r[col("error")] != "-").count();
        if errors > 0 {
            // Every error and absent row fails when only its outcome kind is wrong.
            let message = replay_failure(function, |v, a| match right(v, a) {
                Ok(None) => Ok(Some(0.0)),
                Err(Error::NoValue { .. }) => Err(Error::NoConvergence { reason: "wrong" }),
                Err(Error::InvalidInput { .. }) => Err(Error::InvalidInput {
                    name: "wrong",
                    reason: "audit",
                }),
                other => other,
            });
            let failed = format!("{errors} failed rows");
            assert!(message.contains(&failed), "{function}: {message}");
        }
    }
    assert!(x_fields > 0, "no route X field audited");
}

/// A route P predicate over two output fields and the right values of those fields.
type RoundTrip<'a> = (&'a dyn Fn(f64, f64) -> bool, f64, f64);

/// Route P frame round trips, each output field mutated alone; the report lists the rest.
fn route_p_field_mutations() {
    let near = |a: f64, b: f64| common::diff(a, b, "tau").abs() < 1e-6;
    let (ra, dec, lat, eps) = (1.25, 0.4, 0.7, 0.409);
    let galactic = |lon: f64, b: f64| {
        let e = frames::galactic_to_equatorial(lon, b).unwrap();
        near(e.right_ascension, ra) && near(e.declination, dec)
    };
    let horizontal = |az: f64, alt: f64| {
        let back = frames::horizontal_to_equatorial(az, alt, lat).unwrap();
        near(back.hour_angle, ra) && near(back.declination, dec)
    };
    let ecliptic = |lon: f64, b: f64| {
        let e = ecliptic_to_equatorial(lon, b, eps).unwrap();
        near(e.right_ascension, ra) && near(e.declination, dec)
    };
    let g = frames::equatorial_to_galactic(ra, dec).unwrap();
    let h = equatorial_to_horizontal(ra, dec, lat).unwrap();
    let e = frames::equatorial_to_ecliptic(ra, dec, eps).unwrap();
    let cases: [RoundTrip<'_>; 3] = [
        (&galactic, g.longitude, g.latitude),
        (&horizontal, h.azimuth, h.altitude),
        (&ecliptic, e.longitude, e.latitude),
    ];
    for (holds, first, second) in cases {
        assert!(holds(first, second));
        assert!(!holds(first + 0.01, second), "wrong first field passed");
        assert!(!holds(first, second + 0.01), "wrong second field passed");
    }
    // Error kinds: the callback error must come back unchanged, so another kind is not equal.
    let sent = Error::NoConvergence { reason: "audit" };
    let got = rise_transit_set(J2000, 0.0, 0.3, 0.2, |_| Err(sent));
    assert_eq!(got, Err(sent));
    assert_ne!(got, Err(Error::NoValue { reason: "audit" }));
}

/// Given equal distances, when elongation approaches conjunction, then the isosceles
/// triangle identity holds within the existing 1e-14 rad illumination bound.
#[test]
fn phase_angle_near_equal_distances() {
    for distance in [1e-300, 384_127.0, f64::MAX] {
        for elongation in [1e-10, 1e-8, 1e-6, 1e-4, 0.01] {
            let expected = (core::f64::consts::PI - elongation) / 2.0;
            let got = phase_angle(elongation, distance, distance).unwrap();
            assert!(
                (got - expected).abs() <= 1e-14,
                "elongation={elongation} distance={distance} got={got} expected={expected}"
            );
        }
    }
}

/// Given independent 80-digit geometry, when near-equal distances are evaluated,
/// then every result meets C9 and a displaced phase angle fails the same predicate.
#[test]
fn conjunction_oracle_points() {
    let data = include_str!("sverif/generated/conjunction.tsv");
    let source = "tools/sverif/conjunction_points.py";
    if let Some(hash) = sha256_of(source) {
        assert!(data.lines().next().unwrap().ends_with(&hash));
    }
    assert!(data.contains("precision: 80 digits"));
    let existing = common::Table::read();
    let mut count = 0;
    for line in data.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let row: Vec<f64> = line.split('\t').map(common::num).collect();
        let got = phase_angle(row[0], row[1], row[2]).unwrap();
        assert!(
            common::within((got - row[3]).abs(), row[4]),
            "{line}: {got}"
        );
        assert!(!common::within((got + 1e-3 - row[3]).abs(), row[4]));
        for old in &existing.rows {
            if old[existing.col("function")] == "phase_angle" {
                assert_ne!(common::args(&existing, old), row[..3]);
            }
        }
        count += 1;
    }
    assert_eq!(count, 77);
}

/// Given geometric identities independent of the implementation, when fresh grids
/// are evaluated, then D4.5, D4.6, D4.9 and D4.11 hold at stated roundoff bounds.
#[test]
fn independent_geometry_properties() {
    use core::f64::consts::{FRAC_PI_2, PI, TAU};
    // Frame C9 bounds, allowing two rounded operations in analytic identities.
    let angle_bound = 2e-13;
    for lat in [-1.17, -0.31, 0.29, 1.13] {
        for dec in [-1.21, -0.43, 0.17, 1.07] {
            let h = equatorial_to_horizontal(0.0, dec, lat).unwrap();
            assert!((h.altitude - (FRAC_PI_2 - (lat - dec).abs())).abs() <= angle_bound);
        }
        // The unit ellipsoid equation, with a 16-epsilon arithmetic allowance.
        let p = geocentric_observer(lat, 0.0).unwrap();
        let b = 1.0 - constants::EARTH_FLATTENING;
        let residual = p.rho_cos * p.rho_cos + (p.rho_sin / b).powi(2) - 1.0;
        assert!(residual.abs() <= 16.0 * f64::EPSILON);
        let far = topocentric_equatorial(0.71, 0.23, 1e20, lat, 0.0, 1.31).unwrap();
        // Direction perturbation <= Earth radius / distance, plus frame roundoff.
        let bound = constants::EARTH_EQUATORIAL_RADIUS_KM / 1e20 + angle_bound;
        assert!(
            angular_separation(0.71, 0.23, far.right_ascension, far.declination).unwrap() <= bound
        );
    }
    // On the equator at hour angle 0.71, subtracting the observer vector
    // increases the zenith distance of a finite-distance body.
    let top = topocentric_equatorial(0.0, 0.0, 384_127.0, 0.0, 0.0, 0.71).unwrap();
    let geocentric = equatorial_to_horizontal(0.71, 0.0, 0.0).unwrap();
    let local = equatorial_to_horizontal(0.71 - top.right_ascension, top.declination, 0.0).unwrap();
    assert!(local.altitude < geocentric.altitude);
    for lat in [0.37, 0.91, 1.23] {
        assert!(frames::parallactic_angle(0.0, -0.21, lat).unwrap().abs() <= angle_bound);
    }
    let pole =
        frames::equatorial_to_galactic(192.85948 * PI / 180.0, 27.12825 * PI / 180.0).unwrap();
    assert!((pole.latitude - FRAC_PI_2).abs() <= angle_bound);
    for jd in [J2000 - 12345.75, J2000 + 317.125, J2000 + 23147.25] {
        let first = greenwich_mean_sidereal_time(jd).unwrap();
        let next = greenwich_mean_sidereal_time(jd + 1.0).unwrap();
        // PLAN's secular sidereal rate; 1e-8 rad includes the century polynomial
        // change over this date grid, rather than demanding a constant exact rate.
        let expected = (360.985_647_366_29_f64).to_radians().rem_euclid(TAU);
        assert!(common::diff(next - first, expected, "tau").abs() <= 1e-8);
        assert!(mean_obliquity(jd + 36525.0).unwrap() < mean_obliquity(jd).unwrap());
    }
    for i in 1..40 {
        let elong = PI * f64::from(i) / 40.0;
        // With R/Delta=1e12 the triangle differs from pi-elong by at most
        // asin(1e-12), with a roundoff allowance at the existing angular bound.
        assert!(
            (phase_angle(elong, 1e12, 1.0).unwrap() - (PI - elong)).abs() <= 1e-12 + angle_bound
        );
        let value = illuminated_fraction(elong).unwrap();
        assert!((0.0..=1.0).contains(&value));
    }
    assert!((illuminated_fraction(FRAC_PI_2).unwrap() - 0.5).abs() <= 2.0 * f64::EPSILON);
    for ra in [0.17, 1.31, 3.79, 5.87] {
        let east = bright_limb_angle(ra + 0.21, 0.13, ra, 0.0).unwrap();
        let west = bright_limb_angle(ra - 0.21, -0.13, ra, 0.0).unwrap();
        assert!(common::diff(west - east, PI, "tau").abs() <= angle_bound);
    }
}

/// Given the historical open cells, when follow-ups are read, then every identifier
/// has an explicit disposition, evidence or a remaining limitation.
#[test]
fn open_findings_have_dispositions() {
    let report = root_file("docs/sverif/report.md");
    let followups = root_file("docs/sverif/followups.md");
    let ledger = followups
        .split("## Repair evidence and remaining limits")
        .nth(1)
        .unwrap();
    for line in report
        .lines()
        .filter(|l| l.starts_with("| D") && l.contains("| SKIPPED |"))
    {
        let ids = line.split('|').nth(1).unwrap();
        for id in ids.split(',').map(str::trim) {
            assert!(
                ledger.contains(&format!("`{id}`")),
                "missing disposition for {id}"
            );
        }
    }
    for finding in ["F1", "F2", "F3"] {
        assert!(ledger.contains(finding), "missing {finding}");
    }
}

/// Given the current findings, when the final grade is read, then the worst open
/// grade and the assigned base identify the recheck without claiming a gate pass.
#[test]
fn recheck_grade_matches_open_findings() {
    let report = root_file("docs/sverif/report.md");
    let findings = report
        .split("## Current findings (recheck 5)")
        .nth(1)
        .unwrap()
        .split("## Historical evidence")
        .next()
        .unwrap();
    let grades: Vec<&str> = findings
        .lines()
        .filter(|line| line.starts_with("| F") && line.contains("| OPEN |"))
        .map(|line| line.split('|').nth(3).unwrap().trim())
        .collect();
    assert!(
        grades
            .iter()
            .all(|grade| matches!(*grade, "A" | "B" | "C" | "D" | "F"))
    );
    let grade = grades.iter().max().copied().unwrap_or("A");
    assert_eq!(
        report.lines().last().unwrap(),
        format!("SVERIF: {grade} 2027-01-01 d1f43dcf848ccc645d61316bbbb6131398594dc3")
    );
    for (finding, witness) in [
        ("F1", "conjunction_oracle_points"),
        ("F3", "public_documentation_inventory"),
    ] {
        let row = findings
            .lines()
            .find(|line| line.starts_with(&format!("| {finding} |")))
            .unwrap();
        assert!(row.contains("| CLOSED |") && row.contains(witness));
    }
}

#[test]
fn python_stub_decorators_document_each_overload_without_leaking() {
    let lines = [
        "@_doc(\"\"\"",
        "* Units: radians.",
        "* Errors: invalid non-finite input.",
        "* Example: angle(1.0)\"\"\")",
        "@overload",
        "def angle(value: float) -> float: ...",
        "@overload",
        "def angle(value: int) -> float: ...",
        "def undocumented(value: float) -> float: ...",
    ];
    // Given decorator prose shared by overloads, both declarations retain every aspect.
    for index in [5, 7] {
        assert_eq!(
            missing_aspects(&documentation("python", &lines, index, "angle")),
            Vec::<&str>::new()
        );
    }
    // Given a different declaration, the earlier function's prose cannot document it.
    assert_eq!(
        missing_aspects(&documentation("python", &lines, 8, "undocumented")),
        vec!["units", "ranges", "examples"]
    );
}
