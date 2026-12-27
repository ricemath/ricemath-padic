# Copyright 2026 Kevin J. Rice
"""Per-call C fault metadata and Python exception classes."""

import ctypes as c
from enum import IntEnum

from ._native import LIB

POSITION_BASE = 1 << 8


class Kind(IntEnum):
    """The kind of a C failure; the value is the low byte of the status."""

    INVALID_INPUT = 1
    NO_VALUE = 2
    NULL_POINTER = 3
    PANIC = 4
    UNKNOWN_ERROR = 5


class PadicError(Exception):
    """A C failure, including only the numeric fields marked by the detail mask."""

    status: int
    kind: Kind
    kind_name: str
    name: str
    reason: str
    position: int | None

    def __init__(self, status: int, detail: c.Structure) -> None:
        """Copy the detail so subsequent calls cannot change this exception."""
        self.status = status
        self.kind = Kind(status & 255)
        self.kind_name: str = LIB.rm_padic_error_kind_name(status).decode()
        self.name: str = detail.field.decode()
        self.reason: str = detail.reason.decode()
        self.position: int | None = (status >> 8) - 1 if status >= POSITION_BASE else None
        for bit, name in enumerate(("expected", "found", "index", "expected_value", "found_value")):
            if detail.set & (1 << bit):
                setattr(self, name, getattr(detail, name))
        super().__init__(self.reason)


class InvalidInputError(PadicError, ValueError):
    """A C failure with kind INVALID_INPUT."""


class NoValueError(PadicError, ArithmeticError):
    """A C failure with kind NO_VALUE."""


class NullPointerError(PadicError):
    """A C failure with kind NULL_POINTER."""


class PanicError(PadicError):
    """A C failure with kind PANIC."""


class UnknownError(PadicError):
    """A C failure with kind UNKNOWN_ERROR."""


def check(code: int, detail: c.Structure) -> None:
    """Raise the exception matching a nonzero C status.

    Raises:
        PadicError: The status indicates failure.

    """
    if code:
        classes = {
            Kind.INVALID_INPUT: InvalidInputError,
            Kind.NO_VALUE: NoValueError,
            Kind.NULL_POINTER: NullPointerError,
            Kind.PANIC: PanicError,
            Kind.UNKNOWN_ERROR: UnknownError,
        }
        raise classes[Kind(code & 255)](code, detail)
