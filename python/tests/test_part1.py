#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Given the native C library, verify Rust bits, per-call faults, and typed exports."""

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
from ricemath_padic._native import LIB, PROTOTYPES, Detail, Int128, Value

POSITION_BASE, MINIMUM_CASES = 1 << 8, 2
ROOT = Path(__file__).resolve().parents[2]
NAMES = [
    name for name, _, _ in PROTOTYPES if name not in {"error_kind", "error_kind_name", "version"}
]
# One native Rust run emits hex bits; its scalar slots use f64, never f32.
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
CASES = [r for r in ROWS if NAMES[int(r[2])] in FUNCTIONS]


def equal(actual: object, expected: object) -> None:
    """Report an exact comparison without suppressing any lint."""
    if actual != expected:
        raise AssertionError((actual, expected))


def decode(text: str, layout: str) -> list:
    """Decode the independent Rust runner's typed slots."""
    slots = iter([] if text == "-" else [int(h, 16) for h in text.split(",")])
    output = []
    for code in layout:
        if code.isupper():
            rest = list(slots)
            width = 4 if code == "V" else 1
            output.append(
                [
                    decode(",".join(f"{v:016x}" for v in rest[i : i + width]), code.lower())[0]
                    for i in range(0, len(rest), width)
                ],
            )
            break
        if code == "v":
            output.append(
                padic.Padic(*decode(",".join(f"{next(slots):016x}" for _ in range(4)), "uuss")),
            )
        else:
            raw = next(slots).to_bytes(8, "little")
            if code == "j":
                raw += next(slots).to_bytes(8, "little")
            output.append(
                int(struct.unpack("<d", raw)[0])
                if code == "s"
                else int.from_bytes(raw, "little", signed=code in "ij"),
            )
    return output


def arguments(name: str, text: str) -> list:
    """Translate native runner inputs to Rust public argument order."""
    layouts = {
        "from_integer": "ujs",
        "from_rational": "ujjs",
        "pow": "vi",
        "from_digits": "usU",
        "hensel_lift": "uusI",
        "hensel_lift_general": "uussI",
        "simple_roots": "usI",
        "roots_in_zp": "usI",
        "roots_mod_p": "uI",
        "newton_polygon": "uI",
        "root_valuations": "uI",
        "mahler_coefficients": "V",
        "mahler_values": "V",
    }
    args = decode(text, layouts.get(name, "vv" if name in {"add", "sub", "mul", "div"} else "v"))
    if name in {"hensel_lift", "hensel_lift_general", "simple_roots", "roots_in_zp"}:
        args.insert(1, args.pop())
    return [*args, [None] * 64] if FUNCTIONS[name].endswith("out") else args


def bits(value: object, name: str) -> list[str]:
    """Encode Python results in the runner's exact output representation."""
    if is_dataclass(value) and not isinstance(value, type):
        kinds = (
            "uuss"
            if isinstance(value, padic.Padic)
            else ("ss" if isinstance(value, padic.Vertex) else "ius")
        )
        return [
            struct.pack("<d", n).hex() if k == "s" else (n % (1 << 64)).to_bytes(8, "little").hex()
            for n, k in zip(astuple(value), kinds, strict=True)
        ]
    if isinstance(value, (list, tuple)):
        return [h for v in value for h in bits(v, name)]
    if not isinstance(value, int):
        raise TypeError(value)
    width = 16 if name == "to_rational" else 8
    raw = (value % (1 << (width * 8))).to_bytes(width, "little")
    return [raw[i : i + 8].hex() for i in range(0, width, 8)]


@pytest.mark.parametrize("row", CASES)
def test_native_bits(row: list[str]) -> None:
    """Given Rust bits, when Python calls C, then results or fault metadata agree."""
    _, _, number, _, inputs, expected, status, field = row
    name, code = NAMES[int(number)], int(status)
    args = arguments(name, inputs)
    if code:
        with pytest.raises(padic.PadicError) as caught:
            getattr(padic, name)(*args)
        error = caught.value
        equal(
            (error.status, error.name, error.position),
            (code, field.strip("-"), (code >> 8) - 1 if code >= POSITION_BASE else None),
        )
        equal(bool(error.reason and error.kind_name), expected=True)
        equal(isinstance(error, ValueError if error.kind == 1 else ArithmeticError), expected=True)
    else:
        value = getattr(padic, name)(*args)
        actual = args[-1][:value] if FUNCTIONS[name].endswith("out") else value
        equal(
            bits(actual, name),
            [] if expected == "-" else [bytes.fromhex(h)[::-1].hex() for h in expected.split(",")],
        )


