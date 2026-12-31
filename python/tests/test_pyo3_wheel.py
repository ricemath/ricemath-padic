#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""The wheel uses the compiled pyo3 module; without it, the ctypes layer gives the same names.

The ctypes check imports pyrmathpadic again in this interpreter with a None entry in
sys.modules that hides the pyo3 module. The gate wheel step installs the maturin wheel in a
fresh virtual environment and runs this file there with RICEMATH_PADIC_EXPECT_PYO3=1. In the
source tree the pyo3 module is not present.
"""

import importlib
import importlib.resources
import inspect
import os
import sys
import tomllib
from contextlib import suppress
from pathlib import Path

import pyrmathpadic
import pytest

ROOT = Path(__file__).resolve().parents[2]
COMPILED = "pyrmathpadic._native_pyo3"
WHEEL = os.environ.get("RICEMATH_PADIC_EXPECT_PYO3") == "1"
PLATFORMS = [
    "linux-x86_64",
    "linux-aarch64",
    "macos-x86_64",
    "macos-arm64",
    "windows-x64",
    "windows-arm64",
]


def _shape(value: object) -> list:
    """Give the kind of a public name and its signature or class order."""
    if isinstance(value, type):
        return ["class", [c.__name__ for c in value.__mro__]]
    if callable(value):
        with suppress(TypeError, ValueError):
            return ["function", str(inspect.signature(value))]
    return ["value", type(value).__name__]


def expect(condition: object, detail: object = None) -> None:
    """Fail the test when the condition is false.

    Raises:
        AssertionError: The condition is false.

    """
    if not condition:
        raise AssertionError(detail)


def describe(mode: str) -> dict:
    """Import pyrmathpadic again in this interpreter; `block` hides the pyo3 module."""
    saved = {n: sys.modules[n] for n in sys.modules if n.split(".")[0] == "pyrmathpadic"}
    for name in saved:
        del sys.modules[name]
    if mode == "block":
        # A None entry makes the import of the pyo3 module raise ImportError.
        vars(sys)["modules"][COMPILED] = None
    try:
        package = importlib.import_module("pyrmathpadic")
        compiled = vars(package)["_COMPILED"]
        return {
            "module": None if compiled is None else compiled.__name__,
            "names": {n: _shape(getattr(package, n)) for n in package.__all__},
        }
    finally:
        for name in [n for n in sys.modules if n.split(".")[0] == "pyrmathpadic"]:
            del sys.modules[name]
        sys.modules.update(saved)


@pytest.mark.skipif(not WHEEL, reason="runs in the gate wheel step (installed wheel)")
def test_installed_wheel_uses_the_compiled_module() -> None:
    """Given the installed wheel, when pyrmathpadic is imported, then pyo3 is the module in use."""
    compiled = vars(pyrmathpadic)["_COMPILED"]
    expect(compiled is not None, "the pyo3 module is not in use")
    expect(compiled.__name__ == COMPILED, compiled)
    expect(pyrmathpadic.add is compiled.add, pyrmathpadic.add)
    expect(pyrmathpadic.PadicError is compiled.PadicError, pyrmathpadic.PadicError)
    expect(Path(compiled.__file__).parent == Path(pyrmathpadic.__file__).parent, compiled.__file__)
    expect(describe("open")["module"] == COMPILED)


def test_assistant_resource_matches_documentation() -> None:
    """Given the package, when its assistant resource is opened, then it equals the docs."""
    resource = importlib.resources.files("pyrmathpadic").joinpath("assistant.json")
    expect(resource.read_bytes() == (ROOT / "docs/assistant/functions.json").read_bytes())


def test_ctypes_layer_without_the_compiled_module() -> None:
    """Given no pyo3 module, when pyrmathpadic is imported, then ctypes gives every public name."""
    blocked = describe("block")
    expect(blocked["module"] is None, blocked["module"])
    expect(set(blocked["names"]) == set(vars(pyrmathpadic)["__all__"]), set(blocked["names"]))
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
    expect(maturin["python-packages"] == ["pyrmathpadic"], maturin)
    cargo = (ROOT / "python" / maturin["manifest-path"]).read_text()
    expect("abi3-py311" in cargo, "pyo3 must use the abi3 feature")
    expect('default = ["abi3"]' in cargo, "abi3 must be the default feature")
    expect('abi3 = ["pyo3/abi3-py311"]' in cargo, "abi3 feature must enable pyo3 abi3")


def test_wheels_workflow_builds_with_maturin_and_publishes_only_on_py_tag() -> None:
    """Given wheels.yml, when read, then maturin builds every platform and only py-v publishes."""
    text = (ROOT / ".github" / "workflows" / "wheels.yml").read_text()
    expect("maturin build --release --locked" in text)
    for platform in PLATFORMS:
        expect(f"name: {platform}," in text, platform)
    lowered = text.lower()
    for word in ("twine", "secrets.", "upload --"):
        expect(word not in lowered, word)
    expect("maturin publish" not in lowered)
    expect("startsWith(github.ref, 'refs/tags/py-v')" in text, "publish gate")


def test_docs_say_the_wheel_uses_the_compiled_module() -> None:
    """Given docs/python.md, when read, then it says the wheel uses the compiled pyo3 module."""
    text = (ROOT / "docs" / "python.md").read_text()
    expect("The wheel uses the compiled pyo3 module `pyrmathpadic._native_pyo3`" in text)
