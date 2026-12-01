"""Generator of tests/data/hilbert.tsv: Hilbert symbols and square classes in Q_p.

Route O: the formula of the stub doc. Route S: the product formula over 2, the odd primes
of a*b and infinity (for the symbol); brute-force square classes modulo p^3 or 2^5 (for the
class). Route X: sympy legendre_symbol, odd p only. The generator stops on a difference.
Nothing here imports the crate. Usage: python3 -I tools/oracle/gen_hilbert.py --date YYYY-MM-DD
"""

import argparse
import math
import platform
import sys
from fractions import Fraction
from pathlib import Path

try:
    import sympy
    from sympy import legendre_symbol
except ImportError:  # route X cannot run; the header says so
    sympy = None

PRIMES = [2, 3, 5, 7, 11, 101, 65537, 2**61 - 1]
OUT = Path(__file__).resolve().parent.parent.parent / "tests" / "data" / "hilbert.tsv"  # noqa
RULE = (
    "p odd: (-1)^(al be (p-1)/2) (u/p)^be (v/p)^al; "
    "p = 2: (-1)^(eps(u) eps(v) + al om(v) + be om(u)), "
    "eps(t) = (t-1)/2, om(t) = (t^2-1)/8 mod 2; square class: p odd one of 1, n, p, n p "
    "(n the least non-residue), p = 2 one of +-1, +-5, +-2, +-10"
)


class SplitMix64:
    """Deterministic integer generator (SplitMix64) with the four methods the script uses."""

    MASK = (1 << 64) - 1

    def __init__(self, seed: int) -> None:
        """Start the sequence at the given seed."""
        self.state = seed & self.MASK

    def next64(self) -> int:
        """Return the next 64-bit output."""
        self.state = (self.state + 0x9E3779B97F4A7C15) & self.MASK
        z = self.state
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & self.MASK
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & self.MASK
        return z ^ (z >> 31)

    def randrange(self, start: int, stop: int) -> int:
        """Return an integer in [start, stop)."""
        if stop <= start:
            raise ValueError
        return start + self.next64() % (stop - start)

    def randint(self, a: int, b: int) -> int:
        """Return an integer in [a, b]."""
        return self.randrange(a, b + 1)

    def choice(self, seq: list) -> object:
        """Return an element of the non-empty sequence seq."""
        return seq[self.randrange(0, len(seq))]


def sgn(e: int) -> int:
    """(-1)^e for any integer e (negative included)."""
    return -1 if e % 2 else 1


