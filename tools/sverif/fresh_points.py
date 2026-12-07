"""Draw fresh oracle points for SVERIF: inputs that are not in tests/fixtures/exact.tsv.

The oracle is tools/oracle/formulas.py (not changed). Route S must agree with route O where
it exists. The crate has no float, so every value is exact text. The option --upstream-src
is for route X: no upstream p-adic code of PROVENANCE.md exists, so the column x is "-".
"""

import argparse
import datetime as dt
import importlib.metadata
import importlib.util
import math
import platform
import sys
from collections.abc import Callable
from itertools import combinations
from pathlib import Path
from types import ModuleType
from typing import TypeVar

ROOT = Path(__file__).resolve().parent.parent.parent
_SPEC = importlib.util.spec_from_file_location(
    "formulas", ROOT / "tools" / "oracle" / "formulas.py"
)
if _SPEC is None or _SPEC.loader is None:
    msg = "cannot load formulas oracle"
    raise ImportError(msg)
formulas = importlib.util.module_from_spec(_SPEC)
sys.modules["formulas"] = formulas
_SPEC.loader.exec_module(formulas)


def load_oracle(name: str) -> ModuleType:
    """Load an existing independent oracle without running its writer."""
    spec = importlib.util.spec_from_file_location(name, ROOT / "tools/oracle" / f"{name}.py")
    if spec is None or spec.loader is None:
        msg = f"cannot load oracle {name}"
        raise ImportError(msg)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


MAHLER = load_oracle("gen_mahler")
GENERAL = load_oracle("gen_general_hensel")
NTH = load_oracle("gen_nth_root")
FORMS = load_oracle("gen_quadratic_form")
ZROOTS = load_oracle("gen_roots_in_zp")
NEWTON = load_oracle("gen_newton")
HILBERT = load_oracle("gen_hilbert")
UNITPOW = load_oracle("gen_unit_power")
FACTORIAL = load_oracle("gen_factorial")

BAD_COEFFS = "InvalidInput:coeffs"
BAD_OUT = "InvalidInput:out"
PRIMES = [2, 3, 5, 7, 13, 101, 65537]
BIG = max(
    n for n in range(formulas.MAX_MODULUS, formulas.MAX_MODULUS - 200, -1) if formulas.is_prime(n)
)
INT_FNS = {
    "valuation": (formulas.valuation, formulas.valuation_s),
    "rational_valuation": (formulas.rational_valuation, None),
    "padic_abs": (formulas.padic_abs, formulas.padic_abs_s),
    "factorial_valuation": (
        formulas.factorial_valuation,
        formulas.factorial_valuation_s,
    ),
    "binomial_valuation": (formulas.binomial_valuation, None),
    "from_integer": (formulas.from_integer, None),
    "from_rational": (formulas.from_rational, formulas.from_rational_s),
}
ONE_FNS = {
    "neg": (formulas.neg, None),
    "inverse": (formulas.inverse, None),
    "sqrt": (formulas.sqrt, formulas.sqrt_s),
    "is_square": (formulas.is_square, None),
    "log": (formulas.log, formulas.log_s),
    "exp": (formulas.exp, formulas.exp_s),
    "morita_gamma": (formulas.morita_gamma, None),
}
TWO_FNS = {
    "add": (formulas.add, formulas.add_s),
    "mul": (formulas.mul, None),
    "div": (formulas.div, None),
}

T = TypeVar("T")
AddPoint = Callable[[str, int, list, tuple], None]


class Rng:
    """A small deterministic generator (a 64-bit linear congruential step)."""

    def __init__(self, seed: int) -> None:
        """Keep the state."""
        self.state = seed

    def below(self, n: int) -> int:
        """Return an integer in 0 .. n-1."""
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) % (1 << 64)
        high = self.state >> 20
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) % (1 << 64)
        return ((high << 44) | (self.state >> 20)) % n

    def between(self, lo: int, hi: int) -> int:
        """Return an integer in lo .. hi."""
        return lo + self.below(hi - lo + 1)

    def pick(self, items: list[T]) -> T:
        """Return one item."""
        return items[self.below(len(items))]


