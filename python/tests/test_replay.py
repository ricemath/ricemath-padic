#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Replay every native fixture row through the public Python package with equal bits."""

import os
import struct
import sys
from collections import deque
from collections.abc import Callable
from dataclasses import astuple
from pathlib import Path
from typing import NamedTuple, cast

import pyrmathpadic as padic
import pytest

# Stable numbers from wasm/src/lib.rs; constructors 15 and 16 have no fixture rows.
FUNCTION_NAMES = [
    "add",
    "sub",
    "mul",
    "div",
    "neg",
    "inverse",
    "log",
    "exp",
    "morita_gamma",
    "sqrt",
    "pow",
    "is_square",
    "teichmuller",
    "from_integer",
    "from_rational",
    "new",
    "zero",
    "valuation",
    "rational_valuation",
    "factorial_valuation",
    "binomial_valuation",
    "padic_abs",
    "digits",
    "from_digits",
    "to_rational",
    "roots_mod_p",
    "hensel_lift",
    "simple_roots",
    "mahler_coefficients",
    "mahler_values",
    "hensel_lift_general",
    "newton_polygon",
    "root_valuations",
    "roots_in_zp",
    "factorial_unit",
    "factorial_padic",
    "binomial_padic",
    "principal_unit",
    "unit_power",
    "principal_root",
    "nth_root_count",
    "is_nth_power",
    "nth_root",
    "hilbert_symbol",
    "square_class",
    "form_discriminant",
    "hasse_invariant",
    "is_isotropic",
]


class Function(NamedTuple):
    """Public callable, typed wire layouts, argument permutation and output capacity."""

    call: Callable
    inputs: str
    output: str
    order: tuple[int, ...] = ()
    capacity: int = 0


# u: raw u64; i: raw i64; j: signed i128 (two slots); s: numeric f64 slot;
# v: Padic (u,u,s,s); t: Vertex (s,s); r: RootValuation (i,u,s).
# Capitals consume a list of the corresponding type. Output j also covers u128 bits.
# Layouts identify each integer position independently of the Python binding tables.
FUNCTIONS = {
    "add": Function(padic.add, "vv", "v"),
    "sub": Function(padic.sub, "vv", "v"),
    "mul": Function(padic.mul, "vv", "v"),
    "div": Function(padic.div, "vv", "v"),
    "neg": Function(padic.neg, "v", "v"),
    "inverse": Function(padic.inverse, "v", "v"),
    "log": Function(padic.log, "v", "v"),
    "exp": Function(padic.exp, "v", "v"),
    "morita_gamma": Function(padic.morita_gamma, "v", "v"),
    "sqrt": Function(padic.sqrt, "v", "v"),
    "pow": Function(padic.pow, "vi", "v"),
    "is_square": Function(padic.is_square, "v", "s"),
    "teichmuller": Function(padic.teichmuller, "uus", "v"),
    "from_integer": Function(padic.from_integer, "ujs", "v"),
    "from_rational": Function(padic.from_rational, "ujjs", "v"),
    "valuation": Function(padic.valuation, "uj", "s"),
    "rational_valuation": Function(padic.rational_valuation, "ujj", "s"),
    "factorial_valuation": Function(padic.factorial_valuation, "uu", "u"),
    "binomial_valuation": Function(padic.binomial_valuation, "uuu", "u"),
    "padic_abs": Function(padic.padic_abs, "ujj", "jj"),
    "digits": Function(padic.digits, "v", "U", capacity=62),
    "from_digits": Function(padic.from_digits, "usU", "v"),
    "to_rational": Function(padic.to_rational, "v", "jj"),
    "roots_mod_p": Function(padic.roots_mod_p, "uI", "U", capacity=32),
    "hensel_lift": Function(padic.hensel_lift, "uusI", "v", (0, 3, 1, 2)),
    "simple_roots": Function(padic.simple_roots, "usI", "V", (0, 2, 1), 32),
    "mahler_coefficients": Function(padic.mahler_coefficients, "V", "V", capacity=-1),
    "mahler_values": Function(padic.mahler_values, "V", "V", capacity=-1),
    "hensel_lift_general": Function(padic.hensel_lift_general, "uussI", "v", (0, 4, 1, 2, 3)),
    "newton_polygon": Function(padic.newton_polygon, "uI", "T", capacity=33),
    "root_valuations": Function(padic.root_valuations, "uI", "R", capacity=33),
    "roots_in_zp": Function(padic.roots_in_zp, "usI", "V", (0, 2, 1), 32),
    "factorial_unit": Function(padic.factorial_unit, "uus", "v"),
    "factorial_padic": Function(padic.factorial_padic, "uus", "v"),
    "binomial_padic": Function(padic.binomial_padic, "uuus", "v"),
    "principal_unit": Function(padic.principal_unit, "v", "v"),
    "unit_power": Function(padic.unit_power, "vv", "v"),
    "principal_root": Function(padic.principal_root, "vu", "v"),
    "nth_root_count": Function(padic.nth_root_count, "uu", "u"),
    "is_nth_power": Function(padic.is_nth_power, "vu", "s"),
    "nth_root": Function(padic.nth_root, "vu", "v"),
    "hilbert_symbol": Function(padic.hilbert_symbol, "vv", "s"),
    "square_class": Function(padic.square_class, "v", "j"),
    "form_discriminant": Function(padic.form_discriminant, "V", "j"),
    "hasse_invariant": Function(padic.hasse_invariant, "V", "s"),
    "is_isotropic": Function(padic.is_isotropic, "V", "s"),
}


