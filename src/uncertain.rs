//! Numbers with an uncertainty: the types of the `_u` and `_propagate` calls.
//!
//! A [`Measured`] number is a value with a standard deviation. A `_u` function takes one
//! [`Measured`] for each real input of its plain function and gives an [`Uncertain`] result:
//! the value has the same bits as the plain result, and the standard deviation follows from the
//! exact partial derivatives (first order, identity correlation). A `_propagate` function takes
//! arrays and an optional correlation matrix, and gives the gradient too.
//!
//! The plain functions do not change and do not use this module.
//!
//! Citation: source: none (no external source text was read); locator: missing; read: none.

use core::fmt;
use core::ops::{Add, Div, Mul, Neg, Sub};

use crate::error::Error;

/// A value with a standard deviation (same unit as the value). `std_dev` 0 is an exact input.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl Measured<f64> {
    /// A measured number. The value is not checked here: the function that receives it checks
    /// the range, as the plain call does.
    ///
    /// # Errors
    ///
    /// [`UncertainError::BadStdDev`] when `std_dev` is negative, infinite or NaN.
    ///
    /// # Usage
    ///
    /// Make one `Measured` for each real input of a `_u` function. Both numbers have the unit of the input (for example radian or degree, as the function says); the range of `std_dev` is at least 0.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sky::uncertain::Measured;
    /// let m = Measured::new(2.0, 0.1).unwrap();
    /// assert_eq!(m.value(), 2.0);
    /// assert!(Measured::new(2.0, -1.0).is_err());
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::exact`]
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#measurednew`. Status: complete.
    ///
    /// - This repository (definition).
    pub fn new(value: f64, std_dev: f64) -> Result<Self, UncertainError> {
        if std_dev.is_finite() && std_dev >= 0.0 {
            Ok(Self { value, std_dev })
        } else {
            Err(UncertainError::BadStdDev { input: "" })
        }
    }

    #[must_use]
    /// An exact number: `std_dev` is 0. The value has the unit of the input, such as radian or degree, and is not checked here (range: any finite or non-finite number).
    ///
    /// # Usage
    ///
    /// For an input that has no uncertainty.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sky::uncertain::Measured;
    /// assert_eq!(Measured::exact(1.5).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::new`]
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#measuredexact`. Status: complete.
    ///
    /// - This repository (definition).
    pub fn exact(value: f64) -> Self {
        Self {
            value,
            std_dev: 0.0,
        }
    }

    #[must_use]
    /// The value, in the unit of the input, such as radian or degree (range: not checked).
    ///
    /// # Usage
    ///
    /// Reads the nominal value.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sky::uncertain::Measured;
    /// assert_eq!(Measured::exact(1.5).value(), 1.5);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::std_dev`]
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#measuredvalue`. Status: complete.
    ///
    /// - This repository (definition).
    pub fn value(&self) -> f64 {
        self.value
    }

    #[must_use]
    /// The standard deviation, in the unit of the input, such as radian or degree (range: at least 0).
    ///
    /// # Usage
    ///
    /// Reads the standard deviation.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sky::uncertain::Measured;
    /// assert_eq!(Measured::exact(1.5).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::value`]
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#measuredstd_dev`. Status: complete.
    ///
    /// - This repository (definition).
    pub fn std_dev(&self) -> f64 {
        self.std_dev
    }
}

/// The kind of a warning.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// The nominal value plus or minus 2 standard deviations leaves the range of an input.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    NearLimit,
}

/// A warning that names the input.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// The kind.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub kind: WarningKind,
    /// The name of the input.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "near_limit: {}", self.input)
    }
}

/// A result with a standard deviation and an optional warning.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Uncertain<T> {
    /// The value (the bits of the plain result).
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub value: T,
    /// The standard deviation, in the unit of the input, such as radian or degree (range: at least 0).
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub std_dev: T,
    /// A warning, when there is one.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub warning: Option<Warning>,
}

impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        match self.warning {
            Some(w) => write!(f, " (warning: {w})"),
            None => Ok(()),
        }
    }
}

/// An output that has no correct standard deviation, with the reason.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// The reason.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

/// One output of a function with more outputs.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

