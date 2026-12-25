//! pyo3 extension module `pyrmathpadic._native_pyo3` over the crate `ricemath-padic`.
//!
//! The exception classes have the names, the bases, the field names and the C status numbers of
//! `python/pyrmathpadic/_errors.py` (the ctypes layer). [`error_status`] maps each Rust error to the C
//! status, and [`status_error`] builds the exception of the class that the ctypes layer raises for
//! that status.
#![forbid(unsafe_code)]

mod keep;
#[macro_use]
mod marshal;
mod arith;
mod convert;
mod expansion;
mod gamma;
mod hensel;
mod logexp;
mod roots;
mod valuation;

use pyo3::exceptions::{PyArithmeticError, PyException, PyOSError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_padic::Error;

/// The frozen result classes and their integer fields, as the ctypes layer defines them.
const RESULTS: [(&str, &[&str]); 3] = [
    ("Padic", &["p", "unit", "val", "prec"]),
    ("Vertex", &["degree", "valuation"]),
    (
        "RootValuation",
        &["numerator", "denominator", "multiplicity"],
    ),
];

/// Add the result classes, `Kind`, `LibraryNotFoundError` and `__version__`.
fn add_types(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let classes = py.import("dataclasses")?;
    let int = py.get_type::<pyo3::types::PyInt>();
    for (name, fields) in RESULTS {
        let fields: Vec<(&str, Bound<'_, PyType>)> =
            fields.iter().map(|f| (*f, int.clone())).collect();
        let options = PyDict::new(py);
        options.set_item("frozen", true)?;
        options.set_item("module", MODULE)?;
        let class = classes.call_method("make_dataclass", (name, fields), Some(&options))?;
        module.add(name, class)?;
    }
    let kind = py.import("enum")?.getattr("IntEnum")?.call1((
        "Kind",
        "INVALID_INPUT NO_VALUE NULL_POINTER PANIC UNKNOWN_ERROR",
    ))?;
    kind.setattr("__module__", MODULE)?;
    module.add("Kind", kind)?;
    let bases = PyTuple::new(py, [py.get_type::<PyOSError>()])?;
    module.add(
        "LibraryNotFoundError",
        make_class(py, "LibraryNotFoundError", &bases)?,
    )?;
    module.add("__version__", ricemath_padic::VERSION)?;
    Ok(())
}

/// The module path that the classes report in `__module__`.
const MODULE: &str = "pyrmathpadic._native_pyo3";
/// The root class, as `PadicError` of the ctypes layer.
const ROOT: &str = "PadicError";
/// Status numbers at or above this value carry an input position (`(status >> 8) - 1`).
const POSITION_BASE: i32 = 1 << 8;
/// Each C status kind (low 8 bits), its class name and its kind name, in status order 1 to 5.
const CLASSES: [(i32, &str, &str); 5] = [
    (1, "InvalidInputError", "invalid_input"),
    (2, "NoValueError", "no_value"),
    (3, "NullPointerError", "null_pointer"),
    (4, "PanicError", "panic"),
    (5, "UnknownError", "unknown_error"),
];
/// The C status of an error variant unknown to this version.
const UNKNOWN_ERROR: i32 = 5;

/// Return the C status of a Rust error: the status that the C library writes for it.
#[must_use]
pub fn error_status(e: &Error) -> i32 {
    match e {
        Error::InvalidInput { .. } => 1,
        Error::NoValue { .. } => 2,
        _ => UNKNOWN_ERROR,
    }
}

/// Return the core field name and reason of a Rust error, as the C detail holds them.
fn error_texts(e: &Error) -> (&'static str, &'static str) {
    match e {
        Error::InvalidInput { name, reason } => (name, reason),
        Error::NoValue { reason } => ("", reason),
        _ => ("", ""),
    }
}

/// Return the class row of a C status, or `None` for a status that is not an error.
fn class_row(status: i32) -> Option<(i32, &'static str, &'static str)> {
    CLASSES
        .iter()
        .copied()
        .find(|(kind, _, _)| *kind == status & 255)
}

/// Make a class with the builtin `type(name, bases, namespace)`.
fn make_class<'py>(
    py: Python<'py>,
    name: &str,
    bases: &Bound<'py, PyTuple>,
) -> PyResult<Bound<'py, PyType>> {
    let namespace = PyDict::new(py);
    namespace.set_item("__module__", MODULE)?;
    namespace.set_item("__qualname__", name)?;
    let class = py.get_type::<PyType>().call1((name, bases, namespace))?;
    Ok(class.cast_into::<PyType>()?)
}