def euler(t: int, p: int) -> int:
    """Legendre symbol of t modulo the odd prime p by Euler's criterion."""
    return 1 if pow(t % p, (p - 1) // 2, p) == 1 else -1


def hilbert_o(p: int, a: tuple, b: tuple) -> int:
    """Route O: the formula on (v, u, r) values."""
    (al, u, _), (be, v, _) = a, b
    if p == 2:
        def eps(t: int) -> int:
            return ((t - 1) // 2) % 2

        def om(t: int) -> int:
            return ((t * t - 1) // 8) % 2

        return sgn(eps(u) * eps(v) + al * om(v) + be * om(u))
    sign = sgn(al * be * ((p - 1) // 2))
    return sign * euler(u, p) ** (be % 2) * euler(v, p) ** (al % 2)


def val_unit(q: int, x: Fraction) -> tuple:
    """Valuation of the nonzero rational x at q and its unit part as a pair (num, den)."""
    n, d, k = x.numerator, x.denominator, 0
    while n % q == 0:
        n //= q
        k += 1
    while d % q == 0:
        d //= q
        k -= 1
    return k, n, d


def hilbert_local(q: int, a: Fraction, b: Fraction) -> int:
    """Return the symbol at a prime q of two nonzero rationals, from the same formula."""
    (al, an, ad), (be, bn, bd) = val_unit(q, a), val_unit(q, b)
    m = 8 if q == 2 else q
    u, v = an * pow(ad, -1, m) % m, bn * pow(bd, -1, m) % m
    return hilbert_o(q, (al, u, 3), (be, v, 3))


def is_prime(n: int) -> bool:
    """Miller-Rabin with fixed bases (exact below 3.3e24)."""
    if n < 2:
        return False
    for q in (2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37):
        if n % q == 0:
            return n == q
    d, s = n - 1, 0
    while d % 2 == 0:
        d //= 2
        s += 1
    for a in (2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37):
        x = pow(a, d, n)
        if x in (1, n - 1):
            continue
        for _ in range(s - 1):
            x = x * x % n
            if x == n - 1:
                break
        else:
            return False
    return True


def factorint(n: int) -> set:
    """Return the prime divisors of n > 0 (trial division, then Pollard rho)."""
    found, todo = set(), [n]
    for q in range(2, 1000):
        while todo[0] % q == 0:
            found.add(q)
            todo[0] //= q
    while todo:
        m = todo.pop()
        if m == 1:
            continue
        if is_prime(m):
            found.add(m)
            continue
        c = 1
        while True:
            x = y = 2
            d = 1
            while d == 1:
                x = (x * x + c) % m
                y = (y * y + c) % m
                y = (y * y + c) % m
                d = math.gcd(abs(x - y), m)
            if d != m:
                todo += [d, m // d]
                break
            c += 1
    return found


def primes_of(x: Fraction, p: int) -> set:
    """Return the odd primes other than p dividing the numerator or denominator."""
    _, n, d = val_unit(p, x)
    found = factorint(abs(n)) | factorint(d)
    found.discard(2)
    return found


def hilbert_s(p: int, a: Fraction, b: Fraction) -> int:
    """Route S: the product formula, the symbols at every place except p multiplied."""
    places = ({2} | primes_of(a, p) | primes_of(b, p)) - {p}
    result = -1 if a < 0 and b < 0 else 1
    for q in places:
        result *= hilbert_local(q, a, b)
    return result


def global_value(p: int, v: int, u: int, r: int, *, negative: bool) -> Fraction:
    """Return a rational with the p-adic class p^v * u (u or u - p^r is the integer unit)."""
    return Fraction(p) ** v * (u - p**r if negative else u)


def square_o(p: int, v: int, u: int) -> int:
    """Route O: the class representative."""
    if p == 2:
        cls = {1: 1, 3: -5, 5: 5, 7: -1}[u % 8]
        return cls * 2 if v % 2 else cls
    n = 2
    while euler(n, p) != -1:
        n += 1
    cls = n if euler(u, p) == -1 else 1
    return cls * p if v % 2 else cls


def square_s(p: int, v: int, u: int) -> int | None:
    """Route S: brute-force square classes modulo p^3 (p <= 101) or 2^5."""
    if p > 101:
        return None
    m = 32 if p == 2 else p**3
    squares = {t * t % m for t in range(m) if t % p}
    reps = [1, -1, 5, -5] if p == 2 else [1, next(n for n in range(2, p) if euler(n, p) == -1)]
    (cls,) = [c for c in reps if u * c % m in squares]
    return cls * (2 if p == 2 else p) if v % 2 else cls


def square_x(p: int, v: int, u: int) -> int | None:
    """Route X: sympy legendre_symbol for the odd primes."""
    if sympy is None or p == 2:
        return None
    n = next(n for n in range(2, p) if legendre_symbol(n, p) == -1)
    cls = n if legendre_symbol(u % p, p) == -1 else 1
    return cls * p if v % 2 else cls


def hilbert_x(p: int, a: tuple, b: tuple) -> int | None:
    """Route X: the formula with sympy legendre_symbol, odd p."""
    if sympy is None or p == 2:
        return None
    (al, u, _), (be, v, _) = a, b
    sign = sgn(al * be * ((p - 1) // 2))
    return sign * legendre_symbol(u % p, p) ** (be % 2) * legendre_symbol(v % p, p) ** (al % 2)


def fmt(t: tuple, q: int | None = None) -> str:
    """Return the text v:u:r of a value (with @q for another prime)."""
    return f"{t[0]}:{t[1]}:{t[2]}" + (f"@{q}" if q else "")


def make_unit(rng: SplitMix64, p: int, r: int) -> int:
    """Return a unit below p^r, small enough to factor for the big primes."""
    cap = min(2**40, p**r)
    while True:
        u = rng.randrange(1, cap)
        if u % p:
            return u


def main() -> None:
    """Write the file."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    date = ap.parse_args().date
    rng = SplitMix64(20261201)
    rows, checks = [], {"S": 0, "X": 0}
    for p in PRIMES:
        rs = [1, 2, 3, 4, 5] if p == 2 else ([1] if p > 2**32 else [1, 2, 3])
        good = [r for r in rs if (p == 2 and r >= 3) or p != 2]

        def val(r: int, p: int = p) -> tuple:
            return (rng.randint(-3, 3), make_unit(rng, p, r), r)

        n_sym = 30 if p < 100 else 20
        for i in range(n_sym):
            a, b = val(rng.choice(good)), val(rng.choice(good))
            neg = rng.randint(0, 1) == 1, rng.randint(0, 1) == 1
            o = hilbert_o(p, a, b)
            s = hilbert_s(
                p,
                global_value(p, a[0], a[1], a[2], negative=neg[0]),
                global_value(p, b[0], b[1], b[2], negative=neg[1]),
            )
            x = hilbert_x(p, a, b)
            checks["S"] += 1
            if s != o or x not in (None, o):
                sys.exit(f"difference: hilbert p={p} {a} {b}: o={o} s={s} x={x}")
            checks["X"] += x is not None
            rows.append(
                (
                    "hilbert_symbol",
                    f"h{i}",
                    p,
                    f"{fmt(a)};{fmt(b)}",
                    "-",
                    str(o),
                    str(s),
                    "-" if x is None else str(x),
                )
            )
        for i in range(14):
            a = val(rng.choice(good))
            o, s, x = square_o(p, a[0], a[1]), square_s(p, a[0], a[1]), square_x(p, a[0], a[1])
            if s not in (None, o) or x not in (None, o):
                sys.exit(f"difference: square p={p} {a}: o={o} s={s} x={x}")
            checks["S"] += s is not None
            checks["X"] += x is not None
            rows.append(
                (
                    "square_class",
                    f"c{i}",
                    p,
                    fmt(a),
                    "-",
                    str(o),
                    "-" if s is None else str(s),
                    "-" if x is None else str(x),
                )
            )
        # error rows
        unit = (0, 1, 3 if p == 2 else 1)
        other = 3 if p != 3 else 5
        zero = (2, 0, 0)
        rows.append(
            (
                "hilbert_symbol",
                "prime_mismatch",
                p,
                f"{fmt(unit)};{fmt(unit, other)}",
                "InvalidInput:b",
                "-",
                "-",
                "-",
            )
        )
        rows.append(
            ("hilbert_symbol", "zero_a", p, f"{fmt(zero)};{fmt(unit)}", "NoValue", "-", "-", "-")
        )
        rows.append(
            ("hilbert_symbol", "zero_b", p, f"{fmt(unit)};{fmt(zero)}", "NoValue", "-", "-", "-")
        )
        rows.append(("square_class", "zero", p, fmt(zero), "NoValue", "-", "-", "-"))
        if p == 2:
            for r in (1, 2):
                low = (rng.randint(-3, 3), make_unit(rng, 2, r), r)
                rows.append(
                    (
                        "hilbert_symbol",
                        f"low_a{r}",
                        p,
                        f"{fmt(low)};{fmt(unit)}",
                        "NoValue",
                        "-",
                        "-",
                        "-",
                    )
                )
                rows.append(
                    (
                        "hilbert_symbol",
                        f"low_b{r}",
                        p,
                        f"{fmt(unit)};{fmt(low)}",
                        "NoValue",
                        "-",
                        "-",
                        "-",
                    )
                )
                rows.append(("square_class", f"low{r}", p, fmt(low), "NoValue", "-", "-", "-"))
    xv = sympy.__version__ if sympy else "not installed (route X did not run)"
    head = [
        (
            "# generator: tools/oracle/gen_hilbert.py 1.0; "
            f"python {platform.python_version()}; sympy {xv}; date {date}"
        ),
        f"# file: Hilbert symbols and square classes; {len(rows)} rows",
        f"# rule: {RULE}",
        (
            "# args: v:u:r values (the value p^v u modulo p^(v+r)); v:u:r@q is a value of "
            "the prime q; error: '-', NoValue or InvalidInput:<name>"
        ),
        (
            "# o: route O; s: route S (product formula, brute-force classes; "
            f"{checks['S']} checks); x: route X (sympy legendre_symbol; "
            f"{checks['X']} checks); '-': none"
        ),
        "function\tcase\tp\targs\terror\to\ts\tx",
    ]
    OUT.write_text("\n".join(head + ["\t".join(map(str, r)) for r in rows]) + "\n")


if __name__ == "__main__":
    main()
