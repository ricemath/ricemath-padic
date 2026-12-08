//! Functions of the core module `expansion`.
use pyo3::prelude::*;
use ricemath_padic::{Error, Padic, expansion};

use crate::marshal::{
    capacity, fault, fill, ints, padic, padics, raw, raws, run, unsigned, value, values,
};

/// Write all known unit digits, lowest first, to `out`; return their count.
#[pyfunction]
#[pyo3(pass_module, signature = (x, out))]
fn digits(
    module: &Bound<'_, PyModule>,
    x: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    let (raw, size) = (raw(x)?, capacity(out)?.min(62));
    let found = run(module, move || {
        let x = value(raw, 1)?;
        let mut buffer = vec![0; size];
        let n = expansion::digits(&x, &mut buffer)
            .map_err(|e| fault(&e, &["x", "out", "out_len", "count"]))?;
        buffer.truncate(n);
        Ok(buffer)
    })?;
    fill(out, ints(module.py(), &found)?)
}

/// Construct a value from lowest-first digits.
#[pyfunction]
#[pyo3(pass_module, signature = (p, val, digits))]
fn from_digits<'py>(
    module: &Bound<'py, PyModule>,
    p: u64,
    val: i32,
    digits: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let digits = unsigned(digits)?;
    let result = run(module, move || {
        expansion::from_digits(p, val, &digits)
            .map_err(|e| fault(&e, &["p", "val", "digits", "digits_len", "out"]))
    })?;
    padic(module, &result)
}

/// Reconstruct a bounded rational as a numerator and denominator.
#[pyfunction]
#[pyo3(pass_module, signature = (x))]
fn to_rational(module: &Bound<'_, PyModule>, x: &Bound<'_, PyAny>) -> PyResult<(i128, i128)> {
    let raw = raw(x)?;
    run(module, move || {
        let x = value(raw, 1)?;
        expansion::to_rational(&x).map_err(|e| fault(&e, &["x", "out_num", "out_den"]))
    })
}

/// The signature of a Mahler transform of the core.
type Transform = fn(&[Padic], &mut [Padic]) -> Result<usize, Error>;

/// Run a Mahler transform of at most 64 values, as the C library does.
fn mahler(
    module: &Bound<'_, PyModule>,
    input: &'static str,
    xs: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
    transform: Transform,
) -> PyResult<usize> {
    let (raws, size) = (raws(xs)?, capacity(out)?.min(64));
    let found = run(module, move || {
        let inputs = &[input, "len", "out", "out_len", "count"];
        let xs = values(&raws, 64, input, "must hold 1 to 64 values")?;
        let zero = Padic::zero(2, 0).map_err(|e| fault(&e, inputs))?;
        let mut buffer = vec![zero; size];
        let n = transform(&xs, &mut buffer).map_err(|e| fault(&e, inputs))?;
        buffer.truncate(n);
        Ok(buffer)
    })?;
    fill(out, padics(module, &found)?)
}

/// Write the Mahler coefficients of at most 64 values to `out`; return their count.
#[pyfunction]
#[pyo3(pass_module, signature = (values, out))]
fn mahler_coefficients(
    module: &Bound<'_, PyModule>,
    values: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    mahler(
        module,
        "values",
        values,
        out,
        expansion::mahler_coefficients,
    )
}

/// Write the Mahler values of at most 64 coefficients to `out`; return their count.
#[pyfunction]
#[pyo3(pass_module, signature = (coeffs, out))]
fn mahler_values(
    module: &Bound<'_, PyModule>,
    coeffs: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    mahler(module, "coeffs", coeffs, out, expansion::mahler_values)
}

/// Add the functions of this module.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(digits, module)?)?;
    module.add_function(wrap_pyfunction!(from_digits, module)?)?;
    module.add_function(wrap_pyfunction!(to_rational, module)?)?;
    module.add_function(wrap_pyfunction!(mahler_coefficients, module)?)?;
    module.add_function(wrap_pyfunction!(mahler_values, module)?)?;
    Ok(())
}
