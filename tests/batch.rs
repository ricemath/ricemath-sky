//! Batch calls preserve scalar bits and isolate element errors.
use ricemath_sky::{
    Error,
    batch::{self, BatchError},
};

type Unary = fn(&[f64], &mut [f64]) -> Result<(), BatchError>;
type ScalarUnary = fn(f64) -> Result<f64, Error>;
type ScalarBinary = fn(f64, f64) -> Result<f64, Error>;
type UnaryCase = (Unary, ScalarUnary, f64, f64);
type BinaryCase = (Binary, ScalarBinary);

type Binary = fn(&[f64], &[f64], &mut [f64]) -> Result<(), BatchError>;

#[test]
fn unary_bits_lengths_and_errors() {
    let cases: [UnaryCase; 3] = [
        (
            batch::mean_obliquity_batch,
            ricemath_sky::mean_obliquity,
            2_451_545.0,
            0.0,
        ),
        (
            batch::greenwich_mean_sidereal_time_batch,
            ricemath_sky::greenwich_mean_sidereal_time,
            2_451_545.0,
            0.0,
        ),
        (
            batch::illuminated_fraction_batch,
            ricemath_sky::illuminated_fraction,
            1.0,
            -1.0,
        ),
    ];
    for (bulk, scalar, valid, invalid) in cases {
        for n in [0, 1, 63, 64, 65, 200] {
            let input: Vec<_> = (0..n).map(|i| valid + f64::from(i) / 1000.0).collect();
            let mut output = vec![-7.0; input.len()];
            assert_eq!(bulk(&input, &mut output), Ok(()));
            for (&x, y) in input.iter().zip(output.iter()) {
                assert_eq!(y.to_bits(), scalar(x).unwrap().to_bits());
            }
            let mut wrong = vec![42.0; input.len() + 1];
            assert!(matches!(
                bulk(&input, &mut wrong),
                Err(BatchError::Length { .. })
            ));
            assert!(wrong.iter().all(|x| x.to_bits() == 42.0_f64.to_bits()));
            if n == 0 {
                continue;
            }
            for bad in [f64::NAN, f64::INFINITY, invalid] {
                let mut changed = input.clone();
                let index = changed.len() / 2;
                *changed.get_mut(index).unwrap() = bad;
                assert_eq!(
                    bulk(&changed, &mut output),
                    Err(BatchError::Element {
                        index,
                        error: scalar(bad).unwrap_err()
                    })
                );
                for (i, (&x, y)) in changed.iter().zip(output.iter()).enumerate() {
                    assert_eq!(
                        y.to_bits(),
                        if i == index {
                            f64::NAN.to_bits()
                        } else {
                            scalar(x).unwrap().to_bits()
                        }
                    );
                }
            }
        }
        let mut output = [0.0; 3];
        assert_eq!(
            bulk(&[f64::NAN, valid, invalid], &mut output),
            Err(BatchError::Element {
                index: 0,
                error: scalar(f64::NAN).unwrap_err()
            })
        );
        assert!(output.first().unwrap().is_nan() && output.last().unwrap().is_nan());
    }
}

#[test]
fn binary_bits_lengths_and_errors() {
    let cases: [BinaryCase; 2] = [
        (batch::tt_from_ut1_batch, ricemath_sky::tt_from_ut1),
        (batch::ut1_from_tt_batch, ricemath_sky::ut1_from_tt),
    ];
    for (bulk, scalar) in cases {
        for n in [0, 1, 63, 64, 65, 200] {
            let jd: Vec<_> = (0..n).map(|i| 2_451_545.0 + f64::from(i) / 100.0).collect();
            let dt: Vec<_> = (0..n).map(|i| 64.0 + f64::from(i)).collect();
            let mut output = vec![0.0; jd.len()];
            assert_eq!(bulk(&jd, &dt, &mut output), Ok(()));
            for ((&x, &y), z) in jd.iter().zip(&dt).zip(output.iter()) {
                assert_eq!(z.to_bits(), scalar(x, y).unwrap().to_bits());
            }
            let long = vec![42.0; jd.len() + 1];
            for (a, b) in [(&long, &dt), (&jd, &long)] {
                output.fill(42.0);
                assert!(matches!(
                    bulk(a, b, &mut output),
                    Err(BatchError::Length { .. })
                ));
                assert!(output.iter().all(|x| x.to_bits() == 42.0_f64.to_bits()));
            }
            let mut wrong = long.clone();
            assert!(matches!(
                bulk(&jd, &dt, &mut wrong),
                Err(BatchError::Length { .. })
            ));
            assert!(wrong.iter().all(|x| x.to_bits() == 42.0_f64.to_bits()));
            if n == 0 {
                continue;
            }
            binary_second_input_errors(bulk, scalar, &jd, &dt, &mut output);
            binary_first_input_errors(bulk, scalar, &jd, &dt, &mut output);
        }
        let mut output = [0.0; 3];
        assert_eq!(
            bulk(
                &[f64::NAN, 2_451_545.0, f64::INFINITY],
                &[64.0; 3],
                &mut output
            ),
            Err(BatchError::Element {
                index: 0,
                error: scalar(f64::NAN, 64.0).unwrap_err()
            })
        );
        assert!(output.first().unwrap().is_nan() && output.last().unwrap().is_nan());
    }
}

