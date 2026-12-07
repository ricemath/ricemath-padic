# Copyright 2026 Kevin J. Rice
"""The pyo3 exception classes match the ctypes layer (python/pyrmpadic/_errors.py).

The gate builds python/pyo3 and names the built library in RICEMATH_PADIC_PYO3.
"""

import importlib
import importlib.util
import os
import sys
from types import ModuleType

import pytest

import pyrmpadic
from pyrmpadic import _errors
from pyrmpadic._native import Detail

NAMES = ("InvalidInputError", "NoValueError", "NullPointerError", "PanicError", "UnknownError")
FIELDS = {"status", "kind", "kind_name", "name", "reason", "position"}


def load() -> ModuleType:
    """Load the built pyo3 library as pyrmpadic._native_pyo3, then import it by name."""
    name = "pyrmpadic._native_pyo3"
    if name not in sys.modules:
        spec = importlib.util.spec_from_file_location(name, os.environ["RICEMATH_PADIC_PYO3"])
        assert spec is not None
        assert spec.loader is not None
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


def same_class(pyo3_class: type, ctypes_class: type) -> bool:
    """Compare the name and the base class names of two classes."""
    names = [base.__name__ for base in pyo3_class.__mro__]
    return names == [base.__name__ for base in ctypes_class.__mro__]


def test_import() -> None:
    """The module imports under its package name."""
    assert NATIVE.__name__ == "pyrmpadic._native_pyo3"
    assert importlib.import_module("pyrmpadic._native_pyo3") is NATIVE


@pytest.mark.parametrize("name", ("PadicError", *NAMES))
def test_class_name_and_bases(name: str) -> None:
    """Each class has the name and the bases of the ctypes class."""
    pyo3_class = getattr(NATIVE, name)
    ctypes_class = getattr(_errors, name)
    assert pyo3_class.__name__ == ctypes_class.__name__ == name
    assert [b.__name__ for b in pyo3_class.__bases__] == [b.__name__ for b in ctypes_class.__bases__]
    assert same_class(pyo3_class, ctypes_class)
    assert issubclass(pyo3_class, NATIVE.PadicError)


@pytest.mark.parametrize("status", [1, 2, 3, 4, 5, 1 + (1 << 8), 2 + (3 << 8)])
def test_status_fields_and_class(status: int) -> None:
    """For each C status both layers raise the same class with the same fields and values."""
    ctypes_exc = ctypes_error(status)
    pyo3_exc = pyo3_error(status)
    assert same_class(type(pyo3_exc), type(ctypes_exc))
    assert type(pyo3_exc) is NATIVE.class_for_status(status)
    assert NATIVE.STATUS[type(pyo3_exc).__name__] == status & 255
    assert set(vars(pyo3_exc)) == set(vars(ctypes_exc)) == FIELDS
    for field in sorted(FIELDS):
        assert getattr(pyo3_exc, field) == getattr(ctypes_exc, field), field
    assert str(pyo3_exc) == str(ctypes_exc)


def test_status_numbers() -> None:
    """The status numbers of the classes are those of the ctypes mapping."""
    assert NATIVE.STATUS == {name: number for number, name in enumerate(NAMES, 1)}


@pytest.mark.parametrize(("status", "name"), [(1, "InvalidInputError"), (2, "NoValueError")])
def test_rust_error_mapping(status: int, name: str) -> None:
    """A Rust error raises the class that the ctypes layer raises for its C status."""
    with pytest.raises(NATIVE.PadicError) as caught:
        NATIVE.raise_rust_error(status)
    assert type(caught.value).__name__ == name == type(ctypes_error(status)).__name__
    assert caught.value.status == status


@pytest.mark.parametrize("status", [0, 6, 255])
def test_not_an_error_status(status: int) -> None:
    """A status that is not an error status has no class."""
    with pytest.raises(ValueError, match="not an error status"):
        NATIVE.class_for_status(status)
