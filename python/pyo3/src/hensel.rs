//! Functions of the core module `hensel`.
use pyo3::prelude::*;
use ricemath_padic::{Padic, hensel};

use crate::marshal::{capacity, fault, fill, ints, padic, padics, records, run, signed};

/// Write the polynomial roots modulo `p`, in ascending order, to `out`; return their count.
#[pyfunction]
#[pyo3(pass_module, signature = (p, coeffs, out))]
fn roots_mod_p(
    module: &Bound<'_, PyModule>,
    p: u64,
    coeffs: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    let (coeffs, size) = (signed(coeffs)?, capacity(out)?.min(32));
    let found = run(module, move || {
        let mut buffer = vec![0; size];
        let n = hensel::roots_mod_p(p, &coeffs, &mut buffer).map_err(|e| {
            fault(
                &e,
                &["p", "coeffs", "coeffs_len", "out", "out_len", "count"],
            )
        })?;
        buffer.truncate(n);
        Ok(buffer)
    })?;
    fill(out, ints(module.py(), &found)?)
}

/// Lift one simple polynomial root to the requested absolute precision.
#[pyfunction]
#[pyo3(pass_module, signature = (p, coeffs, a0, prec))]
fn hensel_lift<'py>(
    module: &Bound<'py, PyModule>,
    p: u64,
    coeffs: &Bound<'py, PyAny>,
    a0: u64,
    prec: u32,
) -> PyResult<Bound<'py, PyAny>> {
    let coeffs = signed(coeffs)?;
    let result = run(module, move || {
        hensel::hensel_lift(p, &coeffs, a0, prec)
            .map_err(|e| fault(&e, &["p", "coeffs", "coeffs_len", "a0", "prec", "out"]))
    })?;
    padic(module, &result)
}

/// Lift a root that satisfies the general Hensel condition.
#[pyfunction]
#[pyo3(pass_module, signature = (p, coeffs, a0, k, prec))]
fn hensel_lift_general<'py>(
    module: &Bound<'py, PyModule>,
    p: u64,
    coeffs: &Bound<'py, PyAny>,
    a0: u64,
    k: u32,
    prec: u32,
) -> PyResult<Bound<'py, PyAny>> {
    let coeffs = signed(coeffs)?;
    let result = run(module, move || {
        hensel::hensel_lift_general(p, &coeffs, a0, k, prec)
            .map_err(|e| fault(&e, &["p", "coeffs", "coeffs_len", "a0", "k", "prec", "out"]))
    })?;
    padic(module, &result)
}

/// The signature of a core function that writes p-adic roots.
type Roots = fn(u64, &[i64], u32, &mut [Padic]) -> Result<usize, ricemath_padic::Error>;

/// Run a core function that writes at most `limit` p-adic roots, as the C library does.
fn roots(
    module: &Bound<'_, PyModule>,
    (p, coeffs, prec): (u64, &Bound<'_, PyAny>, u32),
    out: &Bound<'_, PyAny>,
    limit: usize,
    core: Roots,
) -> PyResult<usize> {
    let (coeffs, size) = (signed(coeffs)?, capacity(out)?.min(limit));
    let found = run(module, move || {
        let inputs = &[
            "p",
            "coeffs",
            "coeffs_len",
            "prec",
            "out",
            "out_len",
            "count",
        ];
        let zero = Padic::zero(2, 0).map_err(|e| fault(&e, inputs))?;
        let mut buffer = vec![zero; size];
        let n = core(p, &coeffs, prec, &mut buffer).map_err(|e| fault(&e, inputs))?;
        buffer.truncate(n);
        Ok(buffer)
    })?;
    fill(out, padics(module, &found)?)
}

/// Write the lifts of all simple roots, in residue order, to `out`; return their count.
#[pyfunction]
#[pyo3(pass_module, signature = (p, coeffs, prec, out))]
fn simple_roots(
    module: &Bound<'_, PyModule>,
    p: u64,
    coeffs: &Bound<'_, PyAny>,
    prec: u32,
    out: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    roots(module, (p, coeffs, prec), out, 32, hensel::simple_roots)
}

/// Write the roots in `Z_p` to `out`; return their count.
#[pyfunction]
#[pyo3(pass_module, signature = (p, coeffs, prec, out))]
fn roots_in_zp(
    module: &Bound<'_, PyModule>,
    p: u64,
    coeffs: &Bound<'_, PyAny>,
    prec: u32,
    out: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    roots(module, (p, coeffs, prec), out, 33, hensel::roots_in_zp)
}

/// Write the vertices of the Newton polygon to `out`; return their count.
#[pyfunction]
#[pyo3(pass_module, signature = (p, coeffs, out))]
fn newton_polygon(
    module: &Bound<'_, PyModule>,
    p: u64,
    coeffs: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    let (coeffs, size) = (signed(coeffs)?, capacity(out)?.min(33));
    let found = run(module, move || {
        let mut buffer = vec![(0, 0); size];
        let n = hensel::newton_polygon(p, &coeffs, &mut buffer).map_err(|e| {
            fault(
                &e,
                &["p", "coeffs", "coeffs_len", "out", "out_len", "count"],
            )
        })?;
        buffer.truncate(n);
        Ok(buffer)
    })?;
    fill(out, records(module, "Vertex", &found)?)
}

/// Write the root valuations with their multiplicities to `out`; return their count.
#[pyfunction]
#[pyo3(pass_module, signature = (p, coeffs, out))]
fn root_valuations(
    module: &Bound<'_, PyModule>,
    p: u64,
    coeffs: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    let (coeffs, size) = (signed(coeffs)?, capacity(out)?.min(33));
    let found = run(module, move || {
        let mut buffer = vec![(0, 0, 0); size];
        let n = hensel::root_valuations(p, &coeffs, &mut buffer).map_err(|e| {
            fault(
                &e,
                &["p", "coeffs", "coeffs_len", "out", "out_len", "count"],
            )
        })?;
        buffer.truncate(n);
        Ok(buffer)
    })?;
    fill(out, records(module, "RootValuation", &found)?)
}

/// Add the functions of this module.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(roots_mod_p, module)?)?;
    module.add_function(wrap_pyfunction!(hensel_lift, module)?)?;
    module.add_function(wrap_pyfunction!(hensel_lift_general, module)?)?;
    module.add_function(wrap_pyfunction!(simple_roots, module)?)?;
    module.add_function(wrap_pyfunction!(roots_in_zp, module)?)?;
    module.add_function(wrap_pyfunction!(newton_polygon, module)?)?;
    module.add_function(wrap_pyfunction!(root_valuations, module)?)?;
    Ok(())
}