fn binary_first_input_errors(
    bulk: Binary,
    scalar: ScalarBinary,
    jd: &[f64],
    dt: &[f64],
    output: &mut [f64],
) {
    for bad in [f64::NAN, f64::INFINITY] {
        let mut changed = jd.to_vec();
        let index = changed.len() / 2;
        *changed.get_mut(index).unwrap() = bad;
        assert_eq!(
            bulk(&changed, dt, output),
            Err(BatchError::Element {
                index,
                error: scalar(bad, *dt.get(index).unwrap()).unwrap_err()
            })
        );
        for (i, ((&x, &y), z)) in changed.iter().zip(dt).zip(output.iter()).enumerate() {
            assert_eq!(
                z.to_bits(),
                if i == index {
                    f64::NAN.to_bits()
                } else {
                    scalar(x, y).unwrap().to_bits()
                }
            );
        }
    }
}

fn binary_second_input_errors(
    bulk: Binary,
    scalar: ScalarBinary,
    jd: &[f64],
    dt: &[f64],
    output: &mut [f64],
) {
    for bad in [f64::NAN, f64::INFINITY, 1_000_001.0] {
        let mut changed = dt.to_vec();
        let index = changed.len() / 2;
        *changed.get_mut(index).unwrap() = bad;
        assert_eq!(
            bulk(jd, &changed, output),
            Err(BatchError::Element {
                index,
                error: scalar(*jd.get(index).unwrap(), bad).unwrap_err()
            })
        );
        for (i, ((&x, &y), z)) in jd.iter().zip(&changed).zip(output.iter()).enumerate() {
            assert_eq!(
                z.to_bits(),
                if i == index {
                    f64::NAN.to_bits()
                } else {
                    scalar(x, y).unwrap().to_bits()
                }
            );
        }
    }
}

#[test]
fn benchmark_page_explains_each_batch_choice_and_simd_decision() {
    // Given the benchmark page, when each chosen function is inspected, then
    // its selection reason, SIMD decision, and arithmetic reason are present.
    let docs = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs");
    if !docs.is_dir() {
        println!("benchmark page check skipped: docs is absent from the package");
        return;
    }
    let page = std::fs::read_to_string(docs.join("benchmarks.md")).unwrap();
    let expected = [
        ("mean_obliquity", "Yes", "polynomial"),
        ("greenwich_mean_sidereal_time", "No", "remainder"),
        ("illuminated_fraction", "No", "cosine"),
        ("tt_from_ut1", "Yes", "addition"),
        ("ut1_from_tt", "Yes", "subtraction"),
    ];
    for (name, decision, reason) in expected {
        let prefix = format!("| `{name}` |");
        let rows: Vec<_> = page
            .lines()
            .filter(|line| line.starts_with(&prefix))
            .collect();
        assert_eq!(rows.len(), 1, "one decision for {name}");
        let cells: Vec<_> = rows.first().unwrap().split('|').map(str::trim).collect();
        assert_eq!(cells.len(), 6);
        assert!(
            !cells.get(2).unwrap().is_empty(),
            "selection reason for {name}"
        );
        assert_eq!(*cells.get(3).unwrap(), decision);
        assert!(
            cells.get(4).unwrap().contains(reason),
            "SIMD reason for {name}"
        );
    }
    assert!(page.contains("no speed measurement was made"));
}
