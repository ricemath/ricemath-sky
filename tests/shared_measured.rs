//! The measured-value types are the shared types of `ricemath-core` (alias `num_core`).

use num_core::Fraction;
use num_core::measured::{Measured, UncertainError as SharedError};
use ricemath_sky::time::julian_day_u;
use ricemath_sky::uncertain::UncertainError;

/// Given a shared `Measured` value, when it goes into a `_u` function, then it builds with no conversion.
#[test]
fn shared_measured_goes_into_u_function() {
    let day: Measured<f64> = Measured::new(1.5, 0.01).unwrap();
    let r = julian_day_u(2000, 1, day).unwrap();
    let plain = ricemath_sky::time::julian_day(2000, 1, 1.5).unwrap();
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(r.std_dev > 0.0);
}

/// Given a fraction, when `Measured::from_fraction` runs, then the input has no uncertainty.
#[test]
fn from_fraction_has_no_uncertainty() {
    let m = Measured::<f64>::from_fraction(Fraction::new(3, 2).unwrap()).unwrap();
    assert_eq!(m.value(), 1.5);
    assert_eq!(m.std_dev(), 0.0);
    let r = julian_day_u(2000, 1, m).unwrap();
    assert_eq!(r.std_dev, 0.0);
}

/// Given `Measured::new(1.0, -1.0)`, when `?` changes the error, then its text is the old text.
#[test]
fn bad_std_dev_error_text_is_unchanged() {
    fn make() -> Result<Measured<f64>, UncertainError> {
        Ok(Measured::new(1.0, -1.0)?)
    }
    let e = make().unwrap_err();
    assert_eq!(e, UncertainError::BadStdDev { input: "" });
    assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
    let _: SharedError = Measured::new(1.0, f64::NAN).unwrap_err();
}
