// Copyright (c) 2026 Kevin J. Rice
//! The pyo3 extension module `pyrmsky._native_pyo3`.
//!
//! This part holds the exception classes. They have the names, bases, fields and status
//! numbers of `python/pyrmsky/_errors.py`, and a Rust [`Error`] maps to the class that the
//! ctypes layer raises for the same C status. The public functions come in a later part.
#![forbid(unsafe_code)]

use pyo3::exceptions::{PyArithmeticError, PyException, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_sky::Error;

/// C status of an input that is not valid (`RM_SKY_INVALID_INPUT`).
const INVALID_INPUT: i32 = 1;
/// C status of a valid input with no value (`RM_SKY_NO_VALUE`).
const NO_VALUE: i32 = 2;
/// C status of an iteration that did not converge (`RM_SKY_NO_CONVERGENCE`).
const NO_CONVERGENCE: i32 = 3;
/// C status of an error kind that this layer does not know (`RM_SKY_UNKNOWN_ERROR`).
const UNKNOWN_ERROR: i32 = 6;

/// The kind name of a status, as `rm_sky_error_kind_name` gives it.
fn kind_name(code: i32) -> &'static str {
    match code & 255 {
        0 => "ok",
        INVALID_INPUT => "invalid_input",
        NO_VALUE => "no_value",
        NO_CONVERGENCE => "no_convergence",
        4 => "null_pointer",
        5 => "panic",
        UNKNOWN_ERROR => "unknown_error",
        _ => "unknown",
    }
}

/// The C code of `e`: the kind, plus `256 * (k + 1)` when the error names input `k`.
fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => {
            let extra = inputs
                .iter()
                .position(|n| n == name)
                .and_then(|k| i32::try_from(k).ok())
                .map_or(0, |k| 256 * (k + 1));
            INVALID_INPUT + extra
        }
        Error::NoValue { .. } => NO_VALUE,
        Error::NoConvergence { .. } => NO_CONVERGENCE,
        _ => UNKNOWN_ERROR,
    }
}

/// The field name and reason text of `e`.
fn field_and_reason(e: &Error) -> (&'static str, &'static str) {
    match e {
        Error::InvalidInput { name, reason } => (name, reason),
        Error::NoValue { reason } | Error::NoConvergence { reason } => ("", reason),
        _ => ("", ""),
    }
}

/// Makes the class `name` with `bases`, and the status number `status` when it has one.
fn make_class<'py>(
    py: Python<'py>,
    name: &str,
    bases: &Bound<'py, PyTuple>,
    status: Option<i32>,
) -> PyResult<Bound<'py, PyAny>> {
    let body = PyDict::new(py);
    body.set_item("__module__", "pyrmsky._native_pyo3")?;
    if let Some(s) = status {
        body.set_item("status", s)?;
    }
    py.get_type::<PyType>().call1((name, bases, body))
}

/// The class of the module `m` for the C status `code`: `SkyError` when the kind has no class.
fn class_of<'py>(m: &Bound<'py, PyModule>, code: i32) -> PyResult<Bound<'py, PyAny>> {
    let name = match code & 255 {
        INVALID_INPUT => "InvalidInputError",
        NO_VALUE => "NoValueError",
        NO_CONVERGENCE => "NoConvergenceError",
        _ => "SkyError",
    };
    m.getattr(name)
}

/// The Python exception for the Rust error `e` of a call with the argument names `inputs`.
fn to_py_err(m: &Bound<'_, PyModule>, e: &Error, inputs: &[&str]) -> PyResult<PyErr> {
    let code = error_code(e, inputs);
    let (field, reason) = field_and_reason(e);
    let kind = kind_name(code);
    let instance = class_of(m, code)?.call1((format!("{kind}: {field}: {reason}"),))?;
    instance.setattr("code", code)?;
    instance.setattr("kind", code & 255)?;
    instance.setattr("kind_name", kind)?;
    instance.setattr("position", ((code >> 8) - 1).max(-1))?;
    instance.setattr("field", field)?;
    instance.setattr("reason", reason)?;
    Ok(PyErr::from_value(instance))
}

/// Test hook: the class for the C status `code`.
#[pyfunction(pass_module)]
#[pyo3(name = "_class_for_status")]
fn class_for_status<'py>(module: &Bound<'py, PyModule>, code: i32) -> PyResult<Bound<'py, PyAny>> {
    class_of(module, code)
}

/// Test hook: raises the Python exception of a Rust error of C status `kind` (1, 2 or 3).
/// An invalid input names the argument `"latitude"` of the inputs `["jd_utc", "latitude"]`.
#[pyfunction(pass_module)]
#[pyo3(name = "_raise_rust_error")]
fn raise_rust_error(module: &Bound<'_, PyModule>, kind: i32) -> PyResult<()> {
    let e = match kind {
        INVALID_INPUT => Error::InvalidInput {
            name: "latitude",
            reason: "must be finite and in [-pi/2, pi/2]",
        },
        NO_VALUE => Error::NoValue {
            reason: "no finite value",
        },
        NO_CONVERGENCE => Error::NoConvergence {
            reason: "step limit reached",
        },
        _ => return Err(PyValueError::new_err("kind must be 1, 2 or 3")),
    };
    Err(to_py_err(module, &e, &["jd_utc", "latitude"])?)
}

/// The module `pyrmsky._native_pyo3`.
#[pymodule]
#[pyo3(name = "_native_pyo3")]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let sky = make_class(
        py,
        "SkyError",
        &PyTuple::new(py, [py.get_type::<PyException>()])?,
        None,
    )?;
    m.add("SkyError", &sky)?;
    for (name, base, status) in [
        (
            "InvalidInputError",
            py.get_type::<PyValueError>(),
            INVALID_INPUT,
        ),
        ("NoValueError", py.get_type::<PyArithmeticError>(), NO_VALUE),
        (
            "NoConvergenceError",
            py.get_type::<PyArithmeticError>(),
            NO_CONVERGENCE,
        ),
    ] {
        let bases = PyTuple::new(py, [sky.clone(), base.into_any()])?;
        m.add(name, make_class(py, name, &bases, Some(status))?)?;
    }
    m.add_function(wrap_pyfunction!(class_for_status, m)?)?;
    m.add_function(wrap_pyfunction!(raise_rust_error, m)?)?;
    Ok(())
}
