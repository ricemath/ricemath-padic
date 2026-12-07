"""Write the fixtures of ricemath-padic and their MANIFEST.

Run from the repository root with a Python that has sympy (and mpmath, which sympy needs):

    nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/exact.tsv (every result is exact: integers and p-adic values in normal
form) and tests/fixtures/MANIFEST. Stops (exit 1) when route S differs from route O, or when
route X differs from route O, in any row.
"""

import argparse
import hashlib
import heapq
import importlib.util
import pathlib
import platform
import random
import sys
import types
from collections.abc import Callable
from dataclasses import dataclass, field
from importlib import import_module
from itertools import pairwise

# Oracle packages are runtime requirements; the standard-library gate does not need them.
mpmath = import_module("mpmath")
sympy = import_module("sympy")
ntheory = import_module("sympy.ntheory")
multiplicity = ntheory.multiplicity
nthroot_mod = ntheory.nthroot_mod
sqrt_mod = ntheory.sqrt_mod
polynomial_congruence = import_module("sympy.ntheory.residue_ntheory").polynomial_congruence

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
VERSION = "1.0"
SOURCES = ["tools/oracle/formulas.py", "tools/oracle/gen_fixtures.py"]
COLUMNS = ["function", "case", "p", "args", "error", "o", "x"]


class FixtureRandom(random.Random):
    """Keep a reproducible, non-cryptographic stream for fixture sampling."""

    def unit(self, p: int, r: int) -> int:
        """Sample a unit modulo p^r by rejecting multiples of p."""
        while True:
            u = self.randrange(1, p**r)
            if u % p:
                return u


RNG = FixtureRandom(20261201)


def _load(name: str) -> types.ModuleType:
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        msg = f"cannot load {name}.py"
        raise SystemExit(msg)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


F = _load("formulas")

P61 = 2**61 - 1
P62 = int(sympy.prevprime(2**62))
P64 = int(sympy.prevprime(2**64))
NTT = 998244353
P20 = int(sympy.prevprime(2**20))
SMALL = [2, 3, 5, 7, 11, 101]
ALL_P = [*SMALL, 65537, NTT, P61, P62]


@dataclass
class Row:
    """One fixture row."""

    fn: str
    case: str
    p: int
    args: str
    error: str = "-"
    o: str = "-"
    x: str = "-"


ROWS: list[Row] = []
COUNT = {"s": 0, "x": 0}
DENSITY = [1]


@dataclass
class Out:
    """How to print a result and how to compare routes."""

    show: Callable[[object], str]
    extra: list[str] = field(default_factory=list)


def pad(x: tuple[int, int, int], q: int | None = None) -> str:
    """Format a p-adic value as v:u:r (with @q when its prime differs from the row prime)."""
    text = f"{x[0]}:{x[1]}:{x[2]}"
    return text if q is None else f"{text}@{q}"


def show(v: object) -> str:
    """Format a result as its field text: tuples of three are p-adic values, lists join with ;."""
    if isinstance(v, bool):
        return "1" if v else "0"
    if isinstance(v, int):
        return str(v)
    if isinstance(v, tuple) and len(v) == 3:
        return pad(v)
    if isinstance(v, (list, tuple)):
        return ";".join(show(t) for t in v) if v else "-"
    raise TypeError(v)


@dataclass
class Routes:
    """Group the independent oracle callbacks for one fixture row."""

    o: Callable[[], object]
    s: Callable[[], object] | None = None
    x: Callable[[], object] | None = None


def add_row(fn: str, case: str, p: int, args: list[object], routes: Routes) -> None:
    """Run route O (and S and X when given), check them, and keep the row."""
    o, s, x = routes.o, routes.s, routes.x
    arg_text = ";".join(a if isinstance(a, str) else show(a) for a in args) if args else "-"
    try:
        value = o()
    except F.Fail as e:
        ROWS.append(Row(fn, case, p, arg_text, e.kind))
        if s is not None and e.kind == "NoValue":
            try:
                got = s()
            except F.Fail as e2:
                kinds = (e.kind, e2.kind)
            else:
                kinds = None
            if kinds is not None:
                assert kinds[0] == kinds[1], (fn, case, *kinds)
            else:
                msg = f"{fn} {case}: route O fails {e.kind}, route S gives {got}"
                raise SystemExit(msg) from None
        return
    sv = s() if s is not None else None
    if sv is not None:
        if show(sv) != show(value):
            msg = f"{fn} {case}: route O {show(value)} != route S {show(sv)}"
            raise SystemExit(msg)
        COUNT["s"] += 1
    xs = "-"
    xv = x() if x is not None else None
    if xv is not None:
        if show(xv) != show(value):
            msg = f"{fn} {case}: route O {show(value)} != route X {show(xv)}"
            raise SystemExit(msg)
        COUNT["x"] += 1
        xs = show(xv)
    ROWS.append(Row(fn, case, p, arg_text, "-", show(value), xs))


