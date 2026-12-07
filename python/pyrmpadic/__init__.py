# Copyright 2026 Kevin J. Rice
"""Exact p-adic arithmetic, roots, logexp, valuations and gamma (Python 3.10+)."""

from . import _errors, _functions, _native

_TYPES = "Kind PadicError InvalidInputError NoValueError NullPointerError PanicError UnknownError"
_VALUES = "Padic Vertex RootValuation"
_EXPORTS = {
    **{n: getattr(_errors, n) for n in _TYPES.split()},
    **{n: getattr(_functions, n) for n in _VALUES.split()},
    "LibraryNotFoundError": _native.LibraryNotFoundError,
    **_functions.PUBLIC,
}
__all__: list[str] = []
__all__[:] = sorted(_EXPORTS)
globals().update(_EXPORTS)
__version__ = _native.LIB.rm_padic_version().decode()
