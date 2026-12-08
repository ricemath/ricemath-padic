//! Functions of the core module `roots`.
use pyo3::prelude::*;
use ricemath_padic::{Error, Padic, roots};

use crate::marshal::{Fault, fault, padic, raw, raws, run, value, values};

unary!("Return a square root.", sqrt, |x| roots::sqrt(x));

/// Return whether `x` is a square.
#[pyfunction]
#[pyo3(pass_module, signature = (x))]
fn is_square(module: &Bound<'_, PyModule>, x: &Bound<'_, PyAny>) -> PyResult<bool> {
    let raw = raw(x)?;
    run(module, move || {
        let x = value(raw, 1)?;
        roots::is_square(&x).map_err(|e| fault(&e, &["x", "out"]))
    })
}

/// Return the Teichmuller representative of a residue.
#[pyfunction]
#[pyo3(pass_module, signature = (p, a, prec))]
fn teichmuller<'py>(
    module: &Bound<'py, PyModule>,
    p: u64,
    a: u64,
    prec: u32,
) -> PyResult<Bound<'py, PyAny>> {
    let result = run(module, move || {
        roots::teichmuller(p, a, prec).map_err(|e| fault(&e, &["p", "a", "prec", "out"]))
    })?;
    padic(module, &result)
}

/// Return the Hilbert symbol `(a, b)`.
#[pyfunction]
#[pyo3(pass_module, signature = (a, b))]
fn hilbert_symbol(
    module: &Bound<'_, PyModule>,
    a: &Bound<'_, PyAny>,
    b: &Bound<'_, PyAny>,
) -> PyResult<i32> {
    let (a, b) = (raw(a)?, raw(b)?);
    run(module, move || {
        let a = value(a, 1)?;
        let b = value(b, 2)?;
        roots::hilbert_symbol(&a, &b)
            .map(i32::from)
            .map_err(|e| fault(&e, &["a", "b", "out"]))
    })
}

/// Return the square class of `x`.
#[pyfunction]
#[pyo3(pass_module, signature = (x))]
fn square_class(module: &Bound<'_, PyModule>, x: &Bound<'_, PyAny>) -> PyResult<i128> {
    let raw = raw(x)?;
    run(module, move || {
        let x = value(raw, 1)?;
        roots::square_class(&x).map_err(|e| fault(&e, &["x", "out"]))
    })
}

/// Run a core function of a diagonal form of 1 to 8 entries, as the C library does.
fn form<T: Send>(
    module: &Bound<'_, PyModule>,
    diag: &Bound<'_, PyAny>,
    core: fn(&[Padic]) -> Result<T, Error>,
) -> PyResult<T> {
    let raws = raws(diag)?;
    run(module, move || -> Result<T, Fault> {
        let xs = values(&raws, 8, "diag", "must contain 1 to 8 entries")?;
        core(&xs).map_err(|e| fault(&e, &["diag", "diag_len", "out"]))
    })
}

/// Return the discriminant class of the diagonal form.
#[pyfunction]
#[pyo3(pass_module, signature = (diag))]
fn form_discriminant(module: &Bound<'_, PyModule>, diag: &Bound<'_, PyAny>) -> PyResult<i128> {
    form(module, diag, roots::form_discriminant)
}

/// Return the Hasse invariant of the diagonal form.
#[pyfunction]
#[pyo3(pass_module, signature = (diag))]
fn hasse_invariant(module: &Bound<'_, PyModule>, diag: &Bound<'_, PyAny>) -> PyResult<i32> {
    form(module, diag, roots::hasse_invariant).map(i32::from)
}

/// Return whether the diagonal form is isotropic.
#[pyfunction]
#[pyo3(pass_module, signature = (diag))]
fn is_isotropic(module: &Bound<'_, PyModule>, diag: &Bound<'_, PyAny>) -> PyResult<bool> {
    form(module, diag, roots::is_isotropic)
}

/// Add the functions of this module.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(sqrt, module)?)?;
    module.add_function(wrap_pyfunction!(is_square, module)?)?;
    module.add_function(wrap_pyfunction!(teichmuller, module)?)?;
    module.add_function(wrap_pyfunction!(hilbert_symbol, module)?)?;
    module.add_function(wrap_pyfunction!(square_class, module)?)?;
    module.add_function(wrap_pyfunction!(form_discriminant, module)?)?;
    module.add_function(wrap_pyfunction!(hasse_invariant, module)?)?;
    module.add_function(wrap_pyfunction!(is_isotropic, module)?)?;
    Ok(())
}