def grid(values: list) -> list:
    """Retain the anchors and bisect integer gaps until the density or domain is full."""
    if DENSITY[0] == 1:
        return values
    if isinstance(values[0], tuple):
        # Densify one coordinate at a time to avoid multiplying Cartesian grids.
        result = list(dict.fromkeys(values))
        for axis in range(len(values[0])):
            coords = grid([v[axis] for v in values])
            for i, coord in enumerate(coords):
                v = list(values[i % len(values)])
                v[axis] = coord
                point = tuple(v)
                if point not in result:
                    result.append(point)
                if len(result) >= DENSITY[0] * len(values):
                    return result
        return result
    points = set(values)
    ordered = sorted(points)
    gaps = [(a - b, a, b) for a, b in pairwise(ordered) if b - a > 1]
    heapq.heapify(gaps)
    while gaps and len(points) < DENSITY[0] * len(values):
        _, a, b = heapq.heappop(gaps)
        mid = (a + b) // 2
        points.add(mid)
        for lo, hi in ((a, mid), (mid, b)):
            if hi - lo > 1:
                heapq.heappush(gaps, (lo - hi, lo, hi))
    return values.copy() + sorted(points.difference(values))


def padic_grid(p: int, values: list[tuple], count: int | None = None) -> list[tuple]:
    """Add normal p-adic inputs between anchor units at their existing precision."""
    if DENSITY[0] == 1:
        return values
    result = values.copy()
    seen = set(values)
    target = (len(values) if count is None else count) * DENSITY[0]
    for v, u, r in values:
        if not u:
            continue
        # Keep valuation and precision fixed; endpoints cover the finite unit domain.
        for unit in grid([1, u, p**r - 1]):
            point = (v, unit, r)
            if unit % p and point not in seen:
                seen.add(point)
                result.append(point)
            if len(result) >= target:
                return result
    return result


def rand_unit(p: int, r: int) -> int:
    """Return a random unit modulo p^r."""
    return RNG.unit(p, r)


def rand_padic(p: int, vmin: int = -5, vmax: int = 8, rmax: int | None = None) -> tuple:
    """Return a random nonzero p-adic value in normal form."""
    top = F.max_precision(p) if rmax is None else min(rmax, F.max_precision(p))
    r = RNG.randint(1, top)
    return (RNG.randint(vmin, vmax), rand_unit(p, r), r)


# ---------------------------------------------------------------- valuation and convert


def valuation_rows() -> None:
    """Rows of the seed module valuation."""
    for p in [2, 3, 5, 7, 97, P61, P64]:
        ns = [1, -1, p, -p, 2**126, -(2**127), 2**127 - 1, 10**38, 3**80, p**2 * 7, 123456789,
              -(p**3) * 11]
        ns = [n for n in grid(ns) if -(2**127) <= n < 2**127]
        for i, n in enumerate(ns):
            add_row("valuation", f"n{i}", p, [n], Routes(lambda p=p, n=n: F.valuation(p, n),
                    lambda p=p, n=n: F.valuation_s(p, n),
                    lambda p=p, n=n: int(multiplicity(p, abs(n)))))
        add_row("valuation", "zero", p, [0], Routes(lambda p=p: F.valuation(p, 0)))
    for bad in [0, 1, 4, 91, 2**64 - 1]:
        add_row("valuation", f"bad_p{bad}", bad, [12], Routes(lambda b=bad: F.valuation(b, 12)))
    for p in [2, 3, 5, 101, P61]:
        cases = [(1, 1), (p * 3, 9), (7, p**3), (-(p**5), 2), (2**126, -(3**70)),
                 (-(2**127), 2**127 - 1), (10**30, 7**40)]
        cases = [(a, b) for a, b in cases if max(abs(a), abs(b)) <= 2**127 and a != 2**127]
        for i, (a, b) in enumerate(grid(cases)):
            add_row("rational_valuation", f"q{i}", p, [a, b],
                    Routes(lambda p=p, a=a, b=b: F.rational_valuation(p, a, b),
                    lambda p=p, a=a, b=b: F.valuation_s(p, a) - F.valuation_s(p, b),
                    lambda p=p, a=a, b=b: int(multiplicity(p, abs(a)))
                    - int(multiplicity(p, abs(b)))))
            add_row("padic_abs", f"q{i}", p, [a, b], Routes(
                    lambda p=p, a=a, b=b: F.padic_abs(p, a, b),
                    lambda p=p, a=a, b=b: F.padic_abs_s(p, a, b)))
        add_row("rational_valuation", "zero_num", p, [0, 5],
                Routes(lambda p=p: F.rational_valuation(p, 0, 5)))
        add_row("rational_valuation", "zero_den", p, [5, 0],
                Routes(lambda p=p: F.rational_valuation(p, 5, 0)))
        add_row("padic_abs", "zero_num", p, [0, 5], Routes(lambda p=p: F.padic_abs(p, 0, 5),
                lambda p=p: F.padic_abs_s(p, 0, 5)))
        add_row("padic_abs", "zero_den", p, [5, 0], Routes(lambda p=p: F.padic_abs(p, 5, 0)))
    add_row("rational_valuation", "bad_p", 9, [3, 1], Routes(lambda: F.rational_valuation(9, 3, 1)))
    add_row("padic_abs", "bad_p", 1, [3, 1], Routes(lambda: F.padic_abs(1, 3, 1)))
    for p in [2, 3, 5, 7, 101, P61, P64]:
        for n in [t for t in grid([0, 1, p - 1, p, p * p, 1000, 2999, 10**18, 2**64 - 1])
                  if t < 2**64]:
            small = n <= 3000
            add_row("factorial_valuation", f"n{n}", p, [n],
                    Routes(lambda p=p, n=n: F.factorial_valuation(p, n),
                    lambda p=p, n=n: F.factorial_valuation_s(p, n),
                    (lambda p=p, n=n: int(multiplicity(p, sympy.factorial(n)))
                     if n > 1 else 0) if small else None))
        for n, k in grid([(10, 3), (2999, 1500), (1000, 0), (1000, 1000), (2**64 - 1, 2**63),
                     (10**18, 5 * 10**17), (p**3, p), (7, 9)]):
            if n >= 2**64:
                continue
            small = n <= 3000 and k <= n
            add_row("binomial_valuation", f"n{n}k{k}", p, [n, k],
                    Routes(lambda p=p, n=n, k=k: F.binomial_valuation(p, n, k),
                    lambda p=p, n=n, k=k: F.binomial_valuation_s(p, n, k),
                    (lambda p=p, n=n, k=k: int(multiplicity(p, sympy.binomial(n, k))))
                    if small else None))
    add_row("factorial_valuation", "bad_p", 15, [100], Routes(
            lambda: F.factorial_valuation(15, 100)))
    add_row("binomial_valuation", "bad_p", 0, [5, 2], Routes(lambda: F.binomial_valuation(0, 5, 2)))


