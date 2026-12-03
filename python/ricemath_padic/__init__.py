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
__all__ = [
    "InvalidInputError",
    "Kind",
    "LibraryNotFoundError",
    "NoValueError",
    "NullPointerError",
    "Padic",
    "PadicError",
    "PanicError",
    "RootValuation",
    "UnknownError",
    "Vertex",
    "add",
    "digits",
    "div",
    "from_digits",
    "from_integer",
    "from_rational",
    "hensel_lift",
    "hensel_lift_general",
    "inverse",
    "mahler_coefficients",
    "mahler_values",
    "mul",
    "neg",
    "newton_polygon",
    "pow",
    "root_valuations",
    "roots_in_zp",
    "roots_mod_p",
    "simple_roots",
    "sub",
    "to_rational",
]
globals().update(_EXPORTS)
__version__ = _native.LIB.rm_padic_version().decode()


def __getattr__(name: str) -> object:
    """Resolve the table-generated public API."""
    return _EXPORTS[name]