def show(x: tuple) -> str:
    """Format a p-adic tuple v:u:r."""
    return f"{x[0]}:{x[1]}:{x[2]}"


def fmt(value: object) -> str:
    """Format an oracle result as a field."""
    if isinstance(value, list):
        return ";".join(fmt(x) for x in value) or "-"
    if isinstance(value, bool):
        return str(int(value))
    if isinstance(value, tuple) and len(value) == 2:
        return f"{value[0]};{value[1]}"
    if isinstance(value, tuple):
        return show(value)
    return str(value)


def draw_padic(rng: Rng, p: int) -> tuple:
    """Draw a valid p-adic tuple of the prime p."""
    rmax = min(6, formulas.max_precision(p))
    if rng.below(12) == 0:
        return (rng.between(-3, 5), 0, 0)
    r = rng.between(1, rmax)
    while True:
        u = rng.below(p**r)
        if u % p and u:
            return (rng.between(-3, 5), u, r)


def fixture_keys() -> set:
    """Return fixture keys, including the additional data files."""
    keys = set()
    text = (ROOT / "tests" / "fixtures" / "exact.tsv").read_text(encoding="utf-8")
    for line in text.splitlines():
        if not line.startswith("#"):
            f = line.split("\t")
            keys.add((f[0], f[2], f[3]))
    for path in (ROOT / "tests/data").glob("*.tsv"):
        for line in path.read_text(encoding="utf-8").splitlines():
            if line.startswith(("#", "function")):
                continue
            f = line.split("\t")
            if path.stem == "nth_root":
                args = f[4] if f[0] == "nth_root_count" else f"{f[3]};{f[4]}"
                keys.add((f[0], f[2], args))
            elif path.stem == "general_hensel":
                keys.add((f[0], f[2], ";".join([f[3].replace(";", ","), *f[4:7]])))
            elif path.stem == "quadratic_form":
                args = ",".join(x.split("@")[0] for x in f[2].split(";"))
                keys.add((f[0], f[1], args))
            elif path.stem == "mahler":
                keys.add((f[0], f[2], f"{f[3].replace(';', ',')};{f[4]}"))
    return keys


def oracle(name: str, p: int, args: list, routes: tuple) -> tuple[str, str]:
    """Return (error, o) from route O; route S must agree."""
    try:
        out = routes[0](p, *args)
    except formulas.Fail as e:
        return e.kind, "-"
    if routes[1] is not None:
        try:
            other = routes[1](p, *args)
        except formulas.Fail:
            other = None
        if other != out:
            msg = f"route S differs: {name} {p} {args}: {out} {other}"
            raise SystemExit(msg)
    return "-", fmt(out)


def int_args(rng: Rng, p: int, name: str) -> list:
    """Draw the integer arguments of an integer function."""
    n = rng.pick([rng.between(-(10**6), 10**6), rng.between(-(2**100), 2**100)]) or 7
    den = rng.pick([1, 2, 3, 9, 25, 1 << 40]) * rng.pick([1, p, p * p])
    den = den if den < 2**120 else 3
    m = rng.pick([rng.between(0, 5000), p * rng.between(1, 50), p * p + rng.between(-1, 1)])
    m = m if m < 2**63 else rng.between(0, 5000)
    prec = rng.pick(
        [
            1,
            formulas.max_precision(p) - 1,
            formulas.max_precision(p),
            formulas.max_precision(p) + 1,
            rng.between(1, formulas.max_precision(p)),
        ]
    )
    prec = max(prec, 1)
    table = {
        "valuation": [n],
        "rational_valuation": [n, den],
        "padic_abs": [n, den],
        "factorial_valuation": [m],
        "binomial_valuation": [m, rng.between(0, m)],
        "from_integer": [n, prec],
        "from_rational": [n, den, prec],
    }
    return table[name]