class Row(NamedTuple):
    """One native R line, retaining fixture identity for mismatch diagnostics."""

    kind: str
    number: int
    case: str
    inputs: tuple[int, ...]
    expected: tuple[int, ...]
    status: int
    field: str


def require(condition: object, message: str) -> None:
    """Fail an exact replay check with context.

    Raises:
        AssertionError: The replay condition does not hold.

    """
    if not condition:
        raise AssertionError(message)


def decode_row(line: str) -> Row:
    """Decode one tab-separated R line without calling the package."""
    marker, kind, number, case, inputs, expected, status, field = line.split("\t")
    require(marker == "R", f"expected an R line: {line}")

    def slots(text: str) -> tuple[int, ...]:
        return () if text == "-" else tuple(int(h, 16) for h in text.split(","))

    return Row(kind, int(number), case, slots(inputs), slots(expected), int(status), field)


def read_results() -> tuple[list[Row], int]:
    """Read the required native replay output, including its terminal row count."""
    path = os.environ.get("RICEMATH_PADIC_RESULTS")
    if not path:
        message = "RICEMATH_PADIC_RESULTS must name the native fixture_results.tsv"
        raise AssertionError(message)
    lines = Path(path).read_text().splitlines()
    rows = [decode_row(line) for line in lines if line.startswith("R\t")]
    ends = [int(line[4:]) for line in lines if line.startswith("END ")]
    require(len(ends) == 1, "expected exactly one END count")
    require(lines[-1] == f"END {ends[0]}", "END must terminate the replay file")
    return rows, ends[0]