/// The error of an uncertain call.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation that is negative, infinite or NaN (`input` is empty when unknown).
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    BadStdDev {
        /// The name of the input.
        ///
        /// Citation: source: none (no external source text was read); locator: missing; read: none.
        input: &'static str,
    },
    /// A correlation matrix that is not valid.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    BadCorrelation {
        /// What is wrong.
        ///
        /// Citation: source: none (no external source text was read); locator: missing; read: none.
        reason: &'static str,
    },
    /// The only output is unavailable.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    Unavailable(Unavailable),
    /// The plain call fails with this error.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    Plain(Error),
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input } => {
                if input.is_empty() {
                    write!(f, "std_dev is negative, infinite or NaN")
                } else {
                    write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
                }
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => u.fmt(f),
            Self::Plain(e) => e.fmt(f),
        }
    }
}

impl core::error::Error for UncertainError {}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

/// The result of a `_propagate` form with one output.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Propagated<T, const N: usize> {
    /// The output.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub output: Uncertain<T>,
    /// The full partial derivatives, one for each input, also of an exact input.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub gradient: [T; N],
}

/// One output of a `_propagate` form with more outputs.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
pub type PropagatedField<const N: usize> = Result<Propagated<f64, N>, Unavailable>;

/// A correlation matrix of `N` inputs.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
pub type Correlation<const N: usize> = [[f64; N]; N];

/// The description of one input: name, reason text and range.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Input {
    pub(crate) name: &'static str,
    pub(crate) reason: &'static str,
    pub(crate) lo: f64,
    pub(crate) hi: f64,
}

/// `input!("name", lo, hi)` describes an input with a range.
macro_rules! input {
    ($name:literal, $lo:expr, $hi:expr) => {
        $crate::uncertain::Input {
            name: $name,
            reason: concat!("no single slope with respect to ", $name),
            lo: $lo,
            hi: $hi,
        }
    };
}
pub(crate) use input;

/// A value with its partial derivatives for `N` inputs (forward mode, exact).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Dual<const N: usize> {
    pub(crate) v: f64,
    pub(crate) g: [f64; N],
}

impl<const N: usize> Dual<N> {
    /// A constant.
    pub(crate) fn c(v: f64) -> Self {
        Self { v, g: [0.0; N] }
    }

    /// Input number `i` with value `v`.
    pub(crate) fn var(v: f64, i: usize) -> Self {
        let mut g = [0.0; N];
        if let Some(s) = g.get_mut(i) {
            *s = 1.0;
        }
        Self { v, g }
    }

    fn lin(self, other: Self, a: f64, b: f64, v: f64) -> Self {
        let mut g = [0.0; N];
        for ((o, x), y) in g.iter_mut().zip(&self.g).zip(&other.g) {
            *o = a * x + b * y;
        }
        Self { v, g }
    }

    fn chain(self, dv: f64, v: f64) -> Self {
        let mut g = self.g;
        for o in &mut g {
            *o *= dv;
        }
        Self { v, g }
    }

    pub(crate) fn sin(self) -> Self {
        self.chain(libm::cos(self.v), libm::sin(self.v))
    }

    pub(crate) fn cos(self) -> Self {
        self.chain(-libm::sin(self.v), libm::cos(self.v))
    }

    pub(crate) fn atan2(self, x: Self) -> Self {
        // self is y: d atan2(y, x) = (x dy - y dx) / (x^2 + y^2)
        let h = libm::hypot(x.v, self.v);
        self.lin(x, x.v / h / h, -self.v / h / h, libm::atan2(self.v, x.v))
    }

    pub(crate) fn hypot(self, y: Self) -> Self {
        let h = libm::hypot(self.v, y.v);
        self.lin(y, self.v / h, y.v / h, h)
    }

    /// The angle in radians of an angle in degrees (the whole turns are removed from the value).
    pub(crate) fn deg_to_rad(self) -> Self {
        self.chain(
            core::f64::consts::PI / 180.0,
            crate::math::deg_to_rad(self.v),
        )
    }
}

impl<const N: usize> Add for Dual<N> {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        self.lin(o, 1.0, 1.0, self.v + o.v)
    }
}
impl<const N: usize> Sub for Dual<N> {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        self.lin(o, 1.0, -1.0, self.v - o.v)
    }
}
impl<const N: usize> Mul for Dual<N> {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        self.lin(o, o.v, self.v, self.v * o.v)
    }
}
impl<const N: usize> Mul<f64> for Dual<N> {
    type Output = Self;
    fn mul(self, k: f64) -> Self {
        self.chain(k, self.v * k)
    }
}
impl<const N: usize> Div<f64> for Dual<N> {
    type Output = Self;
    fn div(self, k: f64) -> Self {
        self.chain(1.0 / k, self.v / k)
    }
}
impl<const N: usize> Add<f64> for Dual<N> {
    type Output = Self;
    fn add(self, k: f64) -> Self {
        Self {
            v: self.v + k,
            g: self.g,
        }
    }
}
impl<const N: usize> Neg for Dual<N> {
    type Output = Self;
    fn neg(self) -> Self {
        self.chain(-1.0, -self.v)
    }
}

