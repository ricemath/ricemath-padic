"""Fresh oracle points for SVERIF: inputs that are not in tests/fixtures/exact.tsv.

Imports the oracle (tools/oracle/formulas.py) and does not change it. Every value comes
from the oracle; route S must agree with route O where it exists. The crate has no float,
so values are exact text. `--upstream-src PATH` is accepted for route X: no upstream code
of PROVENANCE.md exists for p-adic functions, so the column x is `-`.
"""

import argparse
import datetime
import importlib.metadata
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, os.path.join(ROOT, "tools", "oracle"))
import formulas as F  # noqa: E402

PRIMES = [2, 3, 5, 7, 13, 101, 65537]
BIG = max(n for n in range(F.MAX_MODULUS, F.MAX_MODULUS - 200, -1) if F.is_prime(n))


def show(x):
    """Format a p-adic tuple."""
    return f"{x[0]}:{x[1]}:{x[2]}"


def fixture_keys():
    """The (function, p, args) keys of the fixtures."""
    keys = set()
    with open(os.path.join(ROOT, "tests", "fixtures", "exact.tsv"), encoding="utf-8") as fh:
        for line in fh:
            if line.startswith("#"):
                continue
            f = line.rstrip("\n").split("\t")
            keys.add((f[0], f[2], f[3]))
    return keys


def draw_padic(rng, p):
    """A valid p-adic tuple of prime p."""
    rmax = min(6, F.max_precision(p))
    if rng.random() < 0.08:
        return (rng.randint(-3, 5), 0, 0)
    r = rng.randint(1, rmax)
    m = p**r
    while True:
        u = rng.randrange(1, m)
        if u % p:
            return (rng.randint(-3, 5), u, r)


def run(fn, args_text, call, s_call=None):
    """Return (error, o) of the oracle; check route S."""
    try:
        out = call()
    except F.Fail as e:
        return e.kind, "-"
    if s_call is not None:
        try:
            other = s_call()
        except F.Fail:
            other = None
        if other != out:
            raise SystemExit(f"route S differs: {fn} {args_text}: {out} {other}")
    return "-", out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument("--seed", type=int, default=20261206)
    ap.add_argument("--out", default=os.path.join(ROOT, "tests", "sverif", "generated", "fresh_points.tsv"))
    a = ap.parse_args()
    try:
        mp = importlib.metadata.version("mpmath")
    except importlib.metadata.PackageNotFoundError:
        mp = "none"
    rng = random.Random(a.seed)
    seen = fixture_keys()
    rows = []

    def add(fn, p, args, call, s_call=None):
        key = (fn, str(p), ";".join(args))
        if key in seen:
            return
        seen.add(key)
        err, o = run(fn, key[2], call, s_call)
        if err == "-":
            o = ";".join(str(t) for t in o) if isinstance(o, tuple) and fn == "padic_abs" else (
                show(o) if isinstance(o, tuple) else str(int(o)) if isinstance(o, bool) else str(o))
        rows.append((fn, f"f{len(rows)}", str(p), ";".join(args), err, o, "-"))

    for p in PRIMES + [BIG]:
        big = p == BIG
        for _ in range(4):
            n = rng.choice([rng.randint(-10**6, 10**6), rng.randint(-2**100, 2**100)]) or 7
            add("valuation", p, [str(n)], lambda: F.valuation(p, n), lambda: F.valuation_s(p, n))
            num, den = n, rng.choice([1, 2, 3, 9, 25, 1 << 40]) * rng.choice([1, p, p * p])
            den = den if den < 2**120 else rng.choice([1, 2, 3, p])
            add("rational_valuation", p, [str(num), str(den)], lambda: F.rational_valuation(p, num, den))
            add("padic_abs", p, [str(num), str(den)], lambda: F.padic_abs(p, num, den), lambda: F.padic_abs_s(p, num, den))
            m = rng.choice([rng.randint(0, 5000), p * rng.randint(1, 50), p**2 + rng.randint(-1, 1)])
            m = m if m < 2**63 else rng.randint(0, 5000)
            k = rng.randint(0, m)
            add("factorial_valuation", p, [str(m)], lambda: F.factorial_valuation(p, m), lambda: F.factorial_valuation_s(p, m))
            add("binomial_valuation", p, [str(m), str(k)], lambda: F.binomial_valuation(p, m, k))
            mp_ = F.max_precision(p)
            for prec in (1, max(1, mp_ - 1), mp_, mp_ + 1, rng.randint(1, max(1, mp_))):
                add("from_integer", p, [str(n), str(prec)], lambda: F.from_integer(p, n, prec))
                add("from_rational", p, [str(num), str(den), str(prec)], lambda: F.from_rational(p, num, den, prec), lambda: F.from_rational_s(p, num, den, prec))
        if big:
            continue
        for _ in range(5):
            x, y = draw_padic(rng, p), draw_padic(rng, p)
            xs, ys = show(x), show(y)
            add("add", p, [xs, ys], lambda: F.add(p, x, y), lambda: F.add_s(p, x, y))
            add("sub", p, [xs, ys], lambda: F.add(p, x, F.neg(p, y)))
            add("mul", p, [xs, ys], lambda: F.mul(p, x, y))
            add("div", p, [xs, ys], lambda: F.div(p, x, y))
            add("neg", p, [xs], lambda: F.neg(p, x))
            add("inverse", p, [xs], lambda: F.inverse(p, x))
            for e in (-3, 0, 1, 7, 2**40):
                add("pow", p, [xs, str(e)], lambda: F.power(p, x, e), (lambda: F.power_s(p, x, e)) if abs(e) < 500 else None)
            add("sqrt", p, [xs], lambda: F.sqrt(p, x), lambda: F.sqrt_s(p, x))
            add("is_square", p, [xs], lambda: F.is_square(p, x))
            add("log", p, [xs], lambda: F.log(p, x), lambda: F.log_s(p, x))
            add("exp", p, [xs], lambda: F.exp(p, x), lambda: F.exp_s(p, x))
            add("morita_gamma", p, [xs], lambda: F.morita_gamma(p, x))
            # near the range end of exp: valuation 1 (p = 2) or 1 (odd p) and the units below it.
            e1 = (1 if p > 2 else 2, rng.randrange(1, p) if p > 2 else 1, 1)
            add("exp", p, [show(e1)], lambda: F.exp(p, e1))
            add("exp", p, [show((e1[0] - 1, e1[1], 1))], lambda: F.exp(p, (e1[0] - 1, e1[1], 1)))
            mp_ = F.max_precision(p)
            for prec in (1, mp_, mp_ + 1):
                t = rng.randrange(0, p)
                add("teichmuller", p, [str(t), str(prec)], lambda: F.teichmuller(p, t, prec), lambda: F.teichmuller_s(p, t, prec))
            add("teichmuller", p, [str(p), "2"], lambda: F.teichmuller(p, p, 2))
    date = datetime.date.today().isoformat()
    up = "none" if not a.upstream_src else "path given, no route X"
    with open(a.out, "w", encoding="utf-8") as fh:
        fh.write(f"# generator: tools/sverif/fresh_points.py {date} mpmath {mp} upstream {up}\n")
        fh.write("# columns as tests/fixtures/exact.tsv; x is '-' (no upstream route); every value is exact\n")
        fh.write("function\tcase\tp\targs\terror\to\tx\n")
        for r in rows:
            fh.write("\t".join(r) + "\n")
    print(f"{len(rows)} rows")


if __name__ == "__main__":
    main()
