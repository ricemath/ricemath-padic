//! Functions of the core module `arith`.
use pyo3::prelude::*;
use ricemath_padic::arith;

use crate::marshal::{fault, padic, raw, run, value};

binary!("Return the sum.", add, arith::add);
binary!("Return the difference.", sub, arith::sub);
binary!("Return the product.", mul, arith::mul);
binary!("Return the quotient.", div, arith::div);
unary!("Return the additive inverse.", neg, |x| Ok::<
    _,
    ricemath_padic::Error,
>(arith::neg(x)));
unary!("Return the inverse.", inverse, |x| arith::inverse(x));

/// Raise a value to an integer power.
#[pyfunction]
#[pyo3(pass_module, signature = (x, e))]
fn pow<'py>(
    module: &Bound<'py, PyModule>,
    x: &Bound<'py, PyAny>,
    e: i64,
) -> PyResult<Bound<'py, PyAny>> {
    let raw = raw(x)?;
    let result = run(module, move || {
        let x = value(raw, 1)?;
        arith::pow(&x, e).map_err(|f| fault(&f, &["x", "e", "out"]))
    })?;
    padic(module, &result)
}

/// Add the functions of this module.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(add, module)?)?;
    module.add_function(wrap_pyfunction!(sub, module)?)?;
    module.add_function(wrap_pyfunction!(mul, module)?)?;
    module.add_function(wrap_pyfunction!(div, module)?)?;
    module.add_function(wrap_pyfunction!(neg, module)?)?;
    module.add_function(wrap_pyfunction!(inverse, module)?)?;
    module.add_function(wrap_pyfunction!(pow, module)?)?;
    Ok(())
}
