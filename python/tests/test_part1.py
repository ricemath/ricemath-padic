#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Given C bindings, verify exact Rust bits, fault details, and the typed surface."""

import ast
import ctypes as c
import inspect
import os
import struct
import subprocess
import sys
from collections import Counter
from dataclasses import astuple, is_dataclass
from pathlib import Path

import pytest
import ricemath_padic as padic
from ricemath_padic._errors import check
from ricemath_padic._functions import FUNCTIONS
from ricemath_padic._native import LIB, Detail, Int128

POSITION_BASE = 1 << 8
MINIMUM_CASES = 2
ROOT = Path(__file__).resolve().parents[2]
# One native Rust run emits hex bit patterns; f64 scalar slots use IEEE binary64.
NAME_ORDER = (
    "add sub mul div neg inverse log "
    "exp morita_gamma sqrt pow is_square teichmuller from_integer "
    "from_rational new zero valuation rational_valuation factorial_valuation binomial_valuation "
    "padic_abs digits from_digits to_rational roots_mod_p hensel_lift simple_roots "
    "mahler_coefficients mahler_values hensel_lift_general newton_polygon root_valuations "
    "roots_in_zp "
)
NAMES = NAME_ORDER.split()
ROWS = [
    line.split("\t")
    for line in Path(
        os.environ.get(
            "RICEMATH_PADIC_RESULTS",
            ROOT / "target/python/fixture_results.tsv",
        ),
    )
    .read_text()
    .splitlines()
    if line.startswith("R\t")
]
CASES = [row for row in ROWS if int(row[2]) < len(NAMES) and NAMES[int(row[2])] in FUNCTIONS]


def decode(text: str, layout: str) -> list:
    """Decode the independent Rust runner's typed slots, including signed integers."""
    slots = iter([] if text == "-" else [bytes.fromhex(h)[::-1] for h in text.split(",")])
    output = []
    for code in layout:
        if code.isupper():
            rest = list(slots)
            width = 4 if code == "V" else 1
            output.append(
                [
                    decode(",".join(v[::-1].hex() for v in rest[i : i + width]), code.lower())[0]
                    for i in range(0, len(rest), width)
                ],
            )
            break
        if code == "v":
            p, unit = (int.from_bytes(next(slots), "little") for _ in range(2))
            val, prec = (int(struct.unpack("<d", next(slots))[0]) for _ in range(2))
            output.append(padic.Padic(p, unit, val, prec))
        else:
            raw = next(slots)
            if code == "j":
                raw += next(slots)
            output.append(
                int(struct.unpack("<d", raw)[0])
                if code == "s"
                else int.from_bytes(raw, "little", signed=code in "ij"),
            )
    return output


def arguments(name: str, text: str) -> list:
    """Translate the runner's input order to Rust public argument names."""
    layouts = {
        "from_integer": "ujs",
        "from_rational": "ujjs",
        "pow": "vi",
        "from_digits": "usU",
        "hensel_lift": "uusI",
        "hensel_lift_general": "uussI",
        "simple_roots": "usI",
        "roots_in_zp": "usI",
    }
    layout = layouts.get(name, "vv" if name in {"add", "sub", "mul", "div"} else "v")
    if name in {"roots_mod_p", "newton_polygon", "root_valuations"}:
        layout = "uI"
    if name.startswith("mahler_"):
        layout = "V"
    args = decode(text, layout)
    if name in {"hensel_lift", "hensel_lift_general", "simple_roots", "roots_in_zp"}:
        args.insert(1, args.pop())
    if FUNCTIONS[name].endswith("out"):
        args.append([None] * 64)
    return args


def bits(value: object, name: str) -> list[str]:
    """Encode Python results in the runner's exact output representation."""
    if is_dataclass(value) and not isinstance(value, type):
        fields = astuple(value)
        kinds = (
            "uuss"
            if isinstance(value, padic.Padic)
            else ("ss" if isinstance(value, padic.Vertex) else "ius")
        )
        return [
            struct.pack("<d", n).hex() if k == "s" else (n % (1 << 64)).to_bytes(8, "little").hex()
            for n, k in zip(fields, kinds, strict=True)
        ]
    if isinstance(value, (list, tuple)):
        return [h for v in value for h in bits(v, name)]
    width = 16 if name == "to_rational" else 8
    if not isinstance(value, int):
        raise TypeError
    raw = (value % (1 << (width * 8))).to_bytes(width, "little")
    return [raw[i : i + 8].hex() for i in range(0, width, 8)]


