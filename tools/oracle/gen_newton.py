"""Generate exact Newton polygon data; compare a lower hull with all spanning chords.

Run with python3 -I tools/oracle/gen_newton.py --date YYYY-MM-DD.
No source text or external package is used; formulas.py supplies prime validation only.
"""

import argparse
import importlib.util
import itertools
import math
import pathlib
import platform

HERE = pathlib.Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("formulas", HERE / "formulas.py")
assert SPEC is not None
assert SPEC.loader is not None
F = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(F)


def points(p: int, coeffs: list[int]) -> list[tuple[int, int]]:
    """Return the finite coefficient valuations."""
    result = []
    for i, coefficient in enumerate(coeffs):
        if coefficient:
            n, v = abs(coefficient), 0
            while n % p == 0:
                n //= p
                v += 1
            result.append((i, v))
    return result


def hull_o(pts: list[tuple[int, int]]) -> list[tuple[int, int]]:
    """Build the lower convex hull using a stack (route O)."""
    hull = []
    for x, y in pts:
        while len(hull) >= 2:
            a, b = hull[-2:]
            if (b[0] - a[0]) * (y - a[1]) > (b[1] - a[1]) * (x - a[0]):
                break
            hull.pop()
        hull.append((x, y))
    return hull


def hull_s(pts: list[tuple[int, int]]) -> list[tuple[int, int]]:
    """Keep endpoints and points strictly below every spanning chord (route S)."""
    return [(x, y) for x, y in pts if all(
        y * (b - a) < u * (b - x) + v * (x - a)
        for a, u in pts for b, v in pts if a < x < b)]


def roots(hull: list[tuple[int, int]]) -> list[tuple[int, int, int]]:
    """Convert exact segment slopes to sorted root valuations and counts."""
    result = []
    for (a, u), (b, v) in reversed(list(itertools.pairwise(hull))):
        g = math.gcd(u - v, b - a)
        result.append(((u - v) // g, (b - a) // g, b - a))
    return result


def cases() -> list[tuple[int, list[int], int]]:
    """Cover degrees, deterministic pseudorandom integers, powers, products and errors."""
    result = []
    state = 20261201
    for j, p in enumerate([2, 3, 5, 7, 101, 2**61 - 1]):
        polys = []
        for degree in range(j % 2, 33, 2):
            c = []
            for _ in range(degree + 1):
                state = (6364136223846793005 * state + 1) % 2**64
                c.append(state % 2001 - 1000)
            polys.append([*c[:-1], c[-1] or 1])
        powers = [p**k for k in range(64) if p**k < 2**63]
        polys.extend([[powers[-1], 0, -1], [-(2**63), 0, 1], [0, 0, 1, 0],
                      [1, 0, p], [p, 0, 0, 1], [1, 1, 1, 1]])
        for exponents in [[0, 0, 0], [0, 1], [1, 1]]:
            c = [1]
            for k in exponents:
                new = [0] * (len(c) + 1)
                for i, a in enumerate(c):
                    new[i] -= a * p**k
                    new[i + 1] += a
                c = new
            if all(-(2**63) <= a < 2**63 for a in c):
                polys.append(c)
        result.extend((p, c, len(c)) for c in polys)
    result.extend([(4, [], 0), (1, [1], 0), (0, [1], 1), (9, [1], 1),
                   (2, [], 0), (2, [1] * 34, 0), (2, [0], 0), (2, [0] * 33, 33),
                   (2, [1, 1], 1), (2, [1], 0)])
    return result


def main() -> None:
    """Write both functions only after exact agreement of the independent hull routes."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    rows = [f"# gen_newton.py version 1; Python {platform.python_version()}; {args.date}",
            "# Exact integer equality O=S; zero roots omitted; collinear interiors omitted.",
            "# function\tcase\tp\tcoeffs\tout_len\terror\tresult"]
    for number, (p, c, capacity) in enumerate(cases()):
        error = "-"
        if not F.is_prime(p):
            error = "InvalidInput:p"
        elif not 1 <= len(c) <= 33 or not any(c):
            error = "InvalidInput:coeffs"
        elif capacity < len(c):
            error = "InvalidInput:out"
        hull = [] if error != "-" else hull_o(points(p, c))
        if error == "-":
            assert hull == hull_s(points(p, c)), (p, c, hull)
        for name, value in [("newton_polygon", hull), ("root_valuations", roots(hull))]:
            encoded = ";".join(":".join(map(str, point)) for point in value)
            coefficients = ";".join(map(str, c)) or "-"
            rows.append(f"{name}\t{number}\t{p}\t{coefficients}\t{capacity}\t{error}\t{encoded}")
    target = HERE.parent.parent / "tests" / "data" / "newton.tsv"
    target.write_text("\n".join(rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
