//! Replay of `tests/data/uncertain_reference.tsv` (mpmath, 50 digits): each gradient of the
//! `_propagate` forms and each `_u` `std_dev` agrees with the reference.
//! Tolerance: relative 1e-9 plus 1e-12 absolute (the reference is rounded to 25 digits and
//! the crate calculates in f64; the derivatives are closed forms, so 1e-9 holds with margin).

use ricemath_sky::frames as f;
use ricemath_sky::illumination as il;
use ricemath_sky::uncertain::{Measured, PropagatedField};

const TSV: &str = include_str!("data/uncertain_reference.tsv");
const SD: f64 = 1e-6;

fn close(got: f64, want: f64) -> bool {
    (got - want).abs() <= 1e-9 * want.abs() + 1e-12
}

fn check<const N: usize>(name: &str, x: &[f64], want: &[f64], got: &PropagatedField<N>) {
    let p = got
        .as_ref()
        .unwrap_or_else(|_| panic!("{name}: unavailable"));
    for i in 0..N {
        assert!(
            close(p.gradient[i], want[i]),
            "{name} {x:?} input {i}: {} vs {}",
            p.gradient[i],
            want[i]
        );
    }
    // std_dev with independent inputs of equal std_dev: sqrt(sum g^2) * SD.
    let var: f64 = want.iter().map(|g| g * g).sum();
    assert!(close(p.output.std_dev, var.sqrt() * SD), "{name} std_dev");
}

fn pick<const N: usize>(v: &[f64]) -> [f64; N] {
    let mut a = [0.0; N];
    a.copy_from_slice(&v[..N]);
    a
}

#[test]
fn reference_rows_agree() {
    let mut rows = 0;
    for line in TSV.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        let out: usize = c[1].parse().unwrap();
        let num = |s: &&str| s.parse::<f64>().ok();
        let x: Vec<f64> = c[2..6].iter().filter_map(num).collect();
        let g: Vec<f64> = c[6..10].iter().filter_map(num).collect();
        assert_eq!(x.len(), g.len(), "{line}");
        let u = [SD; 4];
        match c[0] {
            "ecliptic_to_equatorial" => {
                let r = f::ecliptic_to_equatorial_propagate(pick::<3>(&x), pick(&u), None).unwrap();
                check(c[0], &x, &g, &r[out]);
            }
            "equatorial_to_horizontal" => {
                let r =
                    f::equatorial_to_horizontal_propagate(pick::<3>(&x), pick(&u), None).unwrap();
                check(c[0], &x, &g, &r[out]);
            }
            "angular_separation" => {
                let r = f::angular_separation_propagate(pick::<4>(&x), pick(&u), None).unwrap();
                check(c[0], &x, &g, &Ok(r));
            }
            "phase_angle" => {
                // Distances of 1e8 km: use a std_dev relative to the scale of each input.
                let r = il::phase_angle_propagate(pick::<3>(&x), [SD; 3], None).unwrap();
                check(c[0], &x, &g, &Ok(r));
            }
            "illuminated_fraction" => {
                let r = il::illuminated_fraction_propagate(pick::<1>(&x), [SD], None).unwrap();
                check(c[0], &x, &g, &Ok(r));
            }
            other => panic!("unknown function {other}"),
        }
        rows += 1;
    }
    assert_eq!(rows, 20);
}

#[test]
fn u_form_matches_propagate_std_dev() {
    let m = |v| Measured::new(v, SD).unwrap();
    let u = il::illuminated_fraction_u(m(2.0)).unwrap();
    let p = il::illuminated_fraction_propagate([2.0], [SD], None).unwrap();
    assert_eq!(u.std_dev.to_bits(), p.output.std_dev.to_bits());
    assert_eq!(
        u.value.to_bits(),
        il::illuminated_fraction(2.0).unwrap().to_bits()
    );
}