def padic_points(rng: Rng, p: int, add: AddPoint) -> None:
    """Draw the p-adic arguments of the prime p and call add for each function."""
    x, y = draw_padic(rng, p), draw_padic(rng, p)
    for name, routes in ONE_FNS.items():
        add(name, p, [x], routes)
    for name, routes in TWO_FNS.items():
        add(name, p, [x, y], routes)
    add("sub", p, [x, y], (lambda q, a, b: formulas.add(q, a, formulas.neg(q, b)), None))
    for e in (-3, 0, 1, 7, 2**40):
        add("pow", p, [x, e], (formulas.power, formulas.power_s if abs(e) < 500 else None))
    edge = (1 if p > 2 else 2, rng.between(1, p - 1) if p > 2 else 1, 1)
    add("exp", p, [edge], ONE_FNS["exp"])
    add("exp", p, [(edge[0] - 1, edge[1], 1)], ONE_FNS["exp"])
    for prec in (1, formulas.max_precision(p), formulas.max_precision(p) + 1):
        add("teichmuller", p, [rng.below(p), prec], (formulas.teichmuller, formulas.teichmuller_s))
    add("teichmuller", p, [p, 2], (formulas.teichmuller, None))


def encode_arg(value: object) -> str:
    """Separate list items by commas and function arguments by semicolons."""
    if isinstance(value, list):
        return ",".join(encode_arg(x) for x in value) or "-"
    return show(value) if isinstance(value, tuple) else str(value)


def general(p: int, c: list, a: int, k: int, r: int) -> tuple:
    """Use exact Newton checked against independent digit refinement."""
    error, residue = GENERAL.reference(p, c, a, k, r)
    if error != "-":
        raise formulas.Fail(error)
    return formulas.normalized(p, 0, int(residue), r)


def nth(p: int, x: tuple, n: int) -> tuple:
    """Use decomposition checked by exhaustive roots, without Rust calls."""
    error, result = NTH.evaluate(p, *x, n)
    if error != "-":
        raise formulas.Fail(error)
    return tuple(map(int, result.split(":")))


def nth_test(p: int, x: tuple, n: int) -> bool:
    """Turn only a missing root into false."""
    try:
        nth(p, x, n)
    except formulas.Fail as error:
        if error.kind != "NoValue":
            raise
        return False
    return True


def form(p: int, xs: list, name: str) -> object:
    """Evaluate determinant, Hasse and dimension rules; certify small forms by lifting."""
    diag = tuple((u if 2 * u < p**r else u - p**r) * p**v for v, u, r in xs)
    d = FORMS.square_class(math.prod(diag), p)
    eps = math.prod(FORMS.hilbert(a, b, p) for a, b in combinations(diag, 2))
    n = len(diag)
    iso = (
        False
        if n == 1
        else d == FORMS.square_class(-1, p)
        if n == 2
        else FORMS.hilbert(-1, -d, p) == eps
        if n == 3
        else d != 1 or eps == FORMS.hilbert(-1, -1, p)
        if n == 4
        else True
    )
    if n <= 3:
        independent = FORMS.brute(diag, p)
        assert independent is not None
        assert iso == independent
    else:
        assert diag[0] == -diag[1]
        assert iso
    return {"form_discriminant": d, "hasse_invariant": eps, "is_isotropic": iso}[name]


def extended_points(rng: Rng, add: AddPoint) -> None:
    """Draw all requested families, including variable dimensions and precisions."""
    for p in (2, 3, 5, 7):
        for _ in range(4):
            a = rng.between(1, p - 1)
            c = [-a - p * rng.between(10, 1000), 1]
            r = rng.between(2, 6)
            add("roots_mod_p", p, [c, 1], (formulas.roots_mod_p, None))
            add("hensel_lift", p, [c, a, r], (formulas.hensel_lift, formulas.lift_s))
            add("simple_roots", p, [c, r, 1], (formulas.simple_roots, None))
            add("hensel_lift_general", p, [[p * x for x in c], a, 1, r], (general, None))
            xs = [draw_padic(rng, p) for _ in range(rng.between(1, 12))]
            for name, forward in (("mahler_coefficients", True), ("mahler_values", False)):
                add(
                    name,
                    p,
                    [xs, len(xs)],
                    (
                        lambda q, ys, _size, f=forward: MAHLER.route_o(q, ys, forward=f),
                        lambda q, ys, _size, f=forward: MAHLER.route_s(q, ys, forward=f),
                    ),
                )
            n = rng.pick([t for t in range(1, 12) if t % p])
            x = (n * rng.between(-2, 2), rng.between(1, p**r - 1), r)
            if x[1] % p:
                for name, route in (("nth_root", nth), ("is_nth_power", nth_test)):
                    add(name, p, [x, n], (route, None))
            for n in range(1, 12):
                if n % p:
                    add("nth_root_count", p, [n], (lambda q, e: math.gcd(e, q - 1), None))
    form_points(rng, add)
    remaining_points(rng, add)


