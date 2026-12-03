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
    *list(PUBLIC),
]
globals().update(PUBLIC)
__version__ = LIB.rm_padic_version().decode()
