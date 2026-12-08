//! Conversions between Python values and core values, and the C status of each failure.
//!
//! The rules are those of the ctypes layer (`python/pyrmathpadic/_functions.py`) over the C library
//! (`capi/src/lib.rs`): the same status numbers, the same input positions and the same output
//! capacities, so both layers raise the same error class with the same status.
use pyo3::buffer::PyBuffer;
use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use pyo3::types::{PyList, PySlice, PyType};
use ricemath_padic::{Error, Padic};

use crate::status_error;

/// A failure with its C status, field name and reason, as the C library reports it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Fault {
    /// C status: kind plus 256 times the one-based argument position.
    code: i32,
    /// Core field name.
    name: &'static str,
    /// Reason.
    reason: &'static str,
}

/// The raw fields of a `Padic` input: prime, unit, valuation, precision.
pub(crate) type Raw = (u64, u64, i32, u32);

/// Return the fault of a core error, with the position of its field in the C argument list.
pub(crate) fn fault(e: &Error, inputs: &[&str]) -> Fault {
    match e {
        Error::InvalidInput { name, reason } => Fault {
            code: 1 + inputs
                .iter()
                .zip(1_i32..)
                .find(|(s, _)| **s == *name)
                .map_or(0, |(_, k)| 256 * k),
            name,
            reason,
        },
        Error::NoValue { reason } => Fault {
            code: 2,
            name: "",
            reason,
        },
        _ => Fault {
            code: 5,
            name: "",
            reason: "",
        },
    }
}

/// Return the fault of an invalid input at a one-based C argument position.
pub(crate) fn invalid(name: &'static str, reason: &'static str, position: i32) -> Fault {
    Fault {
        code: 1 + 256 * position,
        name,
        reason,
    }
}

/// Build a core value from raw fields; a failure is an invalid input at `position`.
pub(crate) fn value(raw: Raw, position: i32) -> Result<Padic, Fault> {
    let (p, unit, val, prec) = raw;
    Padic::new(p, val, unit, prec).map_err(|e| {
        let found = fault(&e, &[]);
        invalid(found.name, found.reason, position)
    })
}

/// Build core values from raw fields: at most `limit` of them, each failure at position 1.
pub(crate) fn values(
    raws: &[Raw],
    limit: usize,
    name: &'static str,
    reason: &'static str,
) -> Result<Vec<Padic>, Fault> {
    if raws.len() > limit {
        return Err(invalid(name, reason, 1));
    }
    raws.iter().map(|r| value(*r, 1)).collect()
}

/// Run pure math with the GIL released; map a fault to the exception of its C status.
pub(crate) fn run<T: Send>(
    module: &Bound<'_, PyModule>,
    f: impl FnOnce() -> Result<T, Fault> + Send,
) -> PyResult<T> {
    module
        .py()
        .detach(f)
        .map_err(|x| match status_error(module, x.code, x.name, x.reason) {
            Ok(e) | Err(e) => e,
        })
}

/// Read the fields of a `Padic` input (a dataclass instance with `p, unit, val, prec`).
pub(crate) fn raw(x: &Bound<'_, PyAny>) -> PyResult<Raw> {
    let classes = x.py().import("dataclasses")?;
    if x.is_instance_of::<PyType>() || !classes.call_method1("is_dataclass", (x,))?.is_truthy()? {
        return Err(PyTypeError::new_err("expected a Padic value"));
    }
    classes.call_method1("astuple", (x,))?.extract()
}

/// Read a sized sequence of `Padic` inputs.
pub(crate) fn raws(xs: &Bound<'_, PyAny>) -> PyResult<Vec<Raw>> {
    xs.len()?;
    xs.try_iter()?.map(|x| raw(&x?)).collect()
}