def test_surface() -> None:
    """Given the stub, when inspected, then all exports and signatures agree."""
    stub = ast.parse((ROOT / "python/ricemath_padic/__init__.pyi").read_text())
    declared: dict[str, ast.FunctionDef | ast.ClassDef | ast.ImportFrom] = {
        n.name: n for n in stub.body if isinstance(n, (ast.FunctionDef, ast.ClassDef))
    }
    declared.update(
        {
            a.asname or a.name: n
            for n in stub.body
            if isinstance(n, ast.ImportFrom)
            for a in n.names
        },
    )
    declared["pow"] = next(
        n for n in ast.walk(declared["_Power"]) if isinstance(n, ast.FunctionDef)
    )
    exports = next(
        n.value
        for n in stub.body
        if isinstance(n, ast.Assign)
        and any(
            isinstance(t, ast.Subscript)
            and isinstance(t.value, ast.Name)
            and t.value.id == "__all__"
            for t in n.targets
        )
    )
    equal(ast.literal_eval(exports), padic.__all__)
    equal(set(padic.__all__) <= declared.keys(), expected=True)
    for name in FUNCTIONS:
        function = getattr(padic, name)
        declaration = declared[name]
        if not isinstance(declaration, ast.FunctionDef):
            raise TypeError(declaration)
        equal(
            list(inspect.signature(function).parameters),
            [a.arg for a in declaration.args.args if a.arg != "self"],
        )
        equal(bool(function.__doc__ and function.__signature__), expected=True)
    equal(f'version = "{padic.__version__}"' in (ROOT / "Cargo.toml").read_text(), expected=True)
    counts = Counter(NAMES[int(row[2])] for row in CASES if row[6] == "0")
    equal(all(counts[name] >= MINIMUM_CASES for name in FUNCTIONS), expected=True)


def test_missing_library(tmp_path: Path) -> None:
    """Given a missing explicit path, when imported, then both lookup places are named."""
    process = subprocess.run(
        [sys.executable, "-c", "import ricemath_padic"],
        check=False,
        env=os.environ | {"RICEMATH_PADIC_LIB": str(tmp_path / "missing.so")},
        capture_output=True,
        text=True,
    )
    equal(process.returncode != 0, expected=True)
    equal(
        all(s in process.stderr for s in ("LibraryNotFoundError", "missing.so", "target/release")),
        expected=True,
    )


@pytest.mark.parametrize("mask", range(32))
def test_detail(mask: int) -> None:
    """Given a detail mask, when wrapped, then only marked numbers are copied."""
    detail = Detail()
    code = LIB.rm_padic_from_integer(4, c.byref(Int128()), 3, None, c.byref(detail))
    detail.set = mask
    numbers = ("expected", "found", "index", "expected_value", "found_value")
    for bit, name in enumerate(numbers):
        setattr(detail, name, bit + 17)
    with pytest.raises(padic.NullPointerError) as caught:
        check(code, detail)
    equal(
        (caught.value.status, caught.value.name, caught.value.reason, caught.value.position),
        (code, detail.field.decode(), detail.reason.decode(), (code >> 8) - 1),
    )
    c.memset(c.byref(detail), 0, c.sizeof(detail))
    for bit, name in enumerate(numbers):
        equal(hasattr(caught.value, name), bool(mask & (1 << bit)))
        if mask & (1 << bit):
            equal(getattr(caught.value, name), bit + 17)


@pytest.mark.parametrize(
    ("name", "inputs", "wire"),
    [
        (
            "add",
            [padic.Padic(5, 1, 0, 3), padic.Padic(7, 1, 0, 3)],
            [Value(5, 1, 0, 3), Value(7, 1, 0, 3)],
        ),
        ("from_integer", [4, 1, 3], [4, Int128(1, 0), 3]),
        ("from_digits", [5, 0, [5]], [5, 0, (c.c_uint64 * 1)(5), 1]),
        ("hensel_lift", [5, [], 0, 3], [5, (c.c_int64 * 1)(), 0, 0, 3]),
    ],
)
def test_error_reason(name: str, inputs: list, wire: list) -> None:
    """Given an error per module, when wrapped, then the exact C detail survives."""
    detail, output = Detail(), Value()
    native = [c.byref(v) if isinstance(v, c.Structure) else v for v in wire]
    code = getattr(LIB, "rm_padic_" + name)(*native, c.byref(output), c.byref(detail))
    with pytest.raises(padic.InvalidInputError) as caught:
        getattr(padic, name)(*inputs)
    equal(
        (caught.value.status, caught.value.name, caught.value.reason, caught.value.position),
        (
            code,
            detail.field.decode(),
            detail.reason.decode(),
            (code >> 8) - 1 if code >> 8 else None,
        ),
    )


@pytest.mark.parametrize("value", [-(1 << 127) - 1, 1 << 127])
def test_integer_overflow(value: int) -> None:
    """Given oversized integer bits, when marshalled, then they cannot silently wrap."""
    with pytest.raises(OverflowError):
        padic.from_integer(5, value, 3)
