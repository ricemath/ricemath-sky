//! The error type of every function, and the shared input checks.
//!
//! Citation: source: none (no external source text was read); locator: missing; read: none.
//!
//! Design point C3 (`PLAN.md`). The checks are crate-internal. A function checks its inputs
//! first, in the order of its arguments, and computes nothing before they pass. The first
//! input that fails is the name in the error.

use core::f64::consts::FRAC_PI_2;
use core::fmt;

use crate::constants::{J2000, JD_SPAN};

/// Why a function gave no value.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: NaN, infinite, or outside its domain (for example a latitude
    /// above `pi / 2`, a month 13, or a date outside the accepted range).
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    InvalidInput {
        /// The name of the argument, as in the signature (for example `"jd_tt"`,
        /// `"latitude"`, `"month"`).
        ///
        /// Citation: source: none (no external source text was read); locator: missing; read: none.
        name: &'static str,
        /// What is wrong.
        ///
        /// Citation: source: none (no external source text was read); locator: missing; read: none.
        reason: &'static str,
    },
    /// The inputs are valid, but the quantity has no finite value there (for example a body
    /// function of a search that gives a non-finite position).
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    NoValue {
        /// Why.
        ///
        /// Citation: source: none (no external source text was read); locator: missing; read: none.
        reason: &'static str,
    },
    /// An iteration did not meet its stop rule within its step limit.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    NoConvergence {
        /// Which iteration.
        ///
        /// Citation: source: none (no external source text was read); locator: missing; read: none.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
            Self::NoConvergence { reason } => write!(f, "no convergence: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// The error of an input that is not valid.
pub(crate) fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// Checks that `v` is finite.
pub(crate) fn check_finite(name: &'static str, v: f64) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(invalid(name, "must be finite"))
    }
}

/// Checks a latitude or a declination: finite and `|v| <= pi / 2` (the `f64` value of `pi / 2`
/// is accepted).
pub(crate) fn check_latitude(name: &'static str, v: f64) -> Result<(), Error> {
    if v.is_finite() && (-FRAC_PI_2..=FRAC_PI_2).contains(&v) {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and in [-pi/2, pi/2]"))
    }
}

/// Checks a Julian day of the accepted range of the models: finite and at most
/// [`JD_SPAN`] days (ten Julian centuries) from J2000.0.
pub(crate) fn check_jd(name: &'static str, jd: f64) -> Result<(), Error> {
    if jd.is_finite() && libm::fabs(jd - J2000) <= JD_SPAN {
        Ok(())
    } else {
        Err(invalid(
            name,
            "must be finite and within 365250 days of J2000.0",
        ))
    }
}

/// Checks a difference `TT - UT1` in seconds: finite and at most `1e6` in magnitude.
pub(crate) fn check_delta_t(name: &'static str, v: f64) -> Result<(), Error> {
    if v.is_finite() && libm::fabs(v) <= 1e6 {
        Ok(())
    } else {
        Err(invalid(
            name,
            "must be finite and at most 1e6 seconds in magnitude",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, check_delta_t, check_finite, check_jd, check_latitude};

    #[test]
    fn checks() {
        assert_eq!(check_finite("x", -1e300), Ok(()));
        assert!(check_finite("x", f64::NAN).is_err());
        assert_eq!(
            check_latitude("latitude", core::f64::consts::FRAC_PI_2),
            Ok(())
        );
        assert!(matches!(
            check_latitude("latitude", 1.6),
            Err(Error::InvalidInput {
                name: "latitude",
                ..
            })
        ));
        assert_eq!(check_jd("jd_tt", 2_451_545.0 + 365_250.0), Ok(()));
        assert!(check_jd("jd_tt", 2_451_545.0 - 365_251.0).is_err());
        assert!(check_jd("jd_tt", f64::INFINITY).is_err());
        assert_eq!(check_delta_t("delta_t", -1e6), Ok(()));
        assert!(check_delta_t("delta_t", 1.5e6).is_err());
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "jd_tt",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input jd_tt: x");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        assert_eq!(
            Error::NoConvergence { reason: "r" }.to_string(),
            "no convergence: r"
        );
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
