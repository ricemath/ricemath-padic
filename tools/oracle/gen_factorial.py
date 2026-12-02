"""Generate exact factorial data: recursion O, direct factorial/comb S (n <= 20000)."""

import argparse
import math
import pathlib
import platform
import sys
from functools import cache
from importlib import import_module

ROOT = pathlib.Path(__file__).resolve().parents[2]
LIMIT = 2**20
NAMES = ("factorial_unit", "factorial_padic", "binomial_padic")
sys.path.insert(0, str(ROOT / "tools/oracle"))
F = import_module("formulas")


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


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    cases = []
    for p in (2, 3, 5, 7, 101, 1021, 1048573):
        cap = 1
        while p ** (cap + 1) <= LIMIT:
            cap += 1
        cases.extend((NAMES[n % 3], p, n, (0, n, n // 2)[n % 3], min(cap, 3))
                     for n in range(31))
        for prec in range(1, cap + 1):
            n = p**prec
            cases.extend((("factorial_unit", p, n - 1, 0, prec),
                          ("factorial_padic", p, n, 0, prec),
                          ("binomial_padic", p, n, n // 2, prec)))
        for n in (10**6, 10**12, 2**64 - 1):
            cases.extend((name, p, n, n // 2, cap) for name in NAMES)
            cases.extend(("binomial_padic", p, n, k, cap) for k in (0, n))
        for name in NAMES:
            for q, n, k, prec in ((0, 0, 1, 0), (4, 4, 5, 0), (1048583, 0, 1, 0),
                                 (p, 0, 1, 0), (p, 0, 1, cap + 1), (p, 0, 1, 2**32 - 1)):
                cases.append((name, q, n, k, prec))
        cases.append(("binomial_padic", p, 0, 1, 1))
    cases.extend(("factorial_padic", 2, n, 0, 1) for n in (2**30, 2**30 + 2, 2**30 + 3))
    lines = [(f"# generator: tools/oracle/gen_factorial.py 1.0; "
              f"python {platform.python_version()}; date {date}"),
             "# exact rule: equality; O block recursion; S direct factorial/comb for n <= 20000.",
             "function\tp\tn\tk\tprec\terror\to"]
    for name, p, n, k, prec in cases:
        error, value = "-", "-"
        try:
            F.check_p(p)
            for argument, invalid in (("p", p > LIMIT),
                                      ("prec", prec < 1 or prec > 20 or p**prec > LIMIT),
                                      ("k", name == "binomial_padic" and k > n)):
                if invalid:
                    raise F.invalid(argument)
            v = 0 if name == "factorial_unit" else (
                F.binomial_valuation(p, n, k) if name == "binomial_padic"
                else F.factorial_valuation(p, n))
            if v > 2**30:
                raise F.no_value()
            m = p**prec
            u = unit(p, n, prec)
            if name == "binomial_padic":
                u = u * pow(unit(p, k, prec) * unit(p, n - k, prec), -1, m) % m
            if n <= 20000:
                direct = math.comb(n, k) if name == "binomial_padic" else math.factorial(n)
                exponent = F.val_int(p, direct)
                assert direct // p**exponent % m == u, (name, p, n, k, prec)
                assert name == "factorial_unit" or exponent == v
            value = f"{v}:{u}:{prec}"
        except F.Fail as failure:
            error = failure.kind
        lines.append(f"{name}\t{p}\t{n}\t{k}\t{prec}\t{error}\t{value}")
    (ROOT / "tests/data/factorial.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")
