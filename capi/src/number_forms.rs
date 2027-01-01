//! Checked scalar conversions shared by the generated C number forms.
use super::{Fault, RM_SKY_INVALID_INPUT, RM_SKY_NO_VALUE, RM_SKY_NULL_POINTER, RmRatio};
use ricemath_sky::{ExactNumber, Fraction};

pub(super) fn number_out<T>(out: *mut T, position: i32) -> Result<(), Fault> {
    if out.is_null() {
        Err(Fault {
            code: RM_SKY_NULL_POINTER + 256 * (position + 1),
            field: "out",
            reason: "the pointer is null",
        })
    } else {
        Ok(())
    }
}

fn invalid(field: &'static str, position: i32) -> Fault {
    Fault {
        code: RM_SKY_INVALID_INPUT + 256 * (position + 1),
        field,
        reason: "the ratio is invalid or its integer cannot be represented by double",
    }
}

pub(super) fn number_integer(value: i64, field: &'static str, position: i32) -> Result<f64, Fault> {
    value.to_f64().ok_or_else(|| invalid(field, position))
}

pub(super) fn number_ratio(
    value: RmRatio,
    field: &'static str,
    position: i32,
) -> Result<f64, Fault> {
    let fraction = Fraction::new(value.num.into(), value.den.into())
        .ok_or_else(|| invalid(field, position))?;
    if fraction.denom() == 1 {
        let magnitude = fraction.numer().unsigned_abs();
        let bits = 128 - magnitude.leading_zeros();
        if bits > 53 + magnitude.trailing_zeros() {
            Err(invalid(field, position))
        } else {
            fraction.to_f64().ok_or_else(|| invalid(field, position))
        }
    } else {
        (value.num, value.den)
            .to_f64()
            .ok_or_else(|| invalid(field, position))
    }
}

fn range() -> Fault {
    Fault {
        code: RM_SKY_NO_VALUE,
        field: "out",
        reason: "the result is outside the range of the requested number form",
    }
}

pub(super) fn number_exact(value: Fraction) -> Result<RmRatio, Fault> {
    Ok(RmRatio {
        num: i64::try_from(value.numer()).map_err(|_| range())?,
        den: i64::try_from(value.denom()).map_err(|_| range())?,
    })
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "the checked rounding of a C float result"
)]
pub(super) fn number_single(value: f64) -> Result<f32, Fault> {
    let result = value as f32;
    if value.is_finite() && !result.is_finite() {
        Err(range())
    } else {
        Ok(result)
    }
}

/// Angular shadow radii in radians, for the scalar number forms.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmSkyShadowRadii {
    /// Umbral radius.
    pub umbra: f64,
    /// Penumbral radius.
    pub penumbra: f64,
}

/// Adapts the two plain outputs to a temporary struct.
pub(super) unsafe fn number_shadow(
    jd: f64,
    out: *mut RmSkyShadowRadii,
    detail: *mut super::RmSkyErrorDetail,
) -> i32 {
    let mut umbra = 0.0;
    let mut penumbra = 0.0;
    // SAFETY: temporary scalar outputs are separate and writable.
    let status =
        unsafe { super::rm_sky_lunar_shadow_radii(jd, &raw mut umbra, &raw mut penumbra, detail) };
    if status == 0 {
        // SAFETY: the generated caller supplies a writable temporary.
        unsafe { out.write(RmSkyShadowRadii { umbra, penumbra }) };
    }
    status
}

#[cfg(test)]
mod tests {
    use super::number_single;
    #[test]
    fn finite_result_above_float_range_is_refused() {
        assert!(number_single(1e39).is_err());
        assert_eq!(number_single(0.5).ok(), Some(0.5));
    }
}
