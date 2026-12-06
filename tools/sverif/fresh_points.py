"""Draw fresh oracle points for SVERIF: inputs that are not in tests/fixtures/exact.tsv.

The oracle is tools/oracle/formulas.py (not changed). Route S must agree with route O where
it exists. The crate has no float, so every value is exact text. The option --upstream-src
is for route X: no upstream p-adic code of PROVENANCE.md exists, so the column x is "-".
"""

import argparse
import datetime
import importlib.metadata
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import formulas  # the oracle

PRIMES = [2, 3, 5, 7, 13, 101, 65537]
BIG = max(
    n
    for n in range(formulas.MAX_MODULUS, formulas.MAX_MODULUS - 200, -1)
    if formulas.is_prime(n)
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


class Rng:
    """A small deterministic generator (a 64-bit linear congruential step)."""

    def __init__(self, seed: int) -> None:
        """Keep the state."""
        self.state = seed

    def below(self, n: int) -> int:
        """Return an integer in 0 .. n-1."""
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) % (
            1 << 64
        )
        high = self.state >> 20
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) % (
            1 << 64
        )
        return ((high << 44) | (self.state >> 20)) % n

    def between(self, lo: int, hi: int) -> int:
        """Return an integer in lo .. hi."""
        return lo + self.below(hi - lo + 1)

    def pick(self, items: list) -> object:
        """Return one item."""
        return items[self.below(len(items))]


def show(x: tuple) -> str:
    """Format a p-adic tuple v:u:r."""
    return f"{x[0]}:{x[1]}:{x[2]}"


def fmt(value: object) -> str:
    """Format an oracle result as a field."""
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
    """Return the (function, p, args) keys of the fixtures."""
    keys = set()
    text = (ROOT / "tests" / "fixtures" / "exact.tsv").read_text(encoding="utf-8")
    for line in text.splitlines():
        if not line.startswith("#"):
            f = line.split("\t")
            keys.add((f[0], f[2], f[3]))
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
    m = rng.pick(
        [rng.between(0, 5000), p * rng.between(1, 50), p * p + rng.between(-1, 1)]
    )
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


def points(seed: int) -> list:
    """Return the rows (function, p, args, error, o)."""
    rng = Rng(seed)
    seen = fixture_keys()
    rows: list = []

    def add(name: str, p: int, args: list, routes: tuple) -> None:
        key = (
            name,
            str(p),
            ";".join(str(a) if not isinstance(a, tuple) else show(a) for a in args),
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
        if p == BIG:
            continue
        for _ in range(5):
            x, y = draw_padic(rng, p), draw_padic(rng, p)
            for name, routes in ONE_FNS.items():
                add(name, p, [x], routes)
            for name, routes in TWO_FNS.items():
                add(name, p, [x, y], routes)
            add(
                "sub",
                p,
                [x, y],
                (lambda q, a, b: formulas.add(q, a, formulas.neg(q, b)), None),
            )
            for e in (-3, 0, 1, 7, 2**40):
                add(
                    "pow",
                    p,
                    [x, e],
                    (formulas.power, formulas.power_s if abs(e) < 500 else None),
                )
            edge = (1 if p > 2 else 2, rng.between(1, p - 1) if p > 2 else 1, 1)
            add("exp", p, [edge], ONE_FNS["exp"])
            add("exp", p, [(edge[0] - 1, edge[1], 1)], ONE_FNS["exp"])
            for prec in (1, formulas.max_precision(p), formulas.max_precision(p) + 1):
                add(
                    "teichmuller",
                    p,
                    [rng.below(p), prec],
                    (formulas.teichmuller, formulas.teichmuller_s),
                )
            add("teichmuller", p, [p, 2], (formulas.teichmuller, None))
    return rows


def main() -> None:
    """Write tests/sverif/generated/fresh_points.tsv."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument("--seed", type=int, default=20261206)
    ap.add_argument(
        "--out", default=str(ROOT / "tests/sverif/generated/fresh_points.tsv")
    )
    a = ap.parse_args()
    try:
        mp = importlib.metadata.version("mpmath")
    except importlib.metadata.PackageNotFoundError:
        mp = "none"
    up = "none" if not a.upstream_src else "path given, no route X"
    date = datetime.datetime.now(tz=datetime.UTC).date().isoformat()
    rows = points(a.seed)
    lines = [
        f"# generator: tools/sverif/fresh_points.py {date} mpmath {mp} upstream {up}",
        "# columns as tests/fixtures/exact.tsv; x is '-' (no upstream route); values are exact",
        "function\tcase\tp\targs\terror\to\tx",
    ]
    lines += [
        f"{r[0]}\tf{i}\t{r[1]}\t{r[2]}\t{r[3]}\t{r[4]}\t-" for i, r in enumerate(rows)
    ]
    Path(a.out).write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{len(rows)} rows")


if __name__ == "__main__":
    main()