/// Read a slice input of integers: through the buffer protocol when its item type matches,
/// otherwise item by item as the ctypes layer does.
macro_rules! integers {
    ($name:ident, $t:ty) => {
        /// Read a slice input of integers of this type.
        pub(crate) fn $name(xs: &Bound<'_, PyAny>) -> PyResult<Vec<$t>> {
            if let Ok(buffer) = PyBuffer::<$t>::get(xs) {
                return buffer.to_vec(xs.py());
            }
            xs.len()?;
            xs.try_iter()?.map(|x| x?.extract::<$t>()).collect()
        }
    };
}
integers!(signed, i64);
integers!(unsigned, u64);

/// Return the capacity of an output list: its length.
pub(crate) fn capacity(out: &Bound<'_, PyAny>) -> PyResult<usize> {
    out.len()
}

/// Write results to the start of an output list and return their count.
pub(crate) fn fill<'py>(out: &Bound<'py, PyAny>, items: Vec<Bound<'py, PyAny>>) -> PyResult<usize> {
    let count = items.len();
    let stop = isize::try_from(count)?;
    out.set_item(
        PySlice::new(out.py(), 0, stop, 1),
        PyList::new(out.py(), items)?,
    )?;
    Ok(count)
}

/// Build Python integers from unsigned results.
pub(crate) fn ints<'py>(py: Python<'py>, xs: &[u64]) -> PyResult<Vec<Bound<'py, PyAny>>> {
    xs.iter()
        .map(|x| Ok(x.into_pyobject(py)?.into_any()))
        .collect()
}

/// Build results of a result class of the module (`Vertex` or `RootValuation`).
pub(crate) fn records<'py, T: pyo3::call::PyCallArgs<'py> + Copy>(
    module: &Bound<'py, PyModule>,
    class: &str,
    xs: &[T],
) -> PyResult<Vec<Bound<'py, PyAny>>> {
    let class = module.getattr(class)?;
    xs.iter().map(|x| class.call1(*x)).collect()
}

/// Build the `Padic` result of the module from a core value.
pub(crate) fn padic<'py>(module: &Bound<'py, PyModule>, x: &Padic) -> PyResult<Bound<'py, PyAny>> {
    module
        .getattr("Padic")?
        .call1((x.prime(), x.unit(), x.valuation(), x.precision()))
}

/// Build the `Padic` results of the module from core values.
pub(crate) fn padics<'py>(
    module: &Bound<'py, PyModule>,
    xs: &[Padic],
) -> PyResult<Vec<Bound<'py, PyAny>>> {
    xs.iter().map(|x| padic(module, x)).collect()
}

/// Define a function of one `Padic` argument `x` that returns a `Padic`.
macro_rules! unary {
    ($doc:literal, $name:ident, |$x:ident| $core:expr) => {
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(pass_module, signature = (x))]
        fn $name<'py>(
            module: &Bound<'py, PyModule>,
            x: &Bound<'py, PyAny>,
        ) -> PyResult<Bound<'py, PyAny>> {
            let raw = $crate::marshal::raw(x)?;
            let result = $crate::marshal::run(module, move || {
                let value = $crate::marshal::value(raw, 1)?;
                let $x = &value;
                ($core).map_err(|e| $crate::marshal::fault(&e, &["x", "out"]))
            })?;
            $crate::marshal::padic(module, &result)
        }
    };
}

/// Define a function of two `Padic` arguments `a, b` that returns a `Padic`.
macro_rules! binary {
    ($doc:literal, $name:ident, $core:path) => {
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(pass_module, signature = (a, b))]
        fn $name<'py>(
            module: &Bound<'py, PyModule>,
            a: &Bound<'py, PyAny>,
            b: &Bound<'py, PyAny>,
        ) -> PyResult<Bound<'py, PyAny>> {
            let (a, b) = ($crate::marshal::raw(a)?, $crate::marshal::raw(b)?);
            let result = $crate::marshal::run(module, move || {
                let a = $crate::marshal::value(a, 1)?;
                let b = $crate::marshal::value(b, 2)?;
                $core(&a, &b).map_err(|e| $crate::marshal::fault(&e, &["a", "b", "out"]))
            })?;
            $crate::marshal::padic(module, &result)
        }
    };
}
