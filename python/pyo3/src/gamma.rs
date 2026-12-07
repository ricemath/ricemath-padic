//! Functions of the core module `gamma`.
use pyo3::prelude::*;
use ricemath_padic::gamma;

use crate::marshal::{fault, padic, run};

unary!("Return Morita's gamma.", morita_gamma, |x| gamma::morita_gamma(x));

/// Return the unit part of `n!`.
#[pyfunction]
#[pyo3(pass_module, signature = (p, n, prec))]
fn factorial_unit<'py>(
    module: &Bound<'py, PyModule>,
    p: u64,
    n: u64,
    prec: u32,
) -> PyResult<Bound<'py, PyAny>> {
    let result = run(module, move || {
        gamma::factorial_unit(p, n, prec).map_err(|e| fault(&e, &["p", "n", "prec", "out"]))
    })?;
    padic(module, &result)
}

/// Return `n!` as a p-adic value.
#[pyfunction]
#[pyo3(pass_module, signature = (p, n, prec))]
fn factorial_padic<'py>(
    module: &Bound<'py, PyModule>,
    p: u64,
    n: u64,
    prec: u32,
) -> PyResult<Bound<'py, PyAny>> {
    let result = run(module, move || {
        gamma::factorial_padic(p, n, prec).map_err(|e| fault(&e, &["p", "n", "prec", "out"]))
    })?;
    padic(module, &result)
}

/// Return the binomial coefficient `C(n, k)` as a p-adic value.
#[pyfunction]
#[pyo3(pass_module, signature = (p, n, k, prec))]
fn binomial_padic<'py>(
    module: &Bound<'py, PyModule>,
    p: u64,
    n: u64,
    k: u64,
    prec: u32,
) -> PyResult<Bound<'py, PyAny>> {
    let result = run(module, move || {
        gamma::binomial_padic(p, n, k, prec)
            .map_err(|e| fault(&e, &["p", "n", "k", "prec", "out"]))
    })?;
    padic(module, &result)
}

/// Add the functions of this module.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(morita_gamma, module)?)?;
    module.add_function(wrap_pyfunction!(factorial_unit, module)?)?;
    module.add_function(wrap_pyfunction!(factorial_padic, module)?)?;
    module.add_function(wrap_pyfunction!(binomial_padic, module)?)?;
    Ok(())
}
