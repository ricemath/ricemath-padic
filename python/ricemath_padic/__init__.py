# Copyright 2026 Kevin J. Rice
"""Exact p-adic arithmetic through the repository C library (Python 3.10+)."""

from ._errors import (
    InvalidInputError,
    Kind,
    NoValueError,
    NullPointerError,
    PadicError,
    PanicError,
    UnknownError,
)
from ._functions import PUBLIC, Padic, RootValuation, Vertex
from ._native import LIB, LibraryNotFoundError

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
globals().update(PUBLIC)
__version__ = LIB.rm_padic_version().decode()
