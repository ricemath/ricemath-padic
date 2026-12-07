//! Functions of the core module `convert`.
use pyo3::prelude::*;
use ricemath_padic::convert;

use crate::marshal::{fault, padic, run};

/// Convert a signed 128-bit integer at relative precision `prec`.
#[pyfunction]
#[pyo3(pass_module, signature = (p, n, prec))]
fn from_integer<'py>(
    module: &Bound<'py, PyModule>,
    p: u64,
    n: i128,
    prec: u32,
) -> PyResult<Bound<'py, PyAny>> {
    let result = run(module, move || {
        convert::from_integer(p, n, prec).map_err(|e| fault(&e, &["p", "n", "prec", "out"]))
    })?;
    padic(module, &result)
}

/// Convert a signed 128-bit fraction at relative precision `prec`.
#[pyfunction]
#[pyo3(pass_module, signature = (p, num, den, prec))]
fn from_rational<'py>(
    module: &Bound<'py, PyModule>,
    p: u64,
    num: i128,
    den: i128,
    prec: u32,
) -> PyResult<Bound<'py, PyAny>> {
    let result = run(module, move || {
        convert::from_rational(p, num, den, prec)
            .map_err(|e| fault(&e, &["p", "num", "den", "prec", "out"]))
    })?;
    padic(module, &result)
}

/// Add the functions of this module.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(from_integer, module)?)?;
    module.add_function(wrap_pyfunction!(from_rational, module)?)?;
    Ok(())
}
