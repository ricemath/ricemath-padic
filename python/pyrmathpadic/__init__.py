# Copyright 2026 Kevin J. Rice
"""Exact p-adic arithmetic, roots, logexp, valuations and gamma (Python 3.10+).

The compiled pyo3 module `pyrmathpadic._native_pyo3` is used when it is present (an installed
wheel). Otherwise the ctypes layer over the C library of `capi/` is used. Both give the same
public names, signatures, results and error classes.
"""

from importlib import import_module
from types import ModuleType

_TYPES = "Kind PadicError InvalidInputError NoValueError NullPointerError PanicError UnknownError"
_VALUES = "Padic Vertex RootValuation"
# Names of the pyo3 module that its error layer uses; they are not public names.
_PYO3_HELPERS = {"STATUS", "class_for_status", "raise_status", "raise_rust_error"}


def _compiled() -> ModuleType | None:
    """Return the pyo3 module, or None when it is not present."""
    try:
        return import_module(__name__ + "._native_pyo3")
    except ImportError:
        return None


def _ctypes_exports() -> tuple[dict[str, object], str]:
    """Return the public names of the ctypes layer and the C library version."""
    errors = import_module(__name__ + "._errors")
    functions = import_module(__name__ + "._functions")
    native = import_module(__name__ + "._native")
    exports = {
        **{n: getattr(errors, n) for n in _TYPES.split()},
        **{n: getattr(functions, n) for n in _VALUES.split()},
        "LibraryNotFoundError": native.LibraryNotFoundError,
        **functions.PUBLIC,
    }
    return exports, native.LIB.rm_padic_version().decode()


def _pyo3_exports(module: ModuleType) -> tuple[dict[str, object], str]:
    """Return the public names of the pyo3 module (the same set as the ctypes layer)."""
    names = [n for n in dir(module) if not n.startswith("_") and n not in _PYO3_HELPERS]
    return {n: getattr(module, n) for n in names}, module.__version__


_COMPILED = _compiled()
_EXPORTS, __version__ = _ctypes_exports() if _COMPILED is None else _pyo3_exports(_COMPILED)
__all__: list[str] = []
__all__[:] = sorted(_EXPORTS)
globals().update(_EXPORTS)
