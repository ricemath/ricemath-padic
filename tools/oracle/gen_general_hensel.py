"""Generate general Hensel data using exact Newton and independent digit search."""

import argparse
import importlib.util
import pathlib
import platform

HERE = pathlib.Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("formulas", HERE / "formulas.py")
assert SPEC is not None
assert SPEC.loader is not None
F = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(F)
LIMIT = 2**62


def evaluate(c: list[int], x: int) -> tuple[int, int]:
    """Evaluate the polynomial and derivative by exact Horner recurrences."""
    value = derivative = 0
    for coefficient in reversed(c):
        derivative = derivative * x + value
        value = value * x + coefficient
    return value, derivative


def input_error(p: int, c: list[int], a: int, k: int, prec: int) -> str:
    """Check the argument bounds in signature order."""
    if not F.is_prime(p):
        return "InvalidInput:p"
    if not 1 <= len(c) <= 33:
        return "InvalidInput:coeffs"
    if k > 62 or p**k > LIMIT:
        return "InvalidInput:k"
    if a >= p**k:
        return "InvalidInput:a0"
    if not 1 <= prec <= 62 or p**prec > LIMIT:
        return "InvalidInput:prec"
    return "-"


def reference(p: int, c: list[int], a: int, k: int, prec: int) -> tuple[str, str]:
    """Apply exact Newton and require agreement with route S."""
    error = input_error(p, c, a, k, prec)
    if error != "-":
        return error, "-"
    value, derivative = evaluate(c, a)
    if derivative == 0:
        return "NoValue", "-"
    d = F.val_int(p, derivative)
    if p ** (prec + 2 * d) > LIMIT:
        return "InvalidInput:prec", "-"
    if value and F.val_int(p, value) <= 2 * d:
        return "NoValue", "-"
    modulus, divisor = p ** (prec + 2 * d), p**d
    root = a % modulus
    for _ in range(64):
        value, derivative = evaluate(c, root)
        if value % modulus == 0:
            break
        root = (root - (value // divisor) *
                pow(derivative // divisor, -1, modulus // divisor)) % (modulus // divisor)
    else:
        raise AssertionError((p, c, a, prec))
    result = root % p**prec
    # Route S uses power sums, then brute force in the certified root class or digits.
    value = sum(coefficient * a**i for i, coefficient in enumerate(c))
    digits = prec + d if value == 0 else min(F.val_int(p, value) - d, prec + d)
    candidates = [a % p**digits]
    if p ** (prec + d) <= 100000:
        candidates = [x for x in range(candidates[0], p ** (prec + d), p**digits)
                      if sum(coefficient * x**i for i, coefficient in enumerate(c)) % modulus == 0]
    else:
        for j in range(digits, prec + d):
            candidates = [x + t * p**j for x in candidates for t in range(p)
                          if sum(coefficient * (x + t * p**j)**i
                                 for i, coefficient in enumerate(c)) % p ** (j + d + 1) == 0]
    assert {x % p**prec for x in candidates} == {result}, (p, c, a, prec)
    return "-", str(result)


def cases() -> list[tuple[int, list[int], int, int, int]]:
    """Cover singular starts, close roots, degree limits, precision bounds and errors."""
    rows = []
    for p in [2, 3, 5, 7]:
        c = [1]
        for root in [1, 1 + p**3, -5]:
            new = [0] * (len(c) + 1)
            for i, coefficient in enumerate(c):
                new[i] -= root * coefficient
                new[i + 1] += coefficient
            c = new
        for prec in range(1, 10):
            for poly, a, k in [(c, 1 + p**4, 5), (c, 1, 1),
                               ([-p**3, p], 0, 1), ([0, 0, 1], 0, 1),
                               ([1] + [0] * 31 + [1], 0, 1),
                               ([0, -1] + [0] * (p - 2) + [1], 1, 1),
                               ([1, 0, 1], 0, 1)]:
                rows.append((p, poly, a, k, prec))
    rows.extend((2, poly, a, 3, prec) for prec in [1, 2, 3, 8, 30, 60, 61, 62]
                for poly, a in [([-17, 0, 1], 1), ([7, 0, 1], 1),
                                ([-1, 0, 1], 3), ([1, -2, 1], 1)])
    rows.extend([(4, [], 0, 0, 0), (2, [], 0, 1, 1), (2, [1] * 34, 0, 1, 1),
                 (2, [-1, 1], 2, 1, 1), (2, [-1, 1], 0, 63, 1),
                 (2, [-1, 1], 0, 1, 0), (2, [-1, 1], 0, 1, 63),
                 (2, [0, 2**40], 0, 1, 1), (2, [0, -(2**63)], 0, 1, 1),
                 (2, [-(2**63), 1], 0, 0, 62),
                 (2, [-(2**30), 2**30], 1, 1, 2),
                 (2, [-(2**30), 2**30], 1, 1, 3),
                 (2, [0] * 31 + [-1, 1], 1 + 2**60, 62, 62),
                 (2, [0, -1] + [0] * 30 + [1], 0, 1, 62),
                 (2, [4, -4, 1], 2, 2, 8),
                 (2, [1, -2, 1], 3, 2, 8),
                 (2, [0, 0, 1], 1, 1, 8),
                 (3, [-9, 3], 0, 1, 5),
                 (2, [1], 0, 1, 1), (2, [0], 0, 1, 1)])
    return rows


def main() -> None:
    """Write data only after the independent methods agree on every success."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    rows = [f"# gen_general_hensel.py version 1; Python {platform.python_version()}; {args.date}",
            "# Exact equality O=S; e>2d; Newton modulo p^(prec+2d); no external packages.",
            "# function\tcase\tp\tcoeffs\ta0\tk\tprec\terror\tresidue"]
    for number, (p, c, a, k, prec) in enumerate(cases()):
        error, result = reference(p, c, a, k, prec)
        coefficients = ";".join(map(str, c)) or "-"
        rows.append(f"hensel_lift_general\t{number}\t{p}\t{coefficients}\t{a}\t{k}\t{prec}"
                    f"\t{error}\t{result}")
    (HERE.parent.parent / "tests/data/general_hensel.tsv").write_text(
        "\n".join(rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