def decode_arguments(slots: tuple[int, ...], layout: str) -> list:
    """Decode typed slots, preserving signed integers and numeric small fields."""
    remaining = deque(slots)

    def take(code: str) -> object:
        if code.isupper():
            return [take(code.lower()) for _ in range(len(remaining) // (4 if code == "V" else 1))]
        if code == "v":
            return padic.Padic(*(cast("int", take(c)) for c in "uuss"))
        raw = remaining.popleft().to_bytes(8, "little")
        if code == "j":
            raw += remaining.popleft().to_bytes(8, "little")
        if code == "s":
            return int(struct.unpack("<d", raw)[0])
        return int.from_bytes(raw, "little", signed=code in "ij")

    args = [take(code) for code in layout]
    require(not remaining, f"unconsumed slots for {layout}")
    return args


def encode_result(value: object, layout: str) -> tuple[int, ...]:
    """Encode a public result into the native runner's exact 64-bit slot patterns."""
    if layout.isupper():
        items = cast("list[object] | tuple[object, ...]", value)
        return tuple(slot for item in items for slot in encode_result(item, layout.lower()))
    if layout in {"v", "t", "r"}:
        record = cast("padic.Padic | padic.Vertex | padic.RootValuation", value)
        return encode_result(astuple(record), {"v": "uuss", "t": "ss", "r": "ius"}[layout])
    if len(layout) > 1:
        return tuple(
            slot
            for item, code in zip(cast("tuple[object, ...]", value), layout, strict=True)
            for slot in encode_result(item, code)
        )
    scalar = cast("int", value)
    if layout == "s":
        return (struct.unpack("<Q", struct.pack("<d", scalar))[0],)
    width = 128 if layout == "j" else 64
    raw = (scalar % (1 << width)).to_bytes(width // 8, "little")
    return tuple(int.from_bytes(raw[i : i + 8], "little") for i in range(0, len(raw), 8))


def compare_row(row: Row) -> None:
    """Call the public API once and assert exact status, detail field and result bits."""
    function = FUNCTIONS[FUNCTION_NAMES[row.number]]
    args = decode_arguments(row.inputs, function.inputs)
    if function.order:
        args = [args[i] for i in function.order]
    output = None
    if function.capacity:
        output = [None] * (len(args[0]) if function.capacity == -1 else function.capacity)
        args.append(output)
    try:
        result = function.call(*args)
    except padic.PadicError as error:
        require(
            (error.status, error.name or "-") == (row.status, row.field),
            f"fault {(error.status, error.name)} != {(row.status, row.field)}",
        )
        require(not row.expected, "an error row must have empty result bits")
    else:
        require((row.status, row.field) == (0, "-"), f"unexpected success: {result}")
        actual = encode_result(output[:result] if output is not None else result, function.output)
        require(actual == row.expected, f"bits {actual} != {row.expected}")


def test_fixture_rows_replay() -> None:
    """Given native rows, when replayed, then all status, detail and result bits agree."""
    rows, _ = read_results()
    require(rows, "native replay must contain R lines")
    differences = []
    for row in rows:
        try:
            compare_row(row)
        except AssertionError as error:
            differences.append(f"{row.kind} {FUNCTION_NAMES[row.number]} case {row.case}: {error}")
    require(
        not differences,
        f"{len(differences)} differences; first ten:\n" + "\n".join(differences[:10]),
    )


def test_every_function_covered() -> None:
    """Given native rows, when counted, then every function is mapped and END agrees."""
    rows, end = read_results()
    require(len(rows) == end, f"R count {len(rows)} != END {end}")
    require(
        set(FUNCTIONS) == set(FUNCTION_NAMES) - {"new", "zero"},
        "function table or fixture coverage differs from the stable ABI",
    )
    numbers = {row.number for row in rows}
    require(
        numbers == set(range(len(FUNCTION_NAMES))) - {15, 16},
        "function table or fixture coverage differs from the stable ABI",
    )
    require(
        all(callable(FUNCTIONS[FUNCTION_NAMES[n]].call) for n in numbers),
        "function table or fixture coverage differs from the stable ABI",
    )


def test_results_environment_required(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given an unset path, when replay input is loaded, then failure names the variable."""
    monkeypatch.delenv("RICEMATH_PADIC_RESULTS", raising=False)
    with pytest.raises(AssertionError, match="RICEMATH_PADIC_RESULTS"):
        read_results()


FRESH_SKIPPED = {"root_valuations", "principal_unit", "principal_root", "square_class"}


def fresh_value(p: int, text: str) -> object:
    """Parse `val:unit:prec` (optionally `@prime`) into a public Padic."""
    body, _, prime = text.partition("@")
    val, unit, prec = (int(s) for s in body.split(":"))
    return padic.Padic(int(prime or p), unit, val, prec)


def fresh_text(value: object) -> str:
    """Render a public result in the notation of fresh_points.tsv."""
    if isinstance(value, bool):
        return str(int(value))
    if isinstance(value, padic.Padic):
        return f"{value.val}:{value.unit}:{value.prec}"
    if isinstance(value, padic.Vertex):
        return f"{value.degree}:{value.valuation}"
    if isinstance(value, tuple):
        return ";".join(fresh_text(v) for v in value)
    if isinstance(value, list):
        return ";".join(fresh_text(v) for v in value) or "-"
    return str(value)


def fresh_call(name: str, p: int, args: str) -> str:
    """Run one fresh row through the public package and render its result."""
    a = args.split(";")

    def v(i: int) -> object:
        return fresh_value(p, a[i])

    def ints(s: str) -> list[int]:
        return [int(c) for c in s.split(",")]

    def vals(s: str) -> list[object]:
        return [fresh_value(p, c) for c in s.split(",")]

    fn = getattr(padic, name)
    lists = {
        "digits": lambda: (v(0), int(a[1])),
        "roots_mod_p": lambda: (p, ints(a[0]), int(a[1])),
        "simple_roots": lambda: (p, ints(a[0]), int(a[1]), int(a[2])),
        "roots_in_zp": lambda: (p, ints(a[0]), int(a[1]), int(a[2])),
        "newton_polygon": lambda: (p, ints(a[0]), int(a[1])),
        "mahler_coefficients": lambda: (vals(a[0]), int(a[1])),
        "mahler_values": lambda: (vals(a[0]), int(a[1])),
    }
    if name in lists:
        *front, size = lists[name]()
        out: list = [None] * size
        count = fn(*front, out)
        if name == "roots_in_zp":  # the file writes each root as its integer representative
            return ";".join(str(r.unit * p**r.val) for r in out[:count]) or "-"
        return fresh_text(out[:count])
    plain = {
        "hensel_lift": lambda: (p, ints(a[0]), int(a[1]), int(a[2])),
        "hensel_lift_general": lambda: (p, ints(a[0]), *(int(s) for s in a[1:4])),
        "from_digits": lambda: (p, int(a[0]), [int(s) for s in a[1:]]),
        "form_discriminant": lambda: (vals(a[0]),),
        "hasse_invariant": lambda: (vals(a[0]),),
        "is_isotropic": lambda: (vals(a[0]),),
        "nth_root_count": lambda: (p, int(a[0])),
        "is_nth_power": lambda: (v(0), int(a[1])),
        "nth_root": lambda: (v(0), int(a[1])),
        "pow": lambda: (v(0), int(a[1])),
        "unit_power": lambda: (v(0), v(1)),
        "hilbert_symbol": lambda: (v(0), v(1)),
        "teichmuller": lambda: (p, *(int(s) for s in a)),
        "factorial_unit": lambda: (p, *(int(s) for s in a)),
    }
    if name in plain:
        return fresh_text(fn(*plain[name]()))
    first = a[0].split("@")[0]
    if ":" in first:
        return fresh_text(fn(*(v(i) for i in range(len(a)))))
    return fresh_text(fn(p, *(int(s) for s in a)))


def test_fresh_points_replay() -> None:
    """Given fresh_points.tsv, when replayed, then results and errors equal the file."""
    path = Path(__file__).resolve().parents[2] / "tests/sverif/generated/fresh_points.tsv"
    if not path.is_file():
        sys.stderr.write("fresh_points.tsv absent: replay skipped\n")
        return
    lines = [x for x in path.read_text().splitlines() if not x.startswith("#")]
    require(lines[0].startswith("function\t"), "fresh_points.tsv header")
    skipped, replayed, differences = set(), 0, []
    for line in lines[1:]:
        name, case, p, args, error, want, _ = line.split("\t")
        if name in FRESH_SKIPPED or not hasattr(padic, name):
            skipped.add(name)
            continue
        replayed += 1
        try:
            got, fault = fresh_call(name, int(p), args), "-"
        except padic.PadicError as e:
            kind = "".join(w.title() for w in e.kind_name.split("_"))
            got, fault = "-", kind + (f":{e.name}" if e.name else "")
        if (got, fault) != (want, error):
            differences.append(f"{name} {case} {args}: {(got, fault)} != {(want, error)}")
    sys.stderr.write(f"{replayed} fresh rows replayed; skipped: {sorted(skipped)}\n")
    require(replayed > 0, "no fresh row replayed")
    require(not differences, f"{len(differences)} differences:\n" + "\n".join(differences[:10]))
