# Copyright 2026 Kevin J. Rice
"""Exact p-adic arithmetic through the repository C library (Python 3.10+)."""

from . import _errors, _functions, _native

_TYPES = "Kind PadicError InvalidInputError NoValueError NullPointerError PanicError UnknownError"
_VALUES = "Padic Vertex RootValuation"
_EXPORTS = {
    **{n: getattr(_errors, n) for n in _TYPES.split()},
    **{n: getattr(_functions, n) for n in _VALUES.split()},
    "LibraryNotFoundError": _native.LibraryNotFoundError,
    **_functions.PUBLIC,
}
__all__ = [*_EXPORTS]
globals().update(_EXPORTS)
__version__ = _native.LIB.rm_padic_version().decode()


def __getattr__(name: str) -> object:
    """Resolve the table-generated public API."""
    return _EXPORTS[name]
