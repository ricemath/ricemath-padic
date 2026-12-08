#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""The pyo3 module pyrmathpadic._native_pyo3 matches the ctypes layer function by function.

The gate builds python/pyo3, names the built library in RICEMATH_PADIC_PYO3 and runs this file
in its pyo3 step. The package has integer functions only: there are no f64 or f32 forms.
"""

import ast
import dataclasses
import importlib
import importlib.util
import inspect
import os
import re
import sys
from array import array
from pathlib import Path
from types import ModuleType

import pyrmathpadic
import pytest
from pyrmathpadic import _functions

ROOT = Path(__file__).resolve().parents[1]
STUB = ROOT / "pyrmathpadic" / "_native_pyo3.pyi"
PADIC_LISTS = {"values", "diag"}
INT_COEFFS = {"roots_mod_p", "hensel_lift", "hensel_lift_general", "simple_roots"}
INT_COEFFS |= {"newton_polygon", "root_valuations", "roots_in_zp"}


def expect(condition: object, detail: object = None) -> None:
    """Fail the test when the condition is false.

    Raises:
        AssertionError: The condition is false.

    """
    if not condition:
        raise AssertionError(detail)


def load() -> ModuleType:
    """Load the built pyo3 library as pyrmathpadic._native_pyo3, then import it by name."""
    name = "pyrmathpadic._native_pyo3"
    if name not in sys.modules:
        spec = importlib.util.spec_from_file_location(name, os.environ["RICEMATH_PADIC_PYO3"])
        expect(spec is not None and spec.loader is not None, name)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        sys.modules[name] = module
    return importlib.import_module(name)


NATIVE = load()


def plain(value: object) -> object:
    """Return a comparable form: dataclass results become (class name, fields)."""
    if dataclasses.is_dataclass(value) and not isinstance(value, type):
        return type(value).__name__, dataclasses.astuple(value)
    if isinstance(value, list | tuple):
        return type(value).__name__, [plain(v) for v in value]
    return value


def outcome(function: object, arguments: dict[str, object]) -> object:
    """Call the function; return its result and output list, or its error class and fields."""
    out = arguments.get("out")
    try:
        value = function(**arguments)
    except (
        pyrmathpadic.PadicError,
        NATIVE.PadicError,
        TypeError,
        ValueError,
        OverflowError,
    ) as error:
        fields = tuple(getattr(error, n, None) for n in ("status", "name", "reason", "position"))
        return "error", type(error).__name__, fields
    return "value", plain(value), plain(out)


def padic(module: ModuleType, p: int, unit: int, val: int, prec: int) -> object:
    """Return a Padic input of the given module."""
    return module.Padic(p=p, unit=unit, val=val, prec=prec)


def arguments(module: ModuleType, name: str, *, bad: bool) -> dict[str, object]:
    """Return arguments by parameter name: valid ones, or with a non-prime p."""
    p = 4 if bad else 7
    x = padic(module, p, 3 if not bad else 1, 0, 5)
    unit = padic(module, p, 1, 0, 5)
    table: dict[str, object] = {
        "p": p,
        "e": 3,
        "n": 2,
        "prec": 5,
        "num": 2,
        "den": 3,
        "val": 0,
        "k": 1,
        "a0": 3,
        "digits": [1, 2, 3],
        "x": x,
        "b": unit,
        "diag": [x, unit],
        "values": [x, unit],
    }
    parameters = list(inspect.signature(getattr(pyrmathpadic, name)).parameters)
    result = {}
    for parameter in parameters:
        if parameter == "out":
            result[parameter] = [None] * 8
        elif parameter == "a":
            result[parameter] = 3 if "p" in parameters else unit
        elif parameter == "coeffs":
            result[parameter] = [-2, 0, 1] if name in INT_COEFFS else [x, unit]
        else:
            result[parameter] = table[parameter]
    return result


NAMES = sorted(_functions.PUBLIC)


def test_every_public_ctypes_name_exists_in_pyo3() -> None:
    """Each public name of the ctypes package exists in the pyo3 module."""
    missing = [n for n in pyrmathpadic.__all__ if not hasattr(NATIVE, n)]
    expect(not missing, missing)


@pytest.mark.parametrize("name", NAMES)
def test_signature_is_equal(name: str) -> None:
    """Parameter names, kinds, order and defaults are equal (integer forms only)."""
    left = inspect.signature(getattr(pyrmathpadic, name)).parameters.values()
    right = inspect.signature(getattr(NATIVE, name)).parameters.values()
    shape = [(q.name, q.kind, q.default) for q in left]
    expect(shape == [(q.name, q.kind, q.default) for q in right], name)


@pytest.mark.parametrize("name", NAMES)
@pytest.mark.parametrize("bad", [True, False])
def test_same_result_or_same_error(name: str, *, bad: bool) -> None:
    """Valid and invalid input give the same result, or the same error class and status."""
    left = outcome(getattr(pyrmathpadic, name), arguments(pyrmathpadic, name, bad=bad))
    right = outcome(getattr(NATIVE, name), arguments(NATIVE, name, bad=bad))
    expect(left == right, (name, left, right))
    if bad:
        expect(left[0] == "error", (name, left))


def slices() -> list[object]:
    """Return slice inputs: buffers, empty, length 1, non-contiguous and wrong types."""
    coeffs = array("q", [-2, 9, 0, 9, 1])
    return [
        array("q", [-2, 0, 1]),
        memoryview(array("q", [-2, 0, 1])),
        bytes([5, 0, 1]),
        bytearray([1, 1]),
        array("q"),
        array("q", [5]),
        memoryview(coeffs)[::2],
        array("i", [-2, 0, 1]),
        array("d", [1.0, 2.0]),
        "abc",
        7,
    ]


@pytest.mark.parametrize("name", sorted(INT_COEFFS))
@pytest.mark.parametrize("index", range(len(slices())))
def test_slice_inputs_match(name: str, index: int) -> None:
    """A buffer, array or memoryview input gives the ctypes result or error class."""
    results = []
    for module in (pyrmathpadic, NATIVE):
        given = arguments(module, name, bad=False)
        given["coeffs"] = slices()[index]
        results.append(outcome(getattr(module, name), given))
    expect(results[0] == results[1], (name, index, results))


@pytest.mark.parametrize("digits", [array("Q", [1, 2, 3]), memoryview(array("Q")), b"\x01"])
def test_digit_buffers_match(digits: object) -> None:
    """The unsigned slice input of from_digits matches for buffers."""
    left = outcome(pyrmathpadic.from_digits, {"p": 7, "val": 0, "digits": digits})
    right = outcome(NATIVE.from_digits, {"p": 7, "val": 0, "digits": digits})
    expect(left == right, (left, right))


def test_sources_have_no_unsafe_and_no_numpy() -> None:
    """The pyo3 sources use no unsafe code and do not depend on the numpy crate."""
    for path in (ROOT / "pyo3" / "src").glob("*.rs"):
        text = path.read_text(encoding="utf-8")
        expect(not re.search(r"\bunsafe\s*(\{|fn\b|impl\b)", text), path)
    expect("numpy" not in (ROOT / "pyo3" / "Cargo.toml").read_text(encoding="utf-8"))


def test_stub_names_equal_module_names() -> None:
    """The .pyi stub lists exactly the public names of the pyo3 module."""
    tree = ast.parse(STUB.read_text(encoding="utf-8"))
    names = set()
    for node in tree.body:
        if isinstance(node, ast.FunctionDef | ast.ClassDef):
            names.add(node.name)
        elif isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name):
            names.add(node.target.id)
    if "__getattr__" in names:  # the stub declares `pow` through __getattr__, as __init__.pyi
        names.add("pow")
    public = {n for n in dir(NATIVE) if not n.startswith("_")}
    expect({n for n in names if not n.startswith("_")} == public, names ^ public)
