"""Generate exact factorial data: recursion O, direct factorial/comb S (n <= 20000)."""

import argparse
import math
import pathlib
import platform
from collections.abc import Iterator
from functools import cache

ROOT = pathlib.Path(__file__).resolve().parents[2]
LIMIT = 2**20
NAMES = ("factorial_unit", "factorial_padic", "binomial_padic")


@cache
def prefixes(p: int, prec: int) -> list[int]:
    """Products of integers prime to p in one block (route O)."""
    out = [1]
    for j in range(1, p**prec):
        out.append(out[-1] * (j if j % p else 1) % (p**prec))
    return out


def unit(p: int, n: int, prec: int) -> int:
    """U(n) = W(n) U(n // p), including complete blocks of p**prec."""
    m, result = p**prec, 1
    block = m - 1 if p != 2 or prec == 2 else 1
    prefix = prefixes(p, prec)
    while n:
        result = result * pow(block, n // m, m) * prefix[n % m] % m
        n //= p
    return result


def valuation(p: int, n: int) -> int:
    """Legendre sum with unbounded integers."""
    total = 0
    while n:
        n //= p
        total += n
    return total


def evaluate(name: str, p: int, n: int, k: int, prec: int) -> tuple[str, str]:
    """Validate inputs, compute O, and stop on any disagreement with S."""
    if p < 2 or p > LIMIT or any(p % d == 0 for d in range(2, math.isqrt(p) + 1)):
        return "InvalidInput:p", "-"
    if prec < 1 or prec > 20 or p**prec > LIMIT:
        return "InvalidInput:prec", "-"
    if name == "binomial_padic" and k > n:
        return "InvalidInput:k", "-"
    v = valuation(p, n)
    if name == "binomial_padic":
        v -= valuation(p, k) + valuation(p, n - k)
    if name == "factorial_unit":
        v = 0
    if v > 2**30:
        return "NoValue", "-"
    m = p**prec
    u = unit(p, n, prec)
    if name == "binomial_padic":
        u = u * pow(unit(p, k, prec) * unit(p, n - k, prec), -1, m) % m
    if n <= 20000:
        direct = math.comb(n, k) if name == "binomial_padic" else math.factorial(n)
        exponent = 0
        while direct % p == 0:
            direct //= p
            exponent += 1
        assert direct % m == u, (name, p, n, k, prec)
        assert name == "factorial_unit" or exponent == v
    return "-", f"{v}:{u}:{prec}"


def cases() -> Iterator[tuple[str, int, int, int, int]]:
    """Cover small inputs, every precision, prime powers, large inputs and errors."""
    for p in (2, 3, 5, 7, 101, 1021, 1048573):
        cap = 1
        while p ** (cap + 1) <= LIMIT:
            cap += 1
        for n in range(31):
            yield NAMES[n % 3], p, n, (0, n, n // 2)[n % 3], min(cap, 3)
        for prec in range(1, cap + 1):
            n = p**prec
            yield "factorial_unit", p, n - 1, 0, prec
            yield "factorial_padic", p, n, 0, prec
            yield "binomial_padic", p, n, n // 2, prec
        for n in (10**6, 10**12, 2**64 - 1):
            for name in NAMES:
                yield name, p, n, n // 2, cap
            for k in (0, n):
                yield "binomial_padic", p, n, k, cap
        yield from errors(p, cap)
    for n in (2**30, 2**30 + 2, 2**30 + 3):
        yield "factorial_padic", 2, n, 0, 1


def errors(p: int, cap: int) -> Iterator[tuple[str, int, int, int, int]]:
    """Invalid arguments exercise validation order for every function."""
    for name in NAMES:
        for q, n, k, prec in ((0, 0, 1, 0), (4, 4, 5, 0), (1048583, 0, 1, 0),
                                   (p, 0, 1, 0), (p, 0, 1, cap + 1), (p, 0, 1, 2**32 - 1)):
            yield name, q, n, k, prec
    yield "binomial_padic", p, 0, 1, 1


def main() -> None:
    """Write generated values and provenance header."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    lines = [(f"# generator: tools/oracle/gen_factorial.py 1.0; "
              f"python {platform.python_version()}; date {date}"),
             "# exact rule: equality; O block recursion; S direct factorial/comb for n <= 20000.",
             "function\tp\tn\tk\tprec\terror\to"]
    for name, p, n, k, prec in cases():
        error, value = evaluate(name, p, n, k, prec)
        lines.append(f"{name}\t{p}\t{n}\t{k}\t{prec}\t{error}\t{value}")
    (ROOT / "tests/data/factorial.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
