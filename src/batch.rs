//! Allocation-free table calls with scalar arithmetic and caller-owned output.
//! Length errors leave output untouched. Element errors write canonical NaN,
//! continue through the table, and return the first scalar error and its index.
//! Citation: source: this repository (API definition); locator: missing; read: none.

use crate::Error;

/// Failure of a table call.
/// Citation: source: this repository (API definition); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BatchError {
    /// An input slice does not match the output length.
    /// Citation: source: this repository (API definition); locator: missing; read: none.
    Length {
        /// Scalar argument name.
        /// Citation: source: this repository (API definition); locator: missing; read: none.
        name: &'static str,
        /// Output length.
        /// Citation: source: this repository (API definition); locator: missing; read: none.
        expected: usize,
        /// Input length.
        /// Citation: source: this repository (API definition); locator: missing; read: none.
        found: usize,
    },
    /// The first failing scalar call; all rows have been written.
    /// Citation: source: this repository (API definition); locator: missing; read: none.
    Element {
        /// Zero-based row index.
        /// Citation: source: this repository (API definition); locator: missing; read: none.
        index: usize,
        /// Error returned by the scalar function.
        /// Citation: source: this repository (API definition); locator: missing; read: none.
        error: Error,
    },
}

fn length(name: &'static str, found: usize, expected: usize) -> Result<(), BatchError> {
    if found == expected {
        Ok(())
    } else {
        Err(BatchError::Length {
            name,
            expected,
            found,
        })
    }
}

fn write_rows(
    rows: impl Iterator<Item = Result<f64, Error>>,
    out: &mut [f64],
) -> Result<(), BatchError> {
    let mut first = None;
    for (index, (result, target)) in rows.zip(out).enumerate() {
        *target = match result {
            Ok(value) => value,
            Err(error) => {
                if first.is_none() {
                    first = Some(BatchError::Element { index, error });
                }
                f64::NAN
            }
        };
    }
    first.map_or(Ok(()), Err)
}

/// Evaluates [`crate::mean_obliquity`] for each row, preserving scalar bits.
///
/// # Usage
/// Supply equally sized input slices and a caller-owned output slice.
/// Input is a TT Julian day; output is an angle in radians.
/// Valid ranges are those of [`crate::mean_obliquity`].
/// # Errors
/// Length errors leave output untouched. Invalid rows get NaN; the first
/// scalar error and its index are returned after all rows are processed.
/// # Examples
/// ```
/// let mut out = [0.0];
/// ricemath_sky::batch::mean_obliquity_batch(&[2_451_545.0], &mut out).unwrap();
/// ```
/// # See also
/// [`crate::mean_obliquity`] defines every row's arithmetic and input checks.
///
/// Citation: source: this repository (scalar delegation); locator: missing; read: none.
///
/// # References
///
/// Method: `docs/methods/batch.md#mean_obliquity_batch`. Status: complete.
///
/// - This repository (definition).
pub fn mean_obliquity_batch(jd_tt: &[f64], out: &mut [f64]) -> Result<(), BatchError> {
    length("jd_tt", jd_tt.len(), out.len())?;
    write_rows(jd_tt.iter().map(|&value| crate::mean_obliquity(value)), out)
}

/// Evaluates [`crate::greenwich_mean_sidereal_time`] for each row, preserving scalar bits.
///
/// # Usage
/// Supply equally sized input slices and a caller-owned output slice.
/// Input is a UT1 Julian day; output is an angle in radians.
/// Valid ranges are those of [`crate::greenwich_mean_sidereal_time`].
/// # Errors
/// Length errors leave output untouched. Invalid rows get NaN; the first
/// scalar error and its index are returned after all rows are processed.
/// # Examples
/// ```
/// let mut out = [0.0];
/// ricemath_sky::batch::greenwich_mean_sidereal_time_batch(&[2_451_545.0], &mut out).unwrap();
/// ```
/// # See also
/// [`crate::greenwich_mean_sidereal_time`] defines every row's arithmetic and input checks.
///
/// Citation: source: this repository (scalar delegation); locator: missing; read: none.
///
/// # References
///
/// Method: `docs/methods/batch.md#greenwich_mean_sidereal_time_batch`. Status: complete.
///
/// - This repository (definition).
pub fn greenwich_mean_sidereal_time_batch(
    jd_ut1: &[f64],
    out: &mut [f64],
) -> Result<(), BatchError> {
    length("jd_ut1", jd_ut1.len(), out.len())?;
    write_rows(
        jd_ut1
            .iter()
            .map(|&value| crate::greenwich_mean_sidereal_time(value)),
        out,
    )
}