fn at<const N: usize>(a: &[f64; N], i: usize) -> f64 {
    a.get(i).copied().unwrap_or(0.0)
}

fn at2<const N: usize>(a: &Correlation<N>, i: usize, j: usize) -> f64 {
    a.get(i).map_or(0.0, |row| at(row, j))
}

/// Checks the standard deviations.
pub(crate) fn check_std<const N: usize>(
    std: &[f64; N],
    inputs: &[Input; N],
) -> Result<(), UncertainError> {
    for (u, inp) in std.iter().zip(inputs) {
        if !(u.is_finite() && *u >= 0.0) {
            return Err(UncertainError::BadStdDev { input: inp.name });
        }
    }
    Ok(())
}

/// Checks a correlation matrix: finite, symmetric, diagonal 1, positive semidefinite.
pub(crate) fn check_corr<const N: usize>(r: &Correlation<N>) -> Result<(), UncertainError> {
    let bad = |reason| Err(UncertainError::BadCorrelation { reason });
    for i in 0..N {
        if !at2(r, i, i).is_finite() || libm::fabs(at2(r, i, i) - 1.0) > 0.0 {
            return bad("has a diagonal other than 1");
        }
        for j in 0..N {
            let a = at2(r, i, j);
            if !a.is_finite() || libm::fabs(a - at2(r, j, i)) > 0.0 {
                return bad("is not symmetric");
            }
        }
    }
    // Cholesky with a tolerance: a pivot below -1e-10 means a negative eigenvalue.
    let mut l = [[0.0_f64; N]; N];
    for j in 0..N {
        let mut s = at2(r, j, j);
        for k in 0..j {
            s -= at2(&l, j, k) * at2(&l, j, k);
        }
        if s < -1e-10 {
            return bad("is not positive semidefinite");
        }
        let d = if s > 0.0 { libm::sqrt(s) } else { 0.0 };
        if let Some(e) = l.get_mut(j).and_then(|row| row.get_mut(j)) {
            *e = d;
        }
        for i in (j + 1)..N {
            let mut t = at2(r, i, j);
            for k in 0..j {
                t -= at2(&l, i, k) * at2(&l, j, k);
            }
            if d > 1e-12 {
                if let Some(e) = l.get_mut(i).and_then(|row| row.get_mut(j)) {
                    *e = t / d;
                }
            } else if libm::fabs(t) > 1e-10 {
                return bad("is not positive semidefinite");
            }
        }
    }
    Ok(())
}

/// The first input whose nominal value plus or minus 2 standard deviations leaves its range.
pub(crate) fn near_limit<const N: usize>(
    x: &[f64; N],
    std: &[f64; N],
    inputs: &[Input; N],
) -> Option<Warning> {
    for ((v, u), inp) in x.iter().zip(std).zip(inputs) {
        if *u > 0.0 && (v - 2.0 * u < inp.lo || v + 2.0 * u > inp.hi) {
            return Some(Warning {
                kind: WarningKind::NearLimit,
                input: inp.name,
            });
        }
    }
    None
}

/// The standard deviation of one output from its gradient. `strict` (the `_propagate` forms):
/// a gradient entry that is not finite makes the output unavailable also for an exact input.
pub(crate) fn sigma<const N: usize>(
    grad: &[f64; N],
    std: &[f64; N],
    corr: Option<&Correlation<N>>,
    inputs: &[Input; N],
    strict: bool,
) -> Result<f64, Unavailable> {
    for ((g, u), inp) in grad.iter().zip(std).zip(inputs) {
        if !g.is_finite() && (strict || *u > 0.0) {
            return Err(Unavailable { reason: inp.reason });
        }
    }
    let term = |i: usize| {
        let g = at(grad, i);
        let u = at(std, i);
        if u > 0.0 { g * u } else { 0.0 }
    };
    let mut var = 0.0;
    for i in 0..N {
        for j in 0..N {
            let r = match corr {
                Some(m) => at2(m, i, j),
                None if i == j => 1.0,
                None => 0.0,
            };
            if r != 0.0 {
                var += term(i) * term(j) * r;
            }
        }
    }
    let s = libm::sqrt(if var > 0.0 { var } else { 0.0 });
    if s.is_finite() {
        Ok(s)
    } else {
        Err(Unavailable {
            reason: "the standard deviation is not finite",
        })
    }
}