@pytest.mark.parametrize("row", CASES)
def test_native_bits(row: list[str]) -> None:
    """Given Rust hex results, when Python calls C, then results or faults agree."""
    _, _, number, _, inputs, expected, status, field = row
    name = NAMES[int(number)]
    args = arguments(name, inputs)
    if int(status):
        with pytest.raises(padic.PadicError) as caught:
            getattr(padic, name)(*args)
        error = caught.value
        position = (int(status) >> 8) - 1 if int(status) >= POSITION_BASE else None
        if (error.status, error.name, error.position) != (int(status), field.strip("-"), position):
            raise AssertionError
        if not error.reason or not error.kind_name:
            raise AssertionError
        if not isinstance(error, ValueError if error.kind == 1 else ArithmeticError):
            raise AssertionError
    else:
        value = getattr(padic, name)(*args)
        actual = args[-1][:value] if FUNCTIONS[name].endswith("out") else value
        expected_bits = (
            [] if expected == "-" else [bytes.fromhex(h)[::-1].hex() for h in expected.split(",")]
        )
        if bits(actual, name) != expected_bits:
            raise AssertionError


def test_surface() -> None:
    """Given the stub and manifest, when inspected, then names and versions agree."""
    stub = ast.parse((ROOT / "python/ricemath_padic/__init__.pyi").read_text())
    declared = {
        node.name: node for node in stub.body if isinstance(node, (ast.FunctionDef, ast.ClassDef))
    }
    for node in stub.body:
        if isinstance(node, ast.ImportFrom):
            declared.update({alias.asname or alias.name: node for alias in node.names})
    functions = {n.name: n for n in stub.body if isinstance(n, ast.FunctionDef)}
    functions["pow"] = next(
        n
        for c in stub.body
        if isinstance(c, ast.ClassDef) and c.name == "_Power"
        for n in c.body
        if isinstance(n, ast.FunctionDef)
    )
    declared["pow"] = functions["pow"]
    for name in padic.__all__:
        if name not in declared:
            raise AssertionError
        if name in FUNCTIONS and list(inspect.signature(getattr(padic, name)).parameters) != [
            arg.arg for arg in functions[name].args.args if arg.arg != "self"
        ]:
            raise AssertionError
    if not all(getattr(padic, n).__doc__ and getattr(padic, n).__signature__ for n in FUNCTIONS):
        raise AssertionError
    if LIB.rm_padic_version.restype is not c.c_char_p:
        raise AssertionError
    if f'version = "{padic.__version__}"' not in (ROOT / "Cargo.toml").read_text():
        raise AssertionError
    if not (set(FUNCTIONS) == {NAMES[int(row[2])] for row in CASES}):
        raise AssertionError
    counts = Counter(NAMES[int(row[2])] for row in CASES if row[6] == "0")
    if not (all(counts[name] >= MINIMUM_CASES for name in FUNCTIONS)):
        raise AssertionError


def test_missing_library(tmp_path: Path) -> None:
    """Given an explicit missing library, when imported, then loading fails clearly."""
    env = os.environ | {"RICEMATH_PADIC_LIB": str(tmp_path / "missing.so")}
    process = subprocess.run(
        [sys.executable, "-c", "import ricemath_padic"],
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    if process.returncode == 0:
        raise AssertionError
    if "LibraryNotFoundError" not in process.stderr:
        raise AssertionError
    if "missing.so" not in process.stderr:
        raise AssertionError
    if "target/release" not in process.stderr:
        raise AssertionError


def test_detail() -> None:
    """Given a C fault, when wrapped, then all per-call metadata is copied."""
    detail = Detail()
    code = LIB.rm_padic_from_integer(4, c.byref(Int128()), 3, None, c.byref(detail))
    with pytest.raises(padic.NullPointerError) as caught:
        check(code, detail)
    assert caught.value.reason == detail.reason.decode()
    assert (caught.value.status, caught.value.name, caught.value.position) == (
        code,
        detail.field.decode(),
        (code >> 8) - 1,
    )


@pytest.mark.parametrize("name", ["digits", "roots_mod_p", "mahler_values"])
def test_short_output(name: str) -> None:
    """Given no output capacity, when C rejects the call, then the buffer is unchanged."""
    args = {
        "digits": [padic.Padic(5, 1, 0, 3)],
        "roots_mod_p": [5, [-1, 0, 1]],
        "mahler_values": [[padic.Padic(5, 1, 0, 3)]],
    }[name]
    output = []
    with pytest.raises(padic.InvalidInputError):
        getattr(padic, name)(*args, output)
    assert output == []


@pytest.mark.parametrize("value", [-(1 << 127) - 1, 1 << 127])
def test_integer_overflow(value: int) -> None:
    """Given an out-of-range integer, when marshalled, then it cannot silently wrap."""
    with pytest.raises(OverflowError):
        padic.from_integer(5, value, 3)
