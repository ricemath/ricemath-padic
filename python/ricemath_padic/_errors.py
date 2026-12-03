# Copyright 2026 Kevin J. Rice
"""Per-call C fault metadata and Python exception classes."""

import ctypes as c
from enum import IntEnum

from ._native import LIB

POSITION_BASE = 1 << 8
Kind = IntEnum("Kind", "INVALID_INPUT NO_VALUE NULL_POINTER PANIC UNKNOWN_ERROR")


class PadicError(Exception):
    """A C failure, including only the numeric fields marked by the detail mask."""

    def __init__(self, status: int, detail: c.Structure) -> None:
        """Copy the detail so subsequent calls cannot change this exception."""
        self.status = status
        self.kind = Kind(status & 255)
        setattr(self, "kind_name", LIB.rm_padic_error_kind_name(status).decode())
        self.name = detail.field.decode()
        self.reason = detail.reason.decode()
        self.position = (status >> 8) - 1 if status >= POSITION_BASE else None
        for bit, name in enumerate(("expected", "found", "index", "expected_value", "found_value")):
            if detail.set & (1 << bit):
                setattr(self, name, getattr(detail, name))
        super().__init__(self.reason)


class InvalidInputError(PadicError, ValueError):
    """An input violates the core contract."""


class NoValueError(PadicError, ArithmeticError):
    """The requested numeric result cannot be represented or determined."""


class NullPointerError(PadicError):
    """A required C pointer is null."""


class PanicError(PadicError):
    """The C boundary contained a panic."""


class UnknownError(PadicError):
    """The C boundary reported an unknown error."""


def check(code: int, detail: c.Structure) -> None:
    """Raise the exception matching a nonzero C status.

    Raises:
        PadicError: The status indicates failure.

    """
    if code:
        classes = (InvalidInputError, NoValueError, NullPointerError, PanicError, UnknownError)
        raise classes[(code & 255) - 1](code, detail)
