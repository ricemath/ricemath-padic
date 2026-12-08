#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""The wheel uses the compiled pyo3 module; without it, the ctypes layer gives the same names.

The ctypes check imports pyrmpadic again in this interpreter with a finder that hides the
pyo3 module. The gate wheel step installs the maturin wheel in a fresh virtual environment and
runs this file there with RICEMATH_PADIC_EXPECT_PYO3=1. In the source tree the pyo3 module is
not present.
"""

import importlib
import importlib.abc
import inspect
import os
import sys
import tomllib
from pathlib import Path

import pyrmpadic
import pytest

ROOT = Path(__file__).resolve().parents[2]
COMPILED = "pyrmpadic._native_pyo3"
WHEEL = os.environ.get("RICEMATH_PADIC_EXPECT_PYO3") == "1"
PLATFORMS = ["linux-x86_64", "linux-aarch64", "macos-x86_64", "macos-arm64", "windows-amd64"]


class _Block(importlib.abc.MetaPathFinder):
    """Hide the pyo3 module, as in an environment where it is not present."""

    def find_spec(self, name: str, path: object = None, target: object = None) -> None:
        """Raise ImportError for the pyo3 module; leave every other name to the next finder.

        Raises:
            ImportError: The name is the pyo3 module.

        """
        del path, target
        if name == COMPILED:
            raise ImportError(name)


def _shape(value: object) -> list:
    """Give the kind of a public name and its signature or class order."""
    if isinstance(value, type):
        return ["class", [c.__name__ for c in value.__mro__]]
    try:
        return ["function", str(inspect.signature(value))]
    except (TypeError, ValueError):
        return ["value", type(value).__name__]


def expect(condition: object, detail: object = None) -> None:
    """Fail the test when the condition is false.

    Raises:
        AssertionError: The condition is false.

    """
    if not condition:
        raise AssertionError(detail)


def describe(mode: str) -> dict:
    """Import pyrmpadic again in this interpreter; `block` hides the pyo3 module."""
    saved = {n: m for n, m in sys.modules.items() if n == "pyrmpadic" or n.startswith("pyrmpadic.")}
    for name in saved:
        del sys.modules[name]
    block = _Block()
    if mode == "block":
        sys.meta_path.insert(0, block)
    try:
        package = importlib.import_module("pyrmpadic")
        compiled = vars(package)["_COMPILED"]
        return {
            "module": None if compiled is None else compiled.__name__,
            "names": {n: _shape(getattr(package, n)) for n in package.__all__},
        }
    finally:
        if block in sys.meta_path:
            sys.meta_path.remove(block)
        for name in [n for n in sys.modules if n == "pyrmpadic" or n.startswith("pyrmpadic.")]:
            del sys.modules[name]
        sys.modules.update(saved)


@pytest.mark.skipif(not WHEEL, reason="runs in the gate wheel step (installed wheel)")
def test_installed_wheel_uses_the_compiled_module() -> None:
    """Given the installed wheel, when pyrmpadic is imported, then pyo3 is the module in use."""
    compiled = vars(pyrmpadic)["_COMPILED"]
    expect(compiled is not None, "the pyo3 module is not in use")
    expect(compiled.__name__ == COMPILED, compiled)
    expect(pyrmpadic.add is compiled.add, pyrmpadic.add)
    expect(pyrmpadic.PadicError is compiled.PadicError, pyrmpadic.PadicError)
    expect(Path(compiled.__file__).parent == Path(pyrmpadic.__file__).parent, compiled.__file__)
    expect(describe("open")["module"] == COMPILED)


def test_ctypes_layer_without_the_compiled_module() -> None:
    """Given no pyo3 module, when pyrmpadic is imported, then ctypes gives every public name."""
    blocked = describe("block")
    expect(blocked["module"] is None, blocked["module"])
    expect(set(blocked["names"]) == set(pyrmpadic.__all__), set(blocked["names"]))
    sample = {"add", "pow", "is_isotropic", "Padic", "Kind", "PadicError", "LibraryNotFoundError"}
    expect(sample <= set(blocked["names"]), sample - set(blocked["names"]))


def test_public_names_signatures_and_error_classes_are_equal() -> None:
    """Given both layers, when compared, then names, signatures and error classes are equal."""
    blocked = describe("block")
    opened = describe("open")
    expect(opened["module"] == (COMPILED if WHEEL else None), opened["module"])
    difference = {
        name: (shape, opened["names"].get(name))
        for name, shape in blocked["names"].items()
        if shape != opened["names"].get(name)
    }
    expect(set(opened["names"]) == set(blocked["names"]), set(opened["names"]))
    expect(not difference, difference)


def test_pyproject_builds_with_maturin_pyo3_abi3() -> None:
    """Given python/pyproject.toml, when read, then maturin builds the pyo3 module as abi3."""
    data = tomllib.loads((ROOT / "python" / "pyproject.toml").read_text())
    expect(data["build-system"]["build-backend"] == "maturin", data["build-system"])
    expect(data["build-system"]["requires"][0].startswith("maturin"), data["build-system"])
    maturin = data["tool"]["maturin"]
    expect(maturin["bindings"] == "pyo3", maturin)
    expect(maturin["module-name"] == COMPILED, maturin)
    expect(maturin["python-packages"] == ["pyrmpadic"], maturin)
    cargo = (ROOT / "python" / maturin["manifest-path"]).read_text()
    expect("abi3-py311" in cargo, "pyo3 must use the abi3 feature")
    expect(any(f.endswith("abi3-py311") for f in maturin["features"]), maturin)


def test_wheels_workflow_uses_maturin_action_and_publishes_nothing() -> None:
    """Given wheels.yml, when read, then maturin-action builds every platform, with no publish."""
    text = (ROOT / ".github" / "workflows" / "wheels.yml").read_text()
    expect("PyO3/maturin-action@e83996d129638aa358a18fbd1dfb82f0b0fb5d3b" in text)
    for platform in PLATFORMS:
        expect(f"name: {platform}\n" in text, platform)
    lowered = text.lower()
    for word in ("publish:", "pypa/gh-action-pypi-publish", "twine", "secrets.", "upload --"):
        expect(word not in lowered, word)
    expect("maturin publish" not in lowered)


def test_docs_say_the_wheel_uses_the_compiled_module() -> None:
    """Given docs/python.md, when read, then it says the wheel uses the compiled pyo3 module."""
    text = (ROOT / "docs" / "python.md").read_text()
    expect("The wheel uses the compiled pyo3 module `pyrmpadic._native_pyo3`" in text)