def digits_to_padic(q: int, v: int, *ds: int) -> tuple:
    """Call the oracle from_digits with the digits as a list."""
    return formulas.from_digits(q, v, list(ds))


def hilbert_symbol(q: int, s: tuple, t: tuple) -> int:
    """Return route O of the Hilbert symbol."""
    return HILBERT.hilbert_o(q, s, t)


def unit_power(q: int, s: tuple, t: tuple) -> tuple:
    """Return the oracle power of a principal unit."""
    return UNITPOW.evaluate("unit_power", q, s, t, q)


def zp_roots(p: int, c: list, prec: int, cap: int) -> list:
    """Return the integral roots of route O, or raise the oracle error."""
    error, roots = ZROOTS.oracle(p, c, prec, cap)
    if error != "-":
        raise formulas.Fail(error)
    return roots


def newton_hull(p: int, c: list, size: int) -> str:
    """Return the lower hull points i:v of the nonzero coefficients (route O = route S)."""
    if not any(c):
        raise formulas.Fail(BAD_COEFFS)
    if size < len(c):
        raise formulas.Fail(BAD_OUT)
    pts = [(i, formulas.val_int(p, a)) for i, a in enumerate(c) if a]
    hull = NEWTON.hull_o(pts)
    assert hull == NEWTON.hull_s(pts)
    return ";".join(f"{x}:{y}" for x, y in hull)


def factorial_unit(p: int, n: int, prec: int) -> tuple:
    """Return 0:u:prec by block recursion, checked against the direct factorial."""
    u = FACTORIAL.unit(p, n, prec)
    if n <= 3000:
        direct = math.factorial(n)
        assert direct // p ** formulas.val_int(p, direct) % p**prec == u
    return (0, u, prec)


def unit_draw(rng: Rng, p: int, r: int) -> int:
    """Draw a unit below p^r."""
    while True:
        u = rng.below(p**r)
        if u % p:
            return u


