# Copyright 2026 Kevin J. Rice
"""Table-driven wrappers preserving Rust argument names and output buffers."""

import ctypes as c
from collections.abc import Callable
from dataclasses import astuple, is_dataclass, make_dataclass
from inspect import Parameter, Signature
from itertools import starmap
from typing import cast

from ._errors import check
from ._native import LIB, Detail, Int128, Value
from ._native import RootValuation as CRootValuation
from ._native import Vertex as CVertex

Padic = make_dataclass("Padic", [(n, int) for n in ("p", "unit", "val", "prec")], frozen=True)
Vertex = make_dataclass("Vertex", [(n, int) for n in ("degree", "valuation")], frozen=True)
RootValuation = make_dataclass(
    "RootValuation",
    [(n, int) for n in ("numerator", "denominator", "multiplicity")],
    frozen=True,
)
RESULTS = {Value: Padic, CVertex: Vertex, CRootValuation: RootValuation}
FUNCTION_TABLE = (
    "add:a,b sub:a,b neg:x "
    "mul:a,b div:a,b inverse:x "
    "pow:x,e from_integer:p,n,prec from_rational:p,num,den,prec "
    "digits:x,out from_digits:p,val,digits to_rational:x "
    "mahler_coefficients:values,out mahler_values:coeffs,out roots_mod_p:p,coeffs,out "
    "hensel_lift:p,coeffs,a0,prec hensel_lift_general:p,coeffs,a0,k,prec "
    "simple_roots:p,coeffs,prec,out "
    "newton_polygon:p,coeffs,out root_valuations:p,coeffs,out roots_in_zp:p,coeffs,prec,out "
)
FUNCTIONS: dict[str, str] = {
    item.partition(":")[0]: item.partition(":")[2] for item in FUNCTION_TABLE.split()
}


PART2_TABLE = (
    "sqrt:x is_square:x teichmuller:p,a,prec hilbert_symbol:a,b square_class:x "
    "form_discriminant:diag hasse_invariant:diag is_isotropic:diag "
    "log:x exp:x principal_unit:x unit_power:x,a principal_root:x,n nth_root_count:p,n "
    "is_nth_power:x,n nth_root:x,n valuation:p,n rational_valuation:p,num,den "
    "factorial_valuation:p,n binomial_valuation:p,n,k padic_abs:p,num,den morita_gamma:x "
    "factorial_unit:p,n,prec factorial_padic:p,n,prec binomial_padic:p,n,k,prec"
)
PART2_FUNCTIONS: dict[str, str] = {
    item.partition(":")[0]: item.partition(":")[2] for item in PART2_TABLE.split()
}
PREDICATES = {"is_square", "is_nth_power", "is_isotropic"}


def integer(value: int, kind: type) -> int:
    """Convert exactly; reject values that ctypes would silently wrap.

    Raises:
        OverflowError: The integer does not fit the C argument.

    """
    width = c.sizeof(kind) * 8
    signed = kind(-1).value < 0
    if not -(1 << (width - 1)) * signed <= value < (1 << (width - signed)):
        message = f"integer does not fit {kind.__name__}"
        raise OverflowError(message)
    return value


def convert(value: object, kind: type) -> c.Structure | int:
    """Marshal a scalar, signed int128, or frozen result struct."""
    if kind is Value:
        if not is_dataclass(value) or isinstance(value, type):
            raise TypeError
        fields = astuple(value)
        return Value(
            *starmap(integer, zip(fields, (f[1] for f in Value._fields_), strict=True)),
        )
    if not isinstance(value, int):
        raise TypeError
    if kind is Int128:
        bits = value.to_bytes(16, "little", signed=True)
        return Int128.from_buffer_copy(bits)
    return integer(value, kind)


def result(value: object, *, unsigned: bool = False) -> object:
    """Convert a C result to an immutable Python value."""
    kind = type(value)
    if isinstance(value, Int128):
        return int.from_bytes(bytes(value), "little", signed=not unsigned)
    if isinstance(value, c.Structure) and kind in RESULTS:
        return RESULTS[type(value)](*(getattr(value, f[0]) for f in value._fields_))
    return getattr(value, "value", value)


def factory(name: str, parameters: str) -> Callable:
    """Build a wrapper with a checked public signature and local call storage."""
    names = parameters.split(",")
    signature = Signature([Parameter(n, Parameter.POSITIONAL_OR_KEYWORD) for n in names])
    native = getattr(LIB, "rm_padic_" + name)

    def function(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs).arguments
        wire, outputs = [], []
        types = iter(native.argtypes[:-1])
        for parameter, value in bound.items():
            kind = next(types)
            if parameter == "out":
                element = kind._type_
                buffer = (element * max(1, len(value)))()
                count = c.c_size_t()
                wire.extend((buffer, len(value), c.byref(count)))
                outputs.append((value, buffer, count))
            elif parameter in {"digits", "coeffs", "values", "diag"}:
                element = kind._type_
                buffer = (element * max(1, len(value)))()
                for index, item in enumerate(value):
                    buffer[index] = convert(item, element)
                wire.extend((buffer, len(value)))
                next(types)
            elif kind in {c.POINTER(Value), c.POINTER(Int128)}:
                converted = convert(value, kind._type_)
                wire.append(c.byref(cast("c.Structure", converted)))
            else:
                wire.append(convert(value, kind))
        if not outputs:
            for kind in types:
                output = kind._type_()
                outputs.append(output)
                wire.append(c.byref(output))
        detail = Detail()
        check(native(*wire, c.byref(detail)), detail)
        if "out" in bound:
            target, buffer, count = outputs[0]
            target[: count.value] = [result(buffer[i]) for i in range(count.value)]
            return count.value
        values = tuple(result(v, unsigned=name == "padic_abs") for v in outputs)
        value = values[0] if len(values) == 1 else values
        return bool(value) if name in PREDICATES else value

    function.__name__ = name
    function.__dict__.update(__doc__=f"Call {name}({parameters}).", __signature__=signature)
    function.__doc__ = function.__dict__["__doc__"]
    return function


PUBLIC = {
    name: factory(name, parameters) for name, parameters in (FUNCTIONS | PART2_FUNCTIONS).items()
}
