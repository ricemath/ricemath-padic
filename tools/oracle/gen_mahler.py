"""Write tests/data/mahler.tsv, the rows of the Mahler functions of ricemath-padic.

Run from the repository root:

    nice -n 10 python3 -I tools/oracle/gen_mahler.py --date YYYY-MM-DD

Route O follows the in-place difference loops with add and neg of formulas.py (read only).
Route S computes a_k = sum (-1)^(k-j) C(k, j) f(j) in exact fractions, reduced at the end.
The generator stops (exit 1) when route S differs from route O in any row.
"""

import argparse
import importlib.util
import pathlib
import platform
import random
import sys
import types
from fractions import Fraction
from math import comb

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
OUT = ROOT / "tests" / "data" / "mahler.tsv"
VERSION = "1.0"
RNG = random.Random(20261201)  # noqa: S311 - fixed seed, not cryptography
PRIMES = [2, 3, 5, 7, 101]
Value = tuple[int, int, int]


def _load(name: str) -> types.ModuleType:
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        msg = f"cannot load {name}.py"
        raise SystemExit(msg)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


F = _load("formulas")


def checked_add(p: int, a: Value, b: Value) -> Value:
    """Route O add; NoValue where the crate refuses a modulus above 2^62."""
    big_a = min(F.abs_prec(a), F.abs_prec(b))
    w = min(a[0], b[0])
    if w < big_a and p ** (big_a - w) > F.MAX_MODULUS:
        raise F.no_value()
    return F.add(p, a, b)


def route_o(p: int, xs: list[Value], *, forward: bool) -> list[Value]:
    """Run the in-place loops of the crate with Python integers."""
    out = list(xs)
    n = len(out)
    if forward:
        for k in range(1, n):
            for j in range(n - 1, k - 1, -1):
                out[j] = checked_add(p, out[j], F.neg(p, out[j - 1]))
    else:
        for k in range(n - 1, 0, -1):
            for j in range(k, n):
                out[j] = checked_add(p, out[j], out[j - 1])
    return out


def route_s(p: int, xs: list[Value], *, forward: bool) -> list[Value]:
    """Binomial sums in exact fractions, reduced at the end."""
    out = []
    for k in range(len(xs)):
        big_a = min(F.abs_prec(x) for x in xs[: k + 1])
        total = Fraction(0)
        for j in range(k + 1):
            sign = (-1) ** (k - j) if forward else 1
            u, v = xs[j][1], xs[j][0]
            total += sign * comb(k, j) * Fraction(u) * Fraction(p) ** v
        out.append(F.reduce_fraction(p, total, big_a))
    return out


def show(x: Value) -> str:
    """Print the field v:u:r."""
    return f"{x[0]}:{x[1]}:{x[2]}"


def integer(p: int, n: int, prec: int) -> Value:
    """Build the integer n known modulo p^prec."""
    return F.from_integer(p, n, prec)


def random_value(p: int) -> Value:
    """Draw a valid value, with a valuation from -3 to 3 and a small precision."""
    top = min(F.max_precision(p), 6)
    prec = RNG.randint(1, top)
    return F.normalized(p, RNG.randint(-3, 3), RNG.randrange(p**prec), prec)


def cases() -> list[tuple[str, int, list[Value], int, str | None]]:
    """Build the inputs: (case, p, values, out length, error)."""
    rows: list[tuple[str, int, list[Value], int, str | None]] = []
    for p in PRIMES:
        prec = min(F.max_precision(p), 12)
        sizes = [1, 2, 3, 5, 8, 17, 33, 64]
        for n in sizes:
            deg = RNG.randint(0, 5)
            coef = [RNG.randint(-9, 9) for _ in range(deg + 1)]
            ys = [sum(c * j**i for i, c in enumerate(coef)) for j in range(n)]
            rows.append((f"poly{deg}", p, [integer(p, y, prec) for y in ys], n, None))
        rows.extend(("zeros", p, [integer(p, 0, prec)] * n, n, None) for n in [1, 4, 10, 40])
        rows.extend(
            ("binomial", p, [integer(p, comb(j, 2), prec) for j in range(n)], n, None)
            for n in [2, 6, 16]
        )
        rows.extend(
            ("mixed", p, [random_value(p) for _ in range(n)], n + 2, None) for n in [1, 3, 7, 20]
        )
        rows.append(("wide", p, [random_value(p) for _ in range(64)], 64, None))
        rows.append(("short-out", p, [integer(p, j, 3) for j in range(4)], 3, "InvalidInput:out"))
        rows.append(("too-many", p, [integer(p, 1, 3)] * 65, 65, "InvalidInput:values"))
        rows.append(("empty", p, [], 4, "InvalidInput:values"))
        rows.append(("both", p, [], 0, "InvalidInput:values"))
        other = 3 if p != 3 else 5
        mixed_primes = [integer(p, 1, 2), integer(p, 2, 2)]
        rows.append(("two-primes", p, mixed_primes, 2, "InvalidInput:values"))
        rows.append(("two-primes-short", p, mixed_primes, 1, "InvalidInput:values"))
        rows.append(("other-prime", other, [integer(other, 1, 2)], 1, None))
    return rows


def run(p: int, xs: list[Value], error: str | None, *, forward: bool) -> tuple:
    """Return (error, o) for one row; stop when route S differs from route O."""
    if error:
        return error, "-"
    try:
        o = route_o(p, xs, forward=forward)
    except F.Fail as fail:
        return fail.kind, "-"
    if route_s(p, xs, forward=forward) != o:
        print("route S differs from route O", p, xs, file=sys.stderr)
        raise SystemExit(1)
    return "-", ";".join(show(x) for x in o)


def main() -> int:
    """Write the file."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    lines = [
        (
            f"# generator: tools/oracle/gen_mahler.py {VERSION}; "
            f"python {platform.python_version()}; date {date}"
        ),
        "# exact rule: every result is exact; a row passes when the printed fields are equal.",
        (
            "# route O: in-place difference loops with add and neg of formulas.py;"
            " route S: a_k = sum (-1)^(k-j) C(k, j) f(j) in fractions, reduced at the end."
        ),
        (
            "# fields v:u:r of the row prime; args list is `;`-separated, `-` is empty;"
            " error is NoValue or InvalidInput:<name>."
        ),
        "function\tcase\tp\tout_len\targs\terror\to",
    ]
    for name, forward in [("mahler_coefficients", True), ("mahler_values", False)]:
        for case, p, xs, out_len, error in cases():
            err = error
            if err and name == "mahler_values" and err == "InvalidInput:values":
                err = "InvalidInput:coeffs"
            err, o = run(p, xs, err, forward=forward)
            args = ";".join(show(x) for x in xs) or "-"
            if case.startswith("two-primes"):
                args = f"{show(xs[0])};{show(xs[1])}@{5 if p == 3 else 3}"
            lines.append(f"{name}\t{case}\t{p}\t{out_len}\t{args}\t{err}\t{o}")
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"wrote {len(lines) - 5} rows")
    return 0


if __name__ == "__main__":
    sys.exit(main())
