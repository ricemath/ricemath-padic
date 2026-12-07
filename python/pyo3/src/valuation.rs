//! Functions of the core module `valuation`.
use pyo3::prelude::*;
use ricemath_padic::valuation as core;

use crate::marshal::{fault, run};

/// Return the exponent of `p` in `n`.
#[pyfunction]
#[pyo3(pass_module, signature = (p, n))]
fn valuation(module: &Bound<'_, PyModule>, p: u64, n: i128) -> PyResult<u32> {
    run(module, move || {
        core::valuation(p, n).map_err(|e| fault(&e, &["p", "n", "out"]))
    })
}

/// Return the exponent of `p` in `num / den`.
#[pyfunction]
#[pyo3(pass_module, signature = (p, num, den))]
fn rational_valuation(module: &Bound<'_, PyModule>, p: u64, num: i128, den: i128) -> PyResult<i32> {
    run(module, move || {
        core::rational_valuation(p, num, den).map_err(|e| fault(&e, &["p", "num", "den", "out"]))
    })
}

/// Return the exponent of `p` in `n!`.
#[pyfunction]
#[pyo3(pass_module, signature = (p, n))]
fn factorial_valuation(module: &Bound<'_, PyModule>, p: u64, n: u64) -> PyResult<u64> {
    run(module, move || {
        core::factorial_valuation(p, n).map_err(|e| fault(&e, &["p", "n", "out"]))
    })
}

/// Return the exponent of `p` in the binomial coefficient `C(n, k)`.
#[pyfunction]
#[pyo3(pass_module, signature = (p, n, k))]
fn binomial_valuation(module: &Bound<'_, PyModule>, p: u64, n: u64, k: u64) -> PyResult<u64> {
    run(module, move || {
        core::binomial_valuation(p, n, k).map_err(|e| fault(&e, &["p", "n", "k", "out"]))
    })
}

/// Return the exact absolute value as a numerator and denominator.
#[pyfunction]
#[pyo3(pass_module, signature = (p, num, den))]
fn padic_abs(
    module: &Bound<'_, PyModule>,
    p: u64,
    num: i128,
    den: i128,
) -> PyResult<(u128, u128)> {
    run(module, move || {
        core::padic_abs(p, num, den)
            .map_err(|e| fault(&e, &["p", "num", "den", "out_num", "out_den"]))
    })
}

/// Add the functions of this module.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(valuation, module)?)?;
    module.add_function(wrap_pyfunction!(rational_valuation, module)?)?;
    module.add_function(wrap_pyfunction!(factorial_valuation, module)?)?;
    module.add_function(wrap_pyfunction!(binomial_valuation, module)?)?;
    module.add_function(wrap_pyfunction!(padic_abs, module)?)?;
    Ok(())
}
