# Copyright 2026 Kevin J. Rice
"""The pyo3 exception classes match the ctypes layer (python/pyrmpadic/_errors.py).

The gate builds python/pyo3 and names the built library in RICEMATH_PADIC_PYO3.
"""

import importlib
import importlib.util
import os
import sys
from types import ModuleType

import pyrmpadic
import pytest
from pyrmpadic import _errors
from pyrmpadic._native import Detail

NAMES = ("InvalidInputError", "NoValueError", "NullPointerError", "PanicError", "UnknownError")
FIELDS = {"status", "kind", "kind_name", "name", "reason", "position"}


def expect(condition: object, detail: object = None) -> None:
    """Fail the test when the condition is false.

    Raises:
        AssertionError: The condition is false.

    """
    if not condition:
        raise AssertionError(detail)


def load() -> ModuleType:
    """Load the built pyo3 library as pyrmpadic._native_pyo3, then import it by name."""
    name = "pyrmpadic._native_pyo3"
    if name not in sys.modules:
        spec = importlib.util.spec_from_file_location(name, os.environ["RICEMATH_PADIC_PYO3"])
        expect(spec is not None and spec.loader is not None, name)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        sys.modules[name] = module
        pyrmpadic._native_pyo3 = module  # noqa: SLF001
    return importlib.import_module(name)


NATIVE = load()


def ctypes_error(status: int) -> Exception:
    """Return the exception that the ctypes layer raises for the status."""
    detail = Detail()
    detail.field = b"p"
    detail.reason = b"why"
    with pytest.raises(_errors.PadicError) as caught:
        _errors.check(status, detail)
    return caught.value


def pyo3_error(status: int) -> Exception:
    """Return the exception that the pyo3 module raises for the status."""
    with pytest.raises(NATIVE.PadicError) as caught:
        NATIVE.raise_status(status, "p", "why")
    return caught.value


def mro_names(cls: type) -> list[str]:
    """Return the names of the class and of all its bases, in method resolution order."""
    return [base.__name__ for base in cls.__mro__]


def test_import() -> None:
    """The module imports under its package name."""
    expect(NATIVE.__name__ == "pyrmpadic._native_pyo3", NATIVE.__name__)
    expect(importlib.import_module("pyrmpadic._native_pyo3") is NATIVE)


@pytest.mark.parametrize("name", ["PadicError", *NAMES])
def test_class_name_and_bases(name: str) -> None:
    """Each class has the name and the bases of the ctypes class."""
    pyo3_class = getattr(NATIVE, name)
    ctypes_class = getattr(_errors, name)
    expect(pyo3_class.__name__ == ctypes_class.__name__ == name)
    bases = [base.__name__ for base in ctypes_class.__bases__]
    expect([base.__name__ for base in pyo3_class.__bases__] == bases, bases)
    expect(mro_names(pyo3_class) == mro_names(ctypes_class), mro_names(pyo3_class))
    expect(issubclass(pyo3_class, NATIVE.PadicError))


@pytest.mark.parametrize("status", [1, 2, 3, 4, 5, 1 + (1 << 8), 2 + (3 << 8)])
def test_status_fields_and_class(status: int) -> None:
    """For each C status both layers raise the same class with the same fields and values."""
    ctypes_exc = ctypes_error(status)
    pyo3_exc = pyo3_error(status)
    expect(mro_names(type(pyo3_exc)) == mro_names(type(ctypes_exc)), type(pyo3_exc))
    expect(type(pyo3_exc) is NATIVE.class_for_status(status))
    expect(NATIVE.STATUS[type(pyo3_exc).__name__] == status & 255)
    expect(set(vars(pyo3_exc)) == set(vars(ctypes_exc)) == FIELDS, vars(pyo3_exc))
    for field in sorted(FIELDS):
        expect(getattr(pyo3_exc, field) == getattr(ctypes_exc, field), field)
    expect(str(pyo3_exc) == str(ctypes_exc))


def test_status_numbers() -> None:
    """The status numbers of the classes are those of the ctypes mapping."""
    expect(dict(zip(NAMES, range(1, 6), strict=True)) == NATIVE.STATUS, NATIVE.STATUS)


@pytest.mark.parametrize(("status", "name"), [(1, "InvalidInputError"), (2, "NoValueError")])
def test_rust_error_mapping(status: int, name: str) -> None:
    """A Rust error raises the class that the ctypes layer raises for its C status."""
    with pytest.raises(NATIVE.PadicError) as caught:
        NATIVE.raise_rust_error(status)
    expect(type(caught.value).__name__ == name == type(ctypes_error(status)).__name__)
    expect(caught.value.status == status)


@pytest.mark.parametrize("status", [0, 6, 255])
def test_not_an_error_status(status: int) -> None:
    """A status that is not an error status has no class."""
    with pytest.raises(ValueError, match="not an error status"):
        NATIVE.class_for_status(status)
