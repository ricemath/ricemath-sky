//! Checked scalar conversions shared by the generated C number forms.
use super::{Fault, RM_SKY_INVALID_INPUT, RM_SKY_NO_VALUE, RM_SKY_NULL_POINTER, RmRatio};
use ricemath_sky::{ExactNumber, Fraction};

pub(super) fn number_out<T>(out: *mut T, position: i32) -> Result<(), Fault> {
    if out.is_null() {
        Err(Fault { code: RM_SKY_NULL_POINTER + 256 * (position + 1), field: "out", reason: "the pointer is null" })
    } else { Ok(()) }
}

fn invalid(field: &'static str, position: i32) -> Fault {
    Fault { code: RM_SKY_INVALID_INPUT + 256 * (position + 1), field,
        reason: "the ratio is invalid or its integer cannot be represented by double" }
}

pub(super) fn number_integer(value: i64, field: &'static str, position: i32) -> Result<f64, Fault> {
    value.to_f64().ok_or_else(|| invalid(field, position))
}

pub(super) fn number_ratio(value: RmRatio, field: &'static str, position: i32) -> Result<f64, Fault> {
    let fraction = Fraction::new(value.num.into(), value.den.into()).ok_or_else(|| invalid(field, position))?;
    if fraction.denom() == 1 {
        let integer = i64::try_from(fraction.numer()).map_err(|_| invalid(field, position))?;
        number_integer(integer, field, position)
    } else {
        (value.num, value.den).to_f64().ok_or_else(|| invalid(field, position))
    }
}

fn range() -> Fault {
    Fault { code: RM_SKY_NO_VALUE, field: "out", reason: "the result is outside the range of the requested number form" }
}

pub(super) fn number_exact(value: Fraction) -> Result<RmRatio, Fault> {
    Ok(RmRatio { num: i64::try_from(value.numer()).map_err(|_| range())?,
        den: i64::try_from(value.denom()).map_err(|_| range())? })
}

#[expect(clippy::cast_possible_truncation, reason = "the checked rounding of a C float result")]
pub(super) fn number_single(value: f64) -> Result<f32, Fault> {
    let result = value as f32;
    if value.is_finite() && !result.is_finite() { Err(range()) } else { Ok(result) }
}