/// One output with its gradient.
pub(crate) fn output<const N: usize>(
    value: f64,
    grad: [f64; N],
    std: &[f64; N],
    corr: Option<&Correlation<N>>,
    inputs: &[Input; N],
    warning: Option<Warning>,
    strict: bool,
) -> PropagatedField<N> {
    let std_dev = sigma(&grad, std, corr, inputs, strict)?;
    Ok(Propagated {
        output: Uncertain {
            value,
            std_dev,
            warning,
        },
        gradient: grad,
    })
}

/// The `Field` of a `_u` output.
pub(crate) fn field<const N: usize>(p: PropagatedField<N>) -> Field<f64> {
    p.map(|p| p.output)
}

/// The values and standard deviations of `N` measured inputs.
pub(crate) fn split<const N: usize>(m: &[Measured<f64>; N]) -> ([f64; N], [f64; N]) {
    let mut x = [0.0; N];
    let mut u = [0.0; N];
    for ((m, a), b) in m.iter().zip(&mut x).zip(&mut u) {
        *a = m.value;
        *b = m.std_dev;
    }
    (x, u)
}

/// A function with one output: the plain call gives the value, the duals give the gradient.
pub(crate) fn run1<const N: usize>(
    inputs: &[Input; N],
    m: &[Measured<f64>; N],
    corr: Option<&Correlation<N>>,
    strict: bool,
    plain: impl FnOnce([f64; N]) -> Result<f64, Error>,
    dual: impl FnOnce([Dual<N>; N]) -> Dual<N>,
) -> Result<Propagated<f64, N>, UncertainError> {
    let (x, u) = split(m);
    check_std(&u, inputs)?;
    if let Some(c) = corr {
        check_corr(c)?;
    }
    let value = plain(x)?;
    let mut d = [Dual::c(0.0); N];
    for (i, (slot, v)) in d.iter_mut().zip(&x).enumerate() {
        *slot = Dual::var(*v, i);
    }
    let out = dual(d);
    let w = near_limit(&x, &u, inputs);
    output(value, out.g, &u, corr, inputs, w, strict).map_err(UncertainError::Unavailable)
}

/// A function with two outputs.
pub(crate) fn run2<const N: usize>(
    inputs: &[Input; N],
    m: &[Measured<f64>; N],
    corr: Option<&Correlation<N>>,
    strict: bool,
    plain: impl FnOnce([f64; N]) -> Result<(f64, f64), Error>,
    dual: impl FnOnce([Dual<N>; N]) -> [Dual<N>; 2],
) -> Result<[PropagatedField<N>; 2], UncertainError> {
    let (x, u) = split(m);
    check_std(&u, inputs)?;
    if let Some(c) = corr {
        check_corr(c)?;
    }
    let (v0, v1) = plain(x)?;
    let mut d = [Dual::c(0.0); N];
    for (i, (slot, v)) in d.iter_mut().zip(&x).enumerate() {
        *slot = Dual::var(*v, i);
    }
    let [o0, o1] = dual(d);
    let w = near_limit(&x, &u, inputs);
    Ok([
        output(v0, o0.g, &u, corr, inputs, w, strict),
        output(v1, o1.g, &u, corr, inputs, w, strict),
    ])
}

/// The measured inputs of a `_propagate` call.
pub(crate) fn join<const N: usize>(
    x: &[f64; N],
    u: &[f64; N],
    inputs: &[Input; N],
) -> Result<[Measured<f64>; N], UncertainError> {
    check_std(u, inputs)?;
    let mut m = [Measured::exact(0.0); N];
    for ((slot, a), b) in m.iter_mut().zip(x).zip(u) {
        *slot = Measured {
            value: *a,
            std_dev: *b,
        };
    }
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measured_checks_std() {
        assert!(Measured::new(1.0, f64::NAN).is_err());
        assert!(Measured::new(1.0, f64::INFINITY).is_err());
        assert!(Measured::new(1.0, -0.0).is_ok());
        assert_eq!(Measured::exact(3.0).std_dev(), 0.0);
    }

    #[test]
    fn correlation_checks() {
        assert!(check_corr(&[[1.0, 0.5], [0.5, 1.0]]).is_ok());
        assert!(check_corr(&[[1.0, 1.0], [1.0, 1.0]]).is_ok());
        assert!(check_corr(&[[1.0, 0.5], [0.4, 1.0]]).is_err());
        assert!(check_corr(&[[2.0, 0.0], [0.0, 1.0]]).is_err());
        assert!(check_corr(&[[1.0, 1.5], [1.5, 1.0]]).is_err());
    }
}
