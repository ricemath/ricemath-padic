//! Functions of the core module `logexp`.
use pyo3::prelude::*;
use ricemath_padic::logexp;

use crate::marshal::{fault, padic, raw, run, value};

unary!("Return the Iwasawa logarithm.", log, |x| logexp::log(x));
unary!("Return the exponential.", exp, |x| logexp::exp(x));
unary!("Return the principal unit.", principal_unit, |x| {
    logexp::principal_unit(x)
});

/// Return `x` to the p-adic power `a`.
#[pyfunction]
#[pyo3(pass_module, signature = (x, a))]
fn unit_power<'py>(
    module: &Bound<'py, PyModule>,
    x: &Bound<'py, PyAny>,
    a: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let (x, a) = (raw(x)?, raw(a)?);
    let result = run(module, move || {
        let x = value(x, 1)?;
        let a = value(a, 2)?;
        logexp::unit_power(&x, &a).map_err(|e| fault(&e, &["x", "a", "out"]))
    })?;
    padic(module, &result)
}

/// Define a function of `x` and `n` that returns a `Padic`.
macro_rules! with_n {
    ($doc:literal, $name:ident) => {
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(pass_module, signature = (x, n))]
        fn $name<'py>(
            module: &Bound<'py, PyModule>,
            x: &Bound<'py, PyAny>,
            n: u64,
        ) -> PyResult<Bound<'py, PyAny>> {
            let raw = raw(x)?;
            let result = run(module, move || {
                let x = value(raw, 1)?;
                logexp::$name(&x, n).map_err(|e| fault(&e, &["x", "n", "out"]))
            })?;
            padic(module, &result)
        }
    };
}
with_n!("Return the principal `n`-th root.", principal_root);
with_n!("Return an `n`-th root.", nth_root);

/// Return the number of `n`-th roots of unity in `Q_p`.
#[pyfunction]
#[pyo3(pass_module, signature = (p, n))]
fn nth_root_count(module: &Bound<'_, PyModule>, p: u64, n: u64) -> PyResult<u64> {
    run(module, move || {
        logexp::nth_root_count(p, n).map_err(|e| fault(&e, &["p", "n", "out"]))
    })
}

/// Return whether `x` is an `n`-th power.
#[pyfunction]
#[pyo3(pass_module, signature = (x, n))]
fn is_nth_power(module: &Bound<'_, PyModule>, x: &Bound<'_, PyAny>, n: u64) -> PyResult<bool> {
    let raw = raw(x)?;
    run(module, move || {
        let x = value(raw, 1)?;
        logexp::is_nth_power(&x, n).map_err(|e| fault(&e, &["x", "n", "out"]))
    })
}

/// Add the functions of this module.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(log, module)?)?;
    module.add_function(wrap_pyfunction!(exp, module)?)?;
    module.add_function(wrap_pyfunction!(principal_unit, module)?)?;
    module.add_function(wrap_pyfunction!(unit_power, module)?)?;
    module.add_function(wrap_pyfunction!(principal_root, module)?)?;
    module.add_function(wrap_pyfunction!(nth_root_count, module)?)?;
    module.add_function(wrap_pyfunction!(is_nth_power, module)?)?;
    module.add_function(wrap_pyfunction!(nth_root, module)?)?;
    Ok(())
}