/// Evaluates [`crate::illuminated_fraction`] for each row, preserving scalar bits.
///
/// # Usage
/// Supply equally sized input slices and a caller-owned output slice.
/// Input is a phase angle in radians; output is a dimensionless fraction.
/// Valid ranges are those of [`crate::illuminated_fraction`].
/// # Errors
/// Length errors leave output untouched. Invalid rows get NaN; the first
/// scalar error and its index are returned after all rows are processed.
/// # Examples
/// ```
/// let mut out = [0.0];
/// ricemath_sky::batch::illuminated_fraction_batch(&[1.0], &mut out).unwrap();
/// ```
/// # See also
/// [`crate::illuminated_fraction`] defines every row's arithmetic and input checks.
///
/// Citation: source: this repository (scalar delegation); locator: missing; read: none.
///
/// # References
///
/// Method: `docs/methods/batch.md#illuminated_fraction_batch`. Status: complete.
///
/// - This repository (definition).
pub fn illuminated_fraction_batch(phase_angle: &[f64], out: &mut [f64]) -> Result<(), BatchError> {
    length("phase_angle", phase_angle.len(), out.len())?;
    write_rows(
        phase_angle
            .iter()
            .map(|&value| crate::illuminated_fraction(value)),
        out,
    )
}

/// Evaluates [`crate::tt_from_ut1`] for each row, preserving scalar bits.
///
/// # Usage
/// Supply equally sized input slices and a caller-owned output slice.
/// Inputs are UT1 Julian days and delta T in seconds; outputs are TT Julian days.
/// Valid ranges are those of [`crate::tt_from_ut1`].
/// # Errors
/// Length errors leave output untouched. Invalid rows get NaN; the first
/// scalar error and its index are returned after all rows are processed.
/// # Examples
/// ```
/// let mut out = [0.0];
/// ricemath_sky::batch::tt_from_ut1_batch(&[2_451_545.0], &[64.0], &mut out).unwrap();
/// ```
/// # See also
/// [`crate::tt_from_ut1`] defines every row's arithmetic and input checks.
///
/// Citation: source: this repository (scalar delegation); locator: missing; read: none.
///
/// # References
///
/// Method: `docs/methods/batch.md#tt_from_ut1_batch`. Status: complete.
///
/// - This repository (definition).
pub fn tt_from_ut1_batch(
    jd_ut1: &[f64],
    delta_t: &[f64],
    out: &mut [f64],
) -> Result<(), BatchError> {
    length("jd_ut1", jd_ut1.len(), out.len())?;
    length("delta_t", delta_t.len(), out.len())?;
    write_rows(
        jd_ut1
            .iter()
            .zip(delta_t)
            .map(|(&jd, &dt)| crate::tt_from_ut1(jd, dt)),
        out,
    )
}

/// Evaluates [`crate::ut1_from_tt`] for each row, preserving scalar bits.
///
/// # Usage
/// Supply equally sized input slices and a caller-owned output slice.
/// Inputs are TT Julian days and delta T in seconds; outputs are UT1 Julian days.
/// Valid ranges are those of [`crate::ut1_from_tt`].
/// # Errors
/// Length errors leave output untouched. Invalid rows get NaN; the first
/// scalar error and its index are returned after all rows are processed.
/// # Examples
/// ```
/// let mut out = [0.0];
/// ricemath_sky::batch::ut1_from_tt_batch(&[2_451_545.0], &[64.0], &mut out).unwrap();
/// ```
/// # See also
/// [`crate::ut1_from_tt`] defines every row's arithmetic and input checks.
///
/// Citation: source: this repository (scalar delegation); locator: missing; read: none.
///
/// # References
///
/// Method: `docs/methods/batch.md#ut1_from_tt_batch`. Status: complete.
///
/// - This repository (definition).
pub fn ut1_from_tt_batch(
    jd_tt: &[f64],
    delta_t: &[f64],
    out: &mut [f64],
) -> Result<(), BatchError> {
    length("jd_tt", jd_tt.len(), out.len())?;
    length("delta_t", delta_t.len(), out.len())?;
    write_rows(
        jd_tt
            .iter()
            .zip(delta_t)
            .map(|(&jd, &dt)| crate::ut1_from_tt(jd, dt)),
        out,
    )
}
