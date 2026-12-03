#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Given Rust replay bits, verify roots, logexp, valuation, gamma and C faults."""

import ctypes as c
import inspect
import struct
from collections import Counter

import pytest
import ricemath_padic as padic
from ricemath_padic._native import LIB, Detail, Int128, Value
from test_part1 import MINIMUM_CASES, NAMES, ROWS, bits, decode, equal

SIGNATURES = (
    "sqrt:x is_square:x teichmuller:p,a,prec hilbert_symbol:a,b square_class:x "
    "form_discriminant:diag hasse_invariant:diag is_isotropic:diag "
    "log:x exp:x principal_unit:x unit_power:x,a principal_root:x,n nth_root_count:p,n "
    "is_nth_power:x,n nth_root:x,n valuation:p,n rational_valuation:p,num,den "
    "factorial_valuation:p,n binomial_valuation:p,n,k padic_abs:p,num,den morita_gamma:x "
    "factorial_unit:p,n,prec factorial_padic:p,n,prec binomial_padic:p,n,k,prec"
)
PARAMETERS: dict[str, str] = {
    item.partition(":")[0]: item.partition(":")[2] for item in SIGNATURES.split()
}
CASES = [row for row in ROWS if NAMES[int(row[2])] in PARAMETERS]
LAYOUTS = {
    "teichmuller": "uus",
    "hilbert_symbol": "vv",
    "form_discriminant": "V",
    "hasse_invariant": "V",
    "is_isotropic": "V",
    "unit_power": "vv",
    "principal_root": "vu",
    "nth_root_count": "uu",
    "is_nth_power": "vu",
    "nth_root": "vu",
    "valuation": "uj",
    "rational_valuation": "ujj",
    "factorial_valuation": "uu",
    "binomial_valuation": "uuu",
    "padic_abs": "ujj",
    "factorial_unit": "uus",
    "factorial_padic": "uus",
    "binomial_padic": "uuus",
}
SMALL = {
    "is_square",
    "hilbert_symbol",
    "hasse_invariant",
    "is_isotropic",
    "is_nth_power",
    "valuation",
    "rational_valuation",
}
PREDICATES = {"is_square", "is_nth_power", "is_isotropic"}
WIDE = {"padic_abs", "square_class", "form_discriminant"}


@pytest.mark.parametrize("row", CASES)
def test_native_bits(row: list[str]) -> None:
    """Given core hex bits, when wrapped, then each result or error matches exactly."""
    # One run of the Rust core emits hex slots. This runner uses f64 slots, not f32;
    # the core returns exact integers and structs, with no floating-point results.
    _, _, number, _, inputs, expected, status, field = row
    name, code = NAMES[int(number)], int(status)
    args = decode(inputs, LAYOUTS.get(name, "v"))
    if code:
        with pytest.raises(padic.PadicError) as caught:
            getattr(padic, name)(*args)
        error = caught.value
        equal(
            (error.status, error.name, error.position),
            (code, field.strip("-"), (code >> 8) - 1 if code >> 8 else None),
        )
        equal(
            isinstance(error, padic.InvalidInputError if code & 255 == 1 else padic.NoValueError),
            expected=True,
        )
        equal(bool(error.reason), expected=True)
        return
    actual = getattr(padic, name)(*args)
    if name in PREDICATES:
        equal(type(actual), bool)
    if name in SMALL:
        encoded = [struct.pack("<d", actual).hex()]
    else:
        encoded = bits(actual, "to_rational" if name in WIDE else name)
    equal(encoded, [bytes.fromhex(h)[::-1].hex() for h in expected.split(",")])


@pytest.mark.parametrize(("name", "parameters"), PARAMETERS.items())
def test_surface(name: str, parameters: str) -> None:
    """Given each export, when inspected, then Rust names and two valid inputs exist."""
    function = getattr(padic, name)
    equal(list(inspect.signature(function).parameters), parameters.split(","))
    equal(name in vars(padic)["__all__"], expected=True)
    counts = Counter(NAMES[int(row[2])] for row in CASES if row[6] == "0")
    equal(counts[name] >= MINIMUM_CASES, expected=True)


@pytest.mark.parametrize(
    ("name", "inputs", "wire", "error_class"),
    [
        ("teichmuller", [4, 1, 3], [4, 1, 3], padic.InvalidInputError),
        (
            "principal_root",
            [padic.Padic(5, 1, 0, 3), 0],
            [Value(5, 1, 0, 3), 0],
            padic.InvalidInputError,
        ),
        ("valuation", [2, 0], [2, Int128()], padic.NoValueError),
        ("factorial_padic", [4, 1, 3], [4, 1, 3], padic.InvalidInputError),
    ],
)
def test_error_detail(
    name: str,
    inputs: list,
    wire: list,
    error_class: type[padic.PadicError],
) -> None:
    """Given a fault per module, when wrapped, then the C detail survives later calls."""
    native = getattr(LIB, "rm_padic_" + name)
    detail, output = Detail(), native.argtypes[-2]._type_()
    args = [c.byref(v) if isinstance(v, c.Structure) else v for v in wire]
    code = native(*args, c.byref(output), c.byref(detail))
    with pytest.raises(error_class) as caught:
        getattr(padic, name)(*inputs)
    padic.factorial_valuation(5, 10)
    equal(
        (caught.value.status, caught.value.name, caught.value.reason, caught.value.position),
        (
            code,
            detail.field.decode(),
            detail.reason.decode(),
            (code >> 8) - 1 if code >> 8 else None,
        ),
    )