/// Build the exception that the ctypes layer raises for the C status, with its fields.
///
/// # Errors
/// A `PyErr` if the status is not an error status or a Python call fails.
pub fn status_error(
    module: &Bound<'_, PyModule>,
    status: i32,
    name: &str,
    reason: &str,
) -> PyResult<PyErr> {
    let py = module.py();
    let Some((kind, class_name, kind_name)) = class_row(status) else {
        return Err(PyValueError::new_err(format!(
            "status {status} is not an error status"
        )));
    };
    let class = module.getattr(class_name)?;
    let error = class.call1((reason,))?;
    error.setattr("status", status)?;
    error.setattr("kind", kind)?;
    error.setattr("kind_name", kind_name)?;
    error.setattr("name", name)?;
    error.setattr("reason", reason)?;
    if status >= POSITION_BASE {
        error.setattr("position", (status >> 8) - 1)?;
    } else {
        error.setattr("position", py.None())?;
    }
    Ok(PyErr::from_value(error))
}

/// Build the exception of a Rust error: the class that the ctypes layer raises for its C status.
///
/// # Errors
/// A `PyErr` if a Python call fails.
pub fn rust_error(module: &Bound<'_, PyModule>, e: &Error) -> PyResult<PyErr> {
    let (name, reason) = error_texts(e);
    status_error(module, error_status(e), name, reason)
}

/// Return the exception class for a C status.
#[pyfunction]
#[pyo3(pass_module)]
fn class_for_status<'py>(
    module: &Bound<'py, PyModule>,
    status: i32,
) -> PyResult<Bound<'py, PyAny>> {
    match class_row(status) {
        Some((_, class_name, _)) => module.getattr(class_name),
        None => Err(PyValueError::new_err(format!(
            "status {status} is not an error status"
        ))),
    }
}

/// Raise the exception for a C status with the field name and reason.
#[pyfunction]
#[pyo3(pass_module)]
fn raise_status(
    module: &Bound<'_, PyModule>,
    status: i32,
    name: &str,
    reason: &str,
) -> PyResult<()> {
    Err(status_error(module, status, name, reason)?)
}

/// Raise the exception of a sample Rust error of the C status kind 1 or 2 (test hook of the
/// Rust error mapping).
#[pyfunction]
#[pyo3(pass_module)]
fn raise_rust_error(module: &Bound<'_, PyModule>, status: i32) -> PyResult<()> {
    let e = match status {
        1 => Error::InvalidInput {
            name: "p",
            reason: "must be a prime",
        },
        2 => Error::NoValue { reason: "no value" },
        _ => {
            return Err(PyValueError::new_err(format!(
                "status {status} has no Rust error variant"
            )));
        }
    };
    Err(rust_error(module, &e)?)
}

/// The module `pyrmathpadic._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let root = make_class(py, ROOT, &PyTuple::new(py, [py.get_type::<PyException>()])?)?;
    module.add(ROOT, &root)?;
    let status = PyDict::new(py);
    for (kind, class_name, _) in CLASSES {
        let bases = match kind {
            1 => PyTuple::new(py, [root.clone(), py.get_type::<PyValueError>()])?,
            2 => PyTuple::new(py, [root.clone(), py.get_type::<PyArithmeticError>()])?,
            _ => PyTuple::new(py, [root.clone()])?,
        };
        module.add(class_name, make_class(py, class_name, &bases)?)?;
        status.set_item(class_name, kind)?;
    }
    module.add("STATUS", status)?;
    module.add_function(wrap_pyfunction!(class_for_status, module)?)?;
    module.add_function(wrap_pyfunction!(raise_status, module)?)?;
    module.add_function(wrap_pyfunction!(raise_rust_error, module)?)?;
    add_types(module)?;
    arith::register(module)?;
    convert::register(module)?;
    expansion::register(module)?;
    gamma::register(module)?;
    hensel::register(module)?;
    logexp::register(module)?;
    roots::register(module)?;
    valuation::register(module)?;
    Ok(())
}
