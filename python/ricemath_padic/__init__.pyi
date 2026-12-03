# Copyright 2026 Kevin J. Rice

from dataclasses import dataclass
from enum import IntEnum
from typing import Literal, Protocol

class Kind(IntEnum):
    INVALID_INPUT = 1
    NO_VALUE = 2
    NULL_POINTER = 3
    PANIC = 4
    UNKNOWN_ERROR = 5

@dataclass(frozen=True)
class Padic:
    p: int
    unit: int
    val: int
    prec: int

@dataclass(frozen=True)
class Vertex:
    degree: int
    valuation: int

@dataclass(frozen=True)
class RootValuation:
    numerator: int
    denominator: int
    multiplicity: int

class LibraryNotFoundError(OSError): ...

class PadicError(Exception):
    status: int
    kind: Kind
    kind_name: str
    name: str
    reason: str
    position: int | None
    expected: int
    found: int
    index: int
    expected_value: float
    found_value: float

class InvalidInputError(PadicError, ValueError): ...
class NoValueError(PadicError, ArithmeticError): ...
class NullPointerError(PadicError): ...
class PanicError(PadicError): ...
class UnknownError(PadicError): ...

def add(a: Padic, b: Padic) -> Padic: ...
def sub(a: Padic, b: Padic) -> Padic: ...
def neg(x: Padic) -> Padic: ...
def mul(a: Padic, b: Padic) -> Padic: ...
def div(a: Padic, b: Padic) -> Padic: ...
def inverse(x: Padic) -> Padic: ...

class _Power(Protocol):
    def __call__(self, x: Padic, e: int) -> Padic: ...

def __getattr__(name: Literal["pow"]) -> _Power: ...
def from_integer(p: int, n: int, prec: int) -> Padic: ...
def from_rational(p: int, num: int, den: int, prec: int) -> Padic: ...
def digits(x: Padic, out: list[int]) -> int: ...
def from_digits(p: int, val: int, digits: list[int]) -> Padic: ...
def to_rational(x: Padic) -> tuple[int, int]: ...
def mahler_coefficients(values: list[Padic], out: list[Padic]) -> int: ...
def mahler_values(coeffs: list[Padic], out: list[Padic]) -> int: ...
def roots_mod_p(p: int, coeffs: list[int], out: list[int]) -> int: ...
def hensel_lift(p: int, coeffs: list[int], a0: int, prec: int) -> Padic: ...
def hensel_lift_general(p: int, coeffs: list[int], a0: int, k: int, prec: int) -> Padic: ...
def simple_roots(p: int, coeffs: list[int], prec: int, out: list[Padic]) -> int: ...
def newton_polygon(p: int, coeffs: list[int], out: list[Vertex]) -> int: ...
def root_valuations(p: int, coeffs: list[int], out: list[RootValuation]) -> int: ...
def roots_in_zp(p: int, coeffs: list[int], prec: int, out: list[Padic]) -> int: ...

__version__: str

__all__ = [
    "InvalidInputError",
    "Kind",
    "LibraryNotFoundError",
    "NoValueError",
    "NullPointerError",
    "Padic",
    "PadicError",
    "PanicError",
    "RootValuation",
    "UnknownError",
    "Vertex",
    "add",
    "digits",
    "div",
    "from_digits",
    "from_integer",
    "from_rational",
    "hensel_lift",
    "hensel_lift_general",
    "inverse",
    "mahler_coefficients",
    "mahler_values",
    "mul",
    "neg",
    "newton_polygon",
    "pow",
    "root_valuations",
    "roots_in_zp",
    "roots_mod_p",
    "simple_roots",
    "sub",
    "to_rational",
]