def remaining_points(rng: Rng, add: AddPoint) -> None:
    """Draw digits, rationals, integral roots, polygons, Hilbert symbols, powers, factorials."""
    for p in (2, 3, 5, 7, 13):
        for _ in range(4):
            x = draw_padic(rng, p)
            add("digits", p, [x, x[2]], (formulas.digits, None))
            add("digits", p, [x, max(x[2] - 1, 0)], (formulas.digits, None))
            ds = [rng.below(p) for _ in range(rng.between(1, 8))]
            add(
                "from_digits",
                p,
                [rng.between(-3, 5), *ds],
                (digits_to_padic, None),
            )
            add("from_digits", p, [0, p], (digits_to_padic, None))
            num, den = rng.between(-40, 40), rng.pick([1, 2, 3, 5, 7, 9, 11])
            if den % p and num:
                xr = formulas.from_rational(p, num, den, rng.between(6, 14) if p < 7 else 8)
                xr = (rng.between(-3, 3), xr[1], xr[2])
                add("to_rational", p, [xr], (formulas.to_rational, formulas.to_rational_s))
            add("to_rational", p, [draw_padic(rng, p)], (formulas.to_rational, None))
            prec = rng.between(1, 4 if p < 7 else 2)
            rts = [rng.between(-20, 20) for _ in range(rng.between(1, 3))]
            c = ZROOTS.product(rts)
            add("roots_in_zp", p, [c, prec, len(c) - 1], (zp_roots, None))
            c = [rng.between(-30, 30) for _ in range(rng.between(2, 5))]
            add("roots_in_zp", p, [c, prec, len(c) - 1], (zp_roots, None))
            c = [
                rng.pick([0, rng.between(-1000, 1000), p * rng.between(1, 9)])
                for _ in range(rng.between(1, 9))
            ]
            c = [*c[:-1], c[-1] or 1]
            add("newton_polygon", p, [c, len(c)], (newton_hull, None))
            add("newton_polygon", p, [c, len(c) - 1], (newton_hull, None))
            r = rng.between(3, 5) if p == 2 else rng.between(1, 4)
            a = (rng.between(-3, 3), unit_draw(rng, p, r), r)
            b = (rng.between(-3, 3), unit_draw(rng, p, r), r)
            add("hilbert_symbol", p, [a, b], (hilbert_symbol, None))
            r = rng.between(2, 6)
            m = 4 if p == 2 else p
            xu = (0, 1 + m * rng.below(p**r // m), r)
            au = draw_padic(rng, p) if rng.below(4) else (0, 0, 0)
            au = (abs(au[0]) % 4, au[1], au[2]) if au[1] else au
            add("unit_power", p, [xu, au], (unit_power, None))
            cap = 3 if p < 13 else 2
            for prec in range(1, cap + 1):
                n = rng.pick([rng.between(0, 500), rng.between(0, 10**6), p**prec, p**prec - 1])
                add("factorial_unit", p, [n, prec], (factorial_unit, None))


def form_points(rng: Rng, add: AddPoint) -> None:
    """Draw dimensions one through eight, certifying isotropy independently."""
    for p in (2, 3):
        for n in range(1, 9):
            for _ in range(2):
                diag = [rng.between(1, 50) * rng.pick([-1, 1]) for _ in range(n)]
                if n >= 4:
                    diag[1] = -diag[0]
                xs = [formulas.from_integer(p, x, 8) for x in diag]
                for name in ("form_discriminant", "hasse_invariant", "is_isotropic"):
                    add(name, p, [xs], (lambda q, ys, f=name: form(q, ys, f), None))


def points(seed: int) -> list:
    """Return the rows (function, p, args, error, o)."""
    rng = Rng(seed)
    seen = fixture_keys()
    rows: list = []

    def add(name: str, p: int, args: list, routes: tuple) -> None:
        key = (
            name,
            str(p),
            ";".join(encode_arg(a) for a in args),
        )
        if key in seen:
            return
        seen.add(key)
        err, o = oracle(name, p, args, routes)
        rows.append((name, str(p), key[2], err, o))

    for p in [*PRIMES, BIG]:
        for _ in range(4):
            for name, routes in INT_FNS.items():
                for _ in range(2 if name.startswith("from_") else 1):
                    add(name, p, int_args(rng, p, name), routes)
        if p != BIG:
            for _ in range(5):
                padic_points(rng, p, add)
    extended_points(rng, add)
    return rows


def package_version(name: str) -> str:
    """Record an optional oracle package without importing its code."""
    try:
        return importlib.metadata.version(name)
    except importlib.metadata.PackageNotFoundError:
        return "none"


def main() -> None:
    """Write tests/sverif/generated/fresh_points.tsv."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument("--seed", type=int, default=20261206)
    ap.add_argument("--out", default=str(ROOT / "tests/sverif/generated/fresh_points.tsv"))
    a = ap.parse_args()
    mp, sp = package_version("mpmath"), package_version("sympy")
    up = "none" if not a.upstream_src else "path given, no route X"
    date = dt.datetime.now(tz=dt.UTC).date().isoformat()
    rows = points(a.seed)
    lines = [
        (
            f"# generator: tools/sverif/fresh_points.py v2 {date} "
            f"Python {platform.python_version()} sympy {sp} mpmath {mp} "
            f"upstream {up} seed {a.seed}"
        ),
        "# columns as tests/fixtures/exact.tsv; x is '-' (no upstream route); values are exact",
        "function\tcase\tp\targs\terror\to\tx",
    ]
    lines += [f"{r[0]}\tf{i}\t{r[1]}\t{r[2]}\t{r[3]}\t{r[4]}\t-" for i, r in enumerate(rows)]
    Path(a.out).write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{len(rows)} rows")


if __name__ == "__main__":
    main()