def convert_rows() -> None:
    """Rows of the seed module convert."""
    for p in ALL_P:
        top = F.max_precision(p)
        ints = [1, -1, p, -(p**2) * 3, 2**127 - 1, -(2**127), 10**37 + 3, 0]
        for prec in grid(sorted({1, 2, top // 2 or 1, top})):
            for i, n in enumerate(grid(ints)):
                add_row("from_integer", f"n{i}r{prec}", p, [n, prec],
                        Routes(lambda p=p, n=n, r=prec: F.from_integer(p, n, r),
                        lambda p=p, n=n, r=prec: F.from_rational_s(p, n, 1, r)))
            rats = [(1, 3), (-2, 7), (p, p**3 * 5), (-(2**126), 3**79), (22, 7 * p), (0, 9),
                    (2**127 - 1, -(2**127)), (1, -1)]
            for i, (a, b) in enumerate(grid(rats)):
                if max(a, b) >= 2**127:
                    continue
                add_row("from_rational", f"q{i}r{prec}", p, [a, b, prec],
                        Routes(lambda p=p, a=a, b=b, r=prec: F.from_rational(p, a, b, r),
                        lambda p=p, a=a, b=b, r=prec: F.from_rational_s(p, a, b, r),
                        lambda p=p, a=a, b=b, r=prec: x_from_rational(p, a, b, r)))
        add_row("from_integer", "prec0", p, [5, 0], Routes(lambda p=p: F.from_integer(p, 5, 0)))
        add_row("from_integer", "prec_top", p, [5, top + 1],
                Routes(lambda p=p, t=top: F.from_integer(p, 5, t + 1)))
        add_row("from_rational", "den0", p, [5, 0, 3], Routes(
                lambda p=p: F.from_rational(p, 5, 0, 3)))
        add_row("from_rational", "prec_top", p, [5, 3, top + 1],
                Routes(lambda p=p, t=top: F.from_rational(p, 5, 3, t + 1)))
    add_row("from_integer", "p_above_2^62", P64, [5, 1], Routes(lambda: F.from_integer(P64, 5, 1)))
    add_row("from_integer", "bad_p", 6, [5, 1], Routes(lambda: F.from_integer(6, 5, 1)))
    add_row("from_rational", "bad_p_first", 6, [5, 0, 0], Routes(
            lambda: F.from_rational(6, 5, 0, 0)))


def x_from_rational(p: int, a: int, b: int, r: int) -> tuple:
    """Route X: sympy multiplicity and mod_inverse."""
    if a == 0:
        return (r, 0, 0)
    va, vb = int(multiplicity(p, abs(a))), int(multiplicity(p, abs(b)))
    m = p**r
    u = (a // p**va) * int(sympy.mod_inverse(b // p**vb, m)) % m
    return (va - vb, u, r)


# ---------------------------------------------------------------- arith


def arith_inputs(p: int) -> list[tuple]:
    """Build inputs of the arithmetic rows: random values, hard cases, zeros."""
    top = F.max_precision(p)
    xs = [rand_padic(p) for _ in range(6 * DENSITY[0])]
    xs += [(0, 1, top), (0, p**top - 1, top), (3, 1, 1), (-4, rand_unit(p, top), top),
           (5, 0, 0), (-3, 0, 0), (F.MAX_VALUATION - 70, 1, 1), (-F.MAX_VALUATION, 1, 1)]
    return padic_grid(p, xs, 14)


def arith_rows() -> None:
    """Rows of the row module arith."""
    for p in [2, 3, 5, 7, 101, NTT, P61, P62]:
        xs = arith_inputs(p)
        pairs = [(a, b) for a in xs for b in xs if RNG.random() < 0.05 / DENSITY[0]]
        for a in xs[:4]:
            pairs.append((a, F.neg(p, a)))
            near = F.add(p, a, (a[0] + a[2] - 1, 1, 1)) if a[2] > 1 else a
            pairs.append((a, F.neg(p, near)))
        for i, (a, b) in enumerate(pairs):
            wild = max(abs(a[0]), abs(b[0])) > 1000
            for fn, f, s in [("add", F.add, F.add_s),
                             ("sub", lambda p, a, b: F.add(p, a, F.neg(p, b)),
                              lambda p, a, b: F.add_s(p, a, F.neg(p, b))),
                             ("mul", F.mul, lambda p, a, b: F.mul_s(p, a, b, inverse_b=False)),
                             ("div", F.div, lambda p, a, b: F.mul_s(p, a, b, inverse_b=True))]:
                add_row(fn, f"pair{i}", p, [pad(a), pad(b)],
                        Routes(lambda f=f, p=p, a=a, b=b: f(p, a, b),
                        None if wild else (lambda s=s, p=p, a=a, b=b: s(p, a, b))))
        for i, a in enumerate(xs):
            wild = abs(a[0]) > 1000
            add_row("neg", f"x{i}", p, [pad(a)], Routes(lambda p=p, a=a: F.neg(p, a),
                    None if wild else (lambda p=p, a=a: F.neg_s(p, a))))
            add_row("inverse", f"x{i}", p, [pad(a)], Routes(lambda p=p, a=a: F.inverse(p, a),
                    lambda p=p, a=a: F.mul_s(p, (0, 1, max(a[2], 1)), a, inverse_b=True)))
            for e in grid([0, 2, -3, 7, 10**12, -(2**63)]):
                s = (lambda p=p, a=a, e=e: F.power_s(p, a, e)) if abs(e) <= 64 else None
                add_row("pow", f"x{i}e{e}", p, [pad(a), e], Routes(
                        lambda p=p, a=a, e=e: F.power(p, a, e),
                        s))
    a, b = (0, 1, 3), (0, 1, 3)
    for fn in ["add", "sub", "mul", "div"]:
        add_row(fn, "prime_mismatch", 3, [pad(a), pad(b, 5)], Routes(raise_mismatch))


def raise_mismatch() -> None:
    """Raise the error of two different primes."""
    F.same_prime(3, 5)


# ---------------------------------------------------------------- expansion


def expansion_rows() -> None:
    """Rows of the row module expansion."""
    for p in [2, 3, 5, 7, 101, NTT, P62]:
        xs = arith_inputs(p)[:10] if DENSITY[0] == 1 else arith_inputs(p)
        for i, a in enumerate(xs):
            add_row("digits", f"x{i}", p, [pad(a), a[2]], Routes(
                    lambda p=p, a=a: F.digits(p, a, a[2]),
                    lambda p=p, a=a: digits_s(p, a)))
            if a[2] > 1:
                add_row("digits", f"x{i}_short", p, [pad(a), a[2] - 1],
                        Routes(lambda p=p, a=a: F.digits(p, a, a[2] - 1)))
            if a[1]:
                ds = F.digits(p, a, a[2])
                add_row("from_digits", f"x{i}", p, [a[0], *ds],
                        Routes(lambda p=p, a=a, ds=ds: F.from_digits(p, a[0], ds),
                        lambda a=a: a))
        add_row("from_digits", "leading_zeros", p, [2, 0, 0, 1, p - 1],
                Routes(lambda p=p: F.from_digits(p, 2, [0, 0, 1, p - 1])))
        add_row("from_digits", "all_zero", p, [-3, 0, 0, 0],
                Routes(lambda p=p: F.from_digits(p, -3, [0, 0, 0])))
        add_row("from_digits", "digit_too_big", p, [0, 1, p],
                Routes(lambda p=p: F.from_digits(p, 0, [1, p])))
        top = F.max_precision(p)
        add_row("from_digits", "too_many", p, [0, *([1] * (top + 1))],
                Routes(lambda p=p, t=top: F.from_digits(p, 0, [1] * (t + 1))))
        add_row("from_digits", "val_range", p, [F.MAX_VALUATION + 1, 1],
                Routes(lambda p=p: F.from_digits(p, F.MAX_VALUATION + 1, [1])))
        fracs = [(1, 3), (-2, 7), (22, 7), (355, -113), (1, p + 2), (-99991, 65521),
                 (12345, 678)]
        for prec in grid(sorted({F.max_precision(p) // 3 or 1, F.max_precision(p)})):
            for i, (n, d) in enumerate(grid(fracs)):
                try:
                    a = F.from_rational(p, n, d, prec)
                except F.Fail:
                    continue
                small = p ** a[2] <= 2**32
                add_row("to_rational", f"q{i}r{prec}", p, [pad(a)],
                        Routes(lambda p=p, a=a: F.to_rational(p, a),
                        (lambda p=p, a=a: F.to_rational_s(p, a)) if small else None))
        for i in range(4 * DENSITY[0]):
            a = rand_padic(p, -3, 3, 12 if p < 10 else 2)
            add_row("to_rational", f"rand{i}", p, [pad(a)], Routes(
                    lambda p=p, a=a: F.to_rational(p, a),
                    (lambda p=p, a=a: F.to_rational_s(p, a)) if p ** a[2] <= 2**32 else None))
        add_row("to_rational", "zero", p, [pad((4, 0, 0))],
                Routes(lambda p=p: F.to_rational(p, (4, 0, 0)), lambda: (0, 1)))
    add_row("from_digits", "empty", 5, [0], Routes(lambda: F.from_digits(5, 0, [])))
    add_row("from_digits", "bad_p", 8, [0, 1], Routes(lambda: F.from_digits(8, 0, [1])))
    add_row("to_rational", "too_big", 2, [pad((130, 1, 1))],
            Routes(lambda: F.to_rational(2, (130, 1, 1))))
    add_row("to_rational", "too_small", 2, [pad((-130, 1, 1))],
            Routes(lambda: F.to_rational(2, (-130, 1, 1))))


def digits_s(p: int, a: tuple) -> list[int]:
    """Route S of digits: sympy.digits of the unit, padded with zeros to r digits."""
    if a[1] == 0:
        return []
    ds = [int(t) for t in reversed(sympy.ntheory.digits(a[1], p)[1:])]
    return ds + [0] * (a[2] - len(ds))


# ---------------------------------------------------------------- hensel


POLYS = {
    "x2m2": [-2, 0, 1],
    "x2p1": [1, 0, 1],
    "x3mxm1": [-1, -1, 0, 1],
    "x2mx": [0, -1, 1],
    "double": [1, -2, 1],
    "x5m3": [-3, 0, 0, 0, 0, 1],
    "big_coeffs": [-(2**63), 2**63 - 1, 3, -(2**62)],
    "deg32": [1] + [0] * 31 + [-1],
    "const": [5],
}


def x_poly_roots(p: int, coeffs: list[int], prec: int) -> list[tuple] | None:
    """Route X: sympy polynomial_congruence modulo p^prec, kept where the residue is simple."""
    m = p**prec
    if m > 10**6:
        return None
    xs = sympy.symbols("x")
    expr = sum(c * xs**i for i, c in enumerate(coeffs))
    if sympy.Poly(expr, xs).degree() < 1:
        return []
    roots = polynomial_congruence(expr, m)
    df = F.deriv(coeffs)
    simple = sorted(int(t) for t in roots if F.poly_eval(df, int(t), p) != 0)
    return [F.normalized(p, 0, t, prec) for t in sorted(simple, key=lambda t: t % p)]


def polynomial_grid(polys: dict) -> dict:
    """Densify the constant coefficients of the polynomial grid."""
    if DENSITY[0] > 1:
        for name, c in list(polys.items()):
            anchors = [max(-(2**63), min(c) - 1), c[0], min(2**63 - 1, max(c) + 1)]
            for i, constant in enumerate(grid(anchors)):
                polys[f"{name}_dense{i}"] = [constant, *c[1:]]
    return polys


def hensel_rows() -> None:
    """Rows of the row module hensel."""
    for p in [2, 3, 5, 7, 13, 17, 101, P20]:
        cyclo = [-1] + [0] * (p - 2) + [1] if p <= 31 else None
        polys = dict(POLYS)
        if p == P20:
            polys = {k: polys[k] for k in ("x2m2", "x2p1", "x3mxm1")}
        if cyclo is not None:
            polys["teich"] = cyclo
        polys = polynomial_grid(polys)
        for name, c in polys.items():
            out = len(c) - 1
            add_row("roots_mod_p", name, p, [out, *c],
                    Routes(lambda p=p, c=c, o=out: F.roots_mod_p(p, c, o),
                    (lambda p=p, c=c: roots_mod_p_s(p, c)) if p < 10**4 else None,
                    (lambda p=p, c=c: x_roots_mod_p(p, c)) if p < 10**4 else None))
            for prec in grid(sorted({1, F.max_precision(p)} | ({3} if p < 10**4 else set()))):
                add_row("simple_roots", f"{name}r{prec}", p, [prec, out, *c],
                        Routes(lambda p=p, c=c, r=prec, o=out: F.simple_roots(p, c, r, o),
                        (lambda p=p, c=c, r=prec: simple_roots_s(p, c, r)) if p < 10**4
                        else None,
                        lambda p=p, c=c, r=prec: x_poly_roots(p, c, r)
                        if p**r <= 10**6 else None))
                cands = grid(sorted({0, 1, 2 % p, 3 % p, p - 1}))
                good = [t for t in cands if F.poly_eval(c, t, p) == 0]
                bad = [t for t in cands if t not in good][:1]
                for a0 in good + bad:
                    add_row("hensel_lift", f"{name}a{a0}r{prec}", p, [a0, prec, *c],
                            Routes(lambda p=p, c=c, a=a0, r=prec: F.hensel_lift(p, c, a, r),
                            lambda p=p, c=c, a=a0, r=prec: F.lift_s(p, c, a, r)))
        add_row("roots_mod_p", "zero_poly", p, [2, p, 0, -p],
                Routes(lambda p=p: F.roots_mod_p(p, [p, 0, -p], 2)))
        add_row("roots_mod_p", "out_short", p, [1, -2, 0, 1],
                Routes(lambda p=p: F.roots_mod_p(p, [-2, 0, 1], 1)))
        add_row("simple_roots", "out_short", p, [3, 1, -2, 0, 1],
                Routes(lambda p=p: F.simple_roots(p, [-2, 0, 1], 3, 1)))
        add_row("hensel_lift", "a0_big", p, [p, 3, -2, 0, 1],
                Routes(lambda p=p: F.hensel_lift(p, [-2, 0, 1], p, 3)))
    add_row("roots_mod_p", "empty", 5, [0], Routes(lambda: F.roots_mod_p(5, [], 0)))
    add_row("roots_mod_p", "too_many", 5, [33, *([1] * 34)],
            Routes(lambda: F.roots_mod_p(5, [1] * 34, 33)))
    add_row("roots_mod_p", "p_big", 1048583, [2, -2, 0, 1],
            Routes(lambda: F.roots_mod_p(1048583, [-2, 0, 1], 2)))
    add_row("simple_roots", "p_big", 1048583, [2, 2, -2, 0, 1],
            Routes(lambda: F.simple_roots(1048583, [-2, 0, 1], 2, 2)))
    add_row("simple_roots", "prec0", 7, [0, 2, -2, 0, 1],
            Routes(lambda: F.simple_roots(7, [-2, 0, 1], 0, 2)))
    add_row("hensel_lift", "prec_top", 7, [3, 23, -2, 0, 1],
            Routes(lambda: F.hensel_lift(7, [-2, 0, 1], 3, 23)))
    for p in [P61, P62]:
        add_row("hensel_lift", "x2m4_big_p", p, [2, 1, -4, 0, 1],
                Routes(lambda p=p: F.hensel_lift(p, [-4, 0, 1], 2, 1), lambda: (0, 2, 1)))
        add_row("hensel_lift", "x2m4_big_p_minus", p, [p - 2, 1, -4, 0, 1],
                Routes(
                        lambda p=p: F.hensel_lift(p, [-4, 0, 1], p - 2, 1),
                        lambda p=p: (0, p - 2, 1)))
    add_row("hensel_lift", "bad_p", 4, [1, 2, -1, 1], Routes(
            lambda: F.hensel_lift(4, [-1, 1], 1, 2)))
    add_row("hensel_lift", "empty", 5, [1, 2], Routes(lambda: F.hensel_lift(5, [], 1, 2)))


def simple_roots_s(p: int, c: list[int], r: int) -> list[tuple]:
    """Route S: the digit-by-digit lift of each simple residue."""
    rs = roots_mod_p_s(p, c)
    return [F.lift_s(p, c, t, r) for t in rs if F.poly_eval(F.deriv(c), t, p) != 0]


def roots_mod_p_s(p: int, c: list[int]) -> list[int]:
    """Route S: power sums of each residue (no Horner), NoValue for the zero polynomial."""
    if all(ci % p == 0 for ci in c):
        kind = "NoValue"
        raise F.Fail(kind)
    return [t for t in range(p) if sum(ci * pow(t, i, p) for i, ci in enumerate(c)) % p == 0]


def x_roots_mod_p(p: int, c: list[int]) -> list[int]:
    """Route X: sympy polynomial_congruence modulo p."""
    if all(ci % p == 0 for ci in c):
        kind = "NoValue"
        raise F.Fail(kind)
    xs = sympy.symbols("x")
    expr = sum(ci * xs**i for i, ci in enumerate(c))
    if sympy.Poly(expr, xs).degree() < 1:
        return []
    return sorted(int(t) for t in polynomial_congruence(expr, p))


# ---------------------------------------------------------------- roots


def x_sqrt(p: int, a: tuple) -> tuple:
    """Route X: sympy sqrt_mod with every root, then the root choice of the spec."""
    v, u, r = a
    if p == 2:
        m = 2 ** (r - 1)
        roots = sorted({int(t) % m for t in sqrt_mod(u, 2**r, all_roots=True)})
        return (v // 2, next(t for t in roots if t % 4 == 1), r - 1)
    roots = sorted(int(t) for t in sqrt_mod(u, p**r, all_roots=True))
    return (v // 2, next(t for t in roots if t % p <= (p - 1) // 2), r)


def roots_rows() -> None:
    """Rows of the row module roots."""
    for p in [2, 3, 5, 7, 13, 101, 65537, NTT, P61, P62]:
        top = F.max_precision(p)
        xs = []
        for r in grid(sorted({t for t in (1, 2, 3, top // 2, top) if 1 <= t <= top})):
            for v in grid([0, 2, -4, 1]):
                u = rand_unit(p, r)
                xs.append((v, u * u % p**r if RNG.random() < 0.7 else u, r))
        xs += [(6, 0, 0), (-3, 0, 0), (7, 0, 0), (0, 1, top), (0, p**top - 1, top)]
        if p == 2:
            xs += [(0, 17, 5), (0, 1, 3), (0, 9, 4), (0, 5, 3), (0, 3, 2), (2, 1, 1), (0, 33, 62)]
        for i, a in enumerate(padic_grid(p, xs)):
            m = p ** a[2] if a[1] else 1
            xs_ok = a[1] != 0 and m <= 10**12 and sqrt_ok(p, a)
            add_row("sqrt", f"x{i}", p, [pad(a)], Routes(lambda p=p, a=a: F.sqrt(p, a),
                    lambda p=p, a=a: F.sqrt_s(p, a),
                    (lambda p=p, a=a: x_sqrt(p, a)) if xs_ok else None))
            add_row("is_square", f"x{i}", p, [pad(a)], Routes(lambda p=p, a=a: F.is_square(p, a),
                    lambda p=p, a=a: sqrt_exists(p, a)))
        for a in grid(sorted({0, 1, 2 % p, p - 1, p // 2})):
            for prec in grid(sorted({1, 2, top})):
                small = p <= 1000 and p**prec <= 10**9 and a > 0
                add_row("teichmuller", f"a{a}r{prec}", p, [a, prec],
                        Routes(lambda p=p, a=a, r=prec: F.teichmuller(p, a, r),
                        lambda p=p, a=a, r=prec: F.teichmuller_s(p, a, r),
                        (lambda p=p, a=a, r=prec: x_teich(p, a, r)) if small else None))
        add_row("teichmuller", "a_big", p, [p, 2], Routes(lambda p=p: F.teichmuller(p, p, 2)))
        add_row("teichmuller", "prec_top", p, [1, top + 1],
                Routes(lambda p=p, t=top: F.teichmuller(p, 1, t + 1)))
    add_row("teichmuller", "bad_p", 21, [1, 2], Routes(lambda: F.teichmuller(21, 1, 2)))
    # Explicit row: a grid point of the 10x dense fixtures (odd valuation, p = 2) that the
    # fresh SVERIF points must not repeat.
    a = (-3, 1, 3)
    add_row("sqrt", "odd_v_dense", 2, [pad(a)], Routes(lambda: F.sqrt(2, a),
            lambda: F.sqrt_s(2, a)))
    add_row("is_square", "odd_v_dense", 2, [pad(a)], Routes(lambda: F.is_square(2, a),
            lambda: sqrt_exists(2, a)))


def sqrt_ok(p: int, a: tuple) -> bool:
    """Whether route O of sqrt gives a value."""
    try:
        F.sqrt(p, a)
    except F.Fail:
        return False
    return True


def sqrt_exists(p: int, a: tuple) -> bool:
    """Route S of is_square: whether route S of sqrt finds a root."""
    try:
        F.sqrt_s(p, a)
    except F.Fail:
        if p == 2 and a[1] and a[0] % 2 == 0 and a[2] < 3:
            raise
        return False
    return True


def x_teich(p: int, a: int, r: int) -> tuple:
    """Route X: sympy nthroot_mod(1, p - 1, p^r), the root that is a modulo p."""
    if p == 2:
        return (0, 1, r)
    roots = nthroot_mod(1, p - 1, p**r, all_roots=True)
    return (0, next(int(t) for t in roots if int(t) % p == a), r)


# ---------------------------------------------------------------- logexp and gamma


def logexp_rows() -> None:
    """Rows of the row module logexp."""
    for p in [2, 3, 5, 7, 101, NTT, P61, P62]:
        top = F.max_precision(p)
        one_p = (1 + p) % p**top
        xs = [(0, 1, min(5, top)), (0, p**top - 1, top), (0, one_p, top),
              (3, one_p, top), (-2, rand_unit(p, top), top), (0, 1, 1)]
        xs += [rand_padic(p, -3, 3) for _ in range(5 * DENSITY[0])]
        if p == 2:
            xs += [(0, 3, 2), (0, 5, 3), (0, 2**62 - 1, 62)]
        for i, a in enumerate(padic_grid(p, xs, 14 if p == 2 else 11)):
            add_row("log", f"x{i}", p, [pad(a)], Routes(lambda p=p, a=a: F.log(p, a),
                    lambda p=p, a=a: F.log_s(p, a)))
        add_row("log", "zero", p, [pad((3, 0, 0))], Routes(lambda p=p: F.log(p, (3, 0, 0))))
        t1, t2 = max(1, top - 1), max(1, top - 2)
        es = [(1, 1, t1), (1, rand_unit(p, t1), t1), (2, 1, t2),
              (5, rand_unit(p, 3), 3), (1, 1, 1), (0, 1, 3), (-1, 1, 3), (5, 0, 0), (0, 0, 0),
              (1, 0, 0), (2, 0, 0), (top - 1, 1, 10), (40, 1, 3)]
        es += [(RNG.randint(1, 4), rand_unit(p, max(1, top // 2)), max(1, top // 2))
               for _ in range(3 * DENSITY[0])]
        for i, a in enumerate(padic_grid(p, es, 16)):
            if a[1] and (a[2] < 1 or p ** a[2] > F.MAX_MODULUS):
                continue
            add_row("exp", f"x{i}", p, [pad(a)], Routes(lambda p=p, a=a: F.exp(p, a),
                    lambda p=p, a=a: F.exp_s(p, a)))


def gamma_rows() -> None:
    """Rows of the row module gamma."""
    for p in [2, 3, 5, 7, 11, 101, 1021, P20]:
        cap = F.gamma_prec(p, 99)
        xs = [(0, 1, 1), (0, 2 % p or 1, 1), (0, 1, cap), (1, 1, cap), (0, p - 1, 1),
              (0, 0, 0), (cap, 0, 0), (-1, 1, 3), (0, 1, 30 if p**30 <= F.MAX_MODULUS else 1),
              (2, 0, 0), (1, 0, 0)]
        xs += [(RNG.randint(0, 2), rand_unit(p, cap), cap) for _ in range(3 * DENSITY[0])]
        if p == 2:
            xs += [(0, 1, 2), (0, 3, 2), (0, 5, 3), (0, 7, 3), (1, 1, 1), (0, 1, 2)]
        for i, a in enumerate(padic_grid(p, xs, 20 if p == 2 else 14)):
            if a[1] and p ** a[2] > F.MAX_MODULUS:
                continue
            add_row("morita_gamma", f"x{i}", p, [pad(a)], Routes(
                    lambda p=p, a=a: F.morita_gamma(p, a),
                    lambda p=p, a=a: F.morita_gamma_s(p, a)))
    add_row("morita_gamma", "p_big", 1048583, [pad((0, 1, 1))],
            Routes(lambda: F.morita_gamma(1048583, (0, 1, 1))))


# ---------------------------------------------------------------- output


def sha(path: pathlib.Path) -> str:
    """Return the sha256 of a file."""
    return hashlib.sha256(path.read_bytes()).hexdigest()


def write_exact(date: str, out: pathlib.Path, density: int) -> pathlib.Path:
    """Write exact.tsv."""
    lines = [
        (f"# generator: tools/oracle/gen_fixtures.py {VERSION}; python "
         f"{platform.python_version()}; sympy {sympy.__version__}; mpmath {mpmath.__version__};"
         f" date {date}"),
        f"# file: exact results of every function of the plan; {len(ROWS)} rows",
        ("# p: the prime argument; args: the other arguments in the order of the signature, ';' "
         "between them ('-': none); a p-adic value is v:u:r (the value p^v * u known modulo "
         "p^(v + r), 0 < u < p^r, p does not divide u; the zero known modulo p^a is a:0:0); "
         "v:u:r@q is a value of the prime q"),
        ("# hensel rows: args are the integer arguments first (out length, a0, prec as the "
         "signature orders them) and then the coefficients from x^0 up; digits and "
         "from_digits: the digit list comes last"),
        ("# error: '-' (a value), NoValue or InvalidInput:<name>; o: the route O result, ';' "
         "between values ('-': an empty list); a bool is 0 or 1; a pair is num;den"),
        ("# route O check: the result equals o exactly. Route S (a second method in Python "
         "integers and fractions, or a check of the route O value by its definition) equals o "
         f"in every row where it ran ({COUNT['s']} checks)"),
        ("# x (route X): sympy multiplicity, factorial, binomial, mod_inverse, sqrt_mod, "
         "nthroot_mod, polynomial_congruence ('-': none); it equals o"),
        "\t".join(COLUMNS),
    ]
    if density > 1:
        lines.insert(2, f"# density: {density}")
    lines += ["\t".join([r.fn, r.case, str(r.p), r.args, r.error, r.o, r.x]) for r in ROWS]
    path = out / "exact.tsv"
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return path


def options() -> tuple:
    """Parse arguments and reject dense writes into the checked-in fixtures."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--density", type=int, default=1)
    ap.add_argument("--out", type=pathlib.Path)
    args = ap.parse_args()
    if args.density < 1:
        ap.error("--density must be a positive integer")
    if args.density > 1 and args.out is None:
        ap.error("--out is required with --density > 1")
    out = args.out.resolve() if args.out else FIX
    targets = (out, out / "exact.tsv", out / "MANIFEST")
    if args.density > 1 and any(
            t.resolve() == FIX.resolve() or FIX.resolve() in t.resolve().parents for t in targets):
        ap.error("dense output must be outside tests/fixtures")
    return args, out


def add_dense_rows(density: int, families: tuple) -> None:
    """Retain the baseline and append distinct rows from the expanded grids."""
    if density > 1:
        DENSITY[0] = density
        RNG.seed(20261201)
        baseline = {(r.fn, r.p, r.args) for r in ROWS}
        start = len(ROWS)
        for f in families:
            f()
        dense = ROWS[start:]
        del ROWS[start:]
        for r in dense:
            key = (r.fn, r.p, r.args)
            if key not in baseline:
                r.case += "_dense"
                ROWS.append(r)
                baseline.add(key)


def main() -> int:
    """Generate the fixtures."""
    args, out = options()
    date = args.date
    for p in [*ALL_P, P20, P64, 1048583]:
        assert F.is_prime(p) == bool(sympy.isprime(p)) or p > 10**12
    for n in range(2000):
        assert F.is_prime(n) == bool(sympy.isprime(n))
    families = (valuation_rows, convert_rows, arith_rows, expansion_rows, hensel_rows,
                roots_rows, logexp_rows, gamma_rows)
    for f in families:
        f()
    add_dense_rows(args.density, families)
    for r in ROWS:
        for t in (r.args + ";" + r.o).split(";"):
            if t.count(":") == 2:
                body, _, q = t.partition("@")
                v, u, rr = (int(z) for z in body.split(":"))
                F.check_padic(int(q) if q else r.p, (v, u, rr))
    out.mkdir(parents=True, exist_ok=True)
    path = write_exact(date, out, args.density)
    manifest = [("# sha256 of each fixture file and of the generator sources; rows = data rows "
                 "(0 for a source file). Written by tools/oracle/gen_fixtures.py; checked by "
                 "tools/check_fixtures.py.")]
    fixture_name = str(path) if args.density > 1 else f"tests/fixtures/{path.name}"
    manifest.append(f"{sha(path)}  {len(ROWS)}  {fixture_name}")
    manifest += [f"{sha(ROOT / s)}  0  {s}" for s in SOURCES]
    (out / "MANIFEST").write_text("\n".join(manifest) + "\n", encoding="utf-8")
    by_fn: dict[str, int] = {}
    for r in ROWS:
        by_fn[r.fn] = by_fn.get(r.fn, 0) + 1
    print(f"rows {len(ROWS)}; route S checks {COUNT['s']}; route X checks {COUNT['x']}")
    print(" ".join(f"{k}={v}" for k, v in sorted(by_fn.items())))
    return 0


if __name__ == "__main__":
    sys.exit(main())
