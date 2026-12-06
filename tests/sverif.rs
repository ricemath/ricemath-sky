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
        let a: Vec<_> = c[2..9].iter().filter_map(|s| s.parse::<f64>().ok()).collect();
        let got = match c[0] {
            "phase_angle" => phase_angle(a[0], a[1], a[2]),
            "illuminated_fraction" => illuminated_fraction(a[0]),
            _ => panic!("missing adapter: {}", c[0]),
        }.unwrap();
        let o = common::num(c[10]);
        assert!(common::within(common::diff(got, o, c[13]).abs(), common::num(c[12])), "{line}: {got}");
        count += 1;
    }
    assert!(count > 0);
}
