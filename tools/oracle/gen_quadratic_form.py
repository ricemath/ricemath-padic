"""Generate exact forms using Hilbert formulas and independent primitive-vector lifting."""

import argparse
import math
import platform
from functools import cache
from itertools import combinations, product
from pathlib import Path


def split(a: int, p: int) -> tuple[int, int]:
    """Split a nonzero integer into valuation and unit."""
    v = 0
    while a % p == 0:
        a //= p
        v += 1
    return v, a


def hilbert(a: int, b: int, p: int) -> int:
    """Evaluate the integer Hilbert-symbol formula, route O."""
    al, u = split(a, p)
    be, v = split(b, p)
    if p == 2:
        e = (u - 1) // 2 * ((v - 1) // 2) + al * ((v*v - 1) // 8) + be * ((u*u - 1) // 8)
    else:
        e = al * be * ((p - 1) // 2)
        e += be * (pow(u % p, (p - 1) // 2, p) != 1)
        e += al * (pow(v % p, (p - 1) // 2, p) != 1)
    return (-1) ** (e % 2)


def square_class(a: int, p: int) -> int:
    """Choose the prescribed square-class representative."""
    v, u = split(a, p)
    if p == 2:
        return {1: 1, 3: -5, 5: 5, 7: -1}[u % 8] * p ** (v % 2)
    n = next(t for t in range(2, p) if pow(t, (p - 1) // 2, p) != 1)
    return (1 if pow(u % p, (p - 1) // 2, p) == 1 else n) * p ** (v % 2)


@cache
def brute(diag: tuple[int, ...], p: int) -> bool | None:
    """Lift primitive vectors; certify a root by the general Hensel inequality."""
    diag = tuple(u * p**(v % 2) for v, u in (split(a, p) for a in diag))
    vectors = [v for v in product(range(p), repeat=len(diag)) if any(v)]
    modulus = p
    for j in range(1, 8):
        solutions = []
        for v in vectors:
            if sum(a*x*x for a, x in zip(diag, v, strict=True)) % modulus:
                continue
            derivative = min(split(2*a*x, p)[0] for a, x in zip(diag, v, strict=True) if x)
            if j > 2 * derivative:
                return True
            solutions.append(v)
        if not solutions:
            return False
        if len(solutions) * p**len(diag) > 200_000:
            return None
        vectors = [tuple(x + modulus*d for x, d in zip(v, digits, strict=True))
                   for v in solutions for digits in product(range(p), repeat=len(diag))]
        modulus *= p
    return None


def main() -> None:
    """Compare independent routes and write only decided forms and error cases."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    rows, dropped = [], 0
    for p, n in product((2, 3, 5, 7), range(1, 6)):
        if n == 1 and p > 3:
            continue
        diag = tuple((-1)**i * (i + 1 if (i + 1) % p else 1) * p**(i % 3) for i in range(n))
        if n == 4:
            u = next((t for t in range(2, p) if hilbert(t, p, p) == -1), 1)
            diag = (1, 1, 1, 1) if p == 2 else (1, -u, -p, u*p)
        d = square_class(math.prod(diag), p)
        eps = math.prod(hilbert(a, b, p) for a, b in combinations(diag, 2))
        isotropic = {1: False, 2: d == square_class(-1, p),
                     3: hilbert(-1, -d, p) == eps,
                     4: d != 1 or eps == hilbert(-1, -1, p), 5: True}[n]
        symbols = [brute((a, b, -1), p) for a, b in combinations(diag, 2)]
        iso_x = brute(diag, p)
        if iso_x is None or None in symbols:
            dropped += 1
            continue
        eps_x = math.prod(1 if s else -1 for s in symbols)
        # Independent square test: a/d must be a square, after removing even valuation.
        v, u = split(math.prod(diag), p)
        dv, du = split(d, p)
        modulus = p**3
        assert (v - dv) % 2 == 0
        assert any((du*x*x-u) % modulus == 0 for x in range(modulus))
        assert (isotropic, eps) == (iso_x, eps_x), (p, diag)
        encoded = ";".join(f"{v}:{u % p**8}:8@{p}" for v, u in (split(a, p) for a in diag))
        for name, o, x in (("form_discriminant", d, d), ("hasse_invariant", eps, eps_x),
                           ("is_isotropic", str(isotropic).lower(), str(iso_x).lower())):
            rows.append(f"{name}\t{p}\t{encoded}\t-\t{o}\t{x}")
    for name in ("form_discriminant", "hasse_invariant", "is_isotropic"):
        for encoded, error in (("", "InvalidInput:diag"), ("0:1:3@2;0:1:3@3", "InvalidInput:diag"),
                               ("0:0:0", "NoValue"), ("0:1:2", "NoValue"),
                               (";".join(["0:1:3@3"] * 9), "InvalidInput:diag")):
            rows.append(f"{name}\t2\t{encoded}\t{error}\t-\t-")
    header = (f"# gen_quadratic_form.py v1 Python {platform.python_version()} date {args.date}; "
              f"dropped {dropped}; sympy/mpmath unused; O=formulas X=primitive lifts\n")
    out = Path(__file__).resolve().parents[2] / "tests/data/quadratic_form.tsv"
    out.write_text(header + "\n".join(rows) + "\n", encoding="utf-8")
    print(f"{len(rows)} rows; {dropped} undecided forms dropped")


if __name__ == "__main__":
    main()
