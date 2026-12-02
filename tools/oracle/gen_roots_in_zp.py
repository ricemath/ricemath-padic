"""Generate exact all-root rows using integer refinement and independent checks."""

import argparse
import datetime as dt
import importlib.util
import math
import pathlib
import platform

LIMIT = 1 << 62
SPEC = importlib.util.spec_from_file_location(
    "gen_general_hensel", pathlib.Path(__file__).with_name("gen_general_hensel.py"))
assert SPEC is not None
assert SPEC.loader is not None
GENERAL = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(GENERAL)
evaluate = GENERAL.evaluate

def valuation(n: int, p: int) -> int:
    """Return a finite valuation, with an infinite sentinel for zero."""
    if not n:
        return 10000
    d = 0
    while n % p == 0:
        n //= p
        d += 1
    return d

def validate(p: int, coeffs: list[int], prec: int, capacity: int) -> str:
    """Check arguments in public API order."""
    if p < 2 or any(p % n == 0 for n in range(2, min(p, 1 + math.isqrt(p)))) or p > 2**20:
        return "InvalidInput:p"
    if not 1 <= len(coeffs) <= 33:
        return "InvalidInput:coeffs"
    if prec < 1 or p**prec > LIMIT:
        return "InvalidInput:prec"
    if capacity < len(coeffs) - 1:
        return "InvalidInput:out"
    if all(c % p == 0 for c in coeffs):
        return "NoValue"
    return "-"

def oracle(p: int, coeffs: list[int], prec: int, capacity: int) -> tuple[str, list[int]]:
    """Route O: refine classes, then use divided Newton in isolated discs."""
    error = validate(p, coeffs, prec, capacity)
    if error != "-":
        return error, []
    pending = [(0, 0)]
    roots = []
    while pending:
        a, j = pending.pop()
        f, df = evaluate(coeffs, a)
        if f % p**j:
            continue
        d = valuation(df, p)
        if j > d and valuation(f, p) >= j + d:
            if p ** (prec + 2 * d) > LIMIT:
                return "InvalidInput:prec", []
            modulus = p ** (prec + 2 * d)
            for _ in range(prec + d + 1):
                value, derivative = evaluate(coeffs, a)
                quotient = modulus // p**d
                a = (a - value // p**d * pow(derivative // p**d, -1, quotient)) % quotient
            roots.append(a % p**prec)
        elif j <= d:
            if (not f and not df) or j >= 2 * prec + 64:
                return "NoValue", []
            pending.extend((a + t * p**j, j + 1) for t in reversed(range(p)))
    return "-", roots

def product(roots: list[int]) -> list[int]:
    """Expand integer linear factors independently of root finding."""
    coeffs = [1]
    for a in roots:
        result = [0] * (len(coeffs) + 1)
        for i, c in enumerate(coeffs):
            result[i] -= a * c
            result[i + 1] += c
        coeffs = result
    return coeffs

def main() -> None:
    """Write reproducible rows after route X comparisons succeed."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", type=dt.date.fromisoformat, required=True)
    args = parser.parse_args()
    cases = []
    for p in (2, 3, 5, 7):
        for prec in (1, 3, 6):
            for name, coeffs, exact in (
                ("close", product([1, 1 + p**3, -5]), [1, 1 + p**3, -5]),
                ("frobenius", [0, -1] + [0] * (p - 2) + [1], None),
                ("none", [1, 0, p], []),
            ):
                cases.append((f"{name}_{p}_{prec}", p, coeffs, prec, len(coeffs) - 1, exact))
    cases.extend((f"binary_{c}_{prec}", 2, [c, 0, 1], prec, 2, None)
                 for c in (-17, 7) for prec in (1, 2, 4, 8, 12))
    cases.extend([
        ("repeated", 3, [1, -2, 1], 8, 2, None),
        ("degree32", 3, [-1] + [0] * 31 + [1], 5, 32, None),
        ("derivative_zero_start", 3, [-9, 0, 1], 5, 2, [-3, 3]),
        ("bad_p", 4, [], 0, 0, None), ("large_p", 1048583, [1], 1, 0, None),
        ("empty", 3, [], 1, 0, None), ("degree33", 3, [1] * 34, 1, 33, None),
        ("prec0", 3, [1], 0, 0, None), ("prec63", 2, [1], 63, 0, None),
        ("short", 3, [-1, 0, 1], 4, 1, None), ("all_divisible", 2, [2, 4], 4, 1, None),
        ("lift_precision", 2, [-17, 0, 1], 61, 2, None),
        ("precedence_coeffs", 3, [], 0, 0, None),
        ("precedence_prec", 3, [1, 1], 0, 0, None),
    ])
    lines = [f"# generator: gen_roots_in_zp.py v1; Python {platform.python_version()}; {args.date}",
             "# rule: integer refinement O; X brute-force extensions and exact factors; equality"]
    for name, p, coeffs, prec, capacity, exact in cases:
        error, roots = oracle(p, coeffs, prec, capacity)
        if error == "-":
            if p**prec <= 10**5:
                # Brute-force extensions of residue classes: a truncated singular
                # root need not itself satisfy the stronger derivative guard.
                candidates = [0]
                modulus = 1
                for digits in range(1, prec + 65):
                    candidates = [x + t * modulus for x in candidates for t in range(p)
                                  if evaluate(coeffs, x + t * modulus)[0] % (modulus * p) == 0]
                    modulus *= p
                    if all(digits >= prec + 2 * valuation(evaluate(coeffs, x)[1], p)
                           for x in candidates):
                        break
                brute = {x % p**prec for x in candidates
                         if evaluate(coeffs, x)[0] % p ** (
                             prec + 2 * valuation(evaluate(coeffs, x)[1], p)) == 0}
                assert set(roots) == brute, (name, roots, brute)
            if exact is not None:
                ordered = sorted(exact, key=lambda a: tuple(a // p**j % p for j in range(64)))
                assert roots == [a % p**prec for a in ordered], name
        fields = ["roots_in_zp", name, str(p), ";".join(map(str, coeffs)) or "-", str(prec),
                  str(capacity), error, ";".join(map(str, roots)) or "-"]
        lines.append("\t".join(fields))
    target = pathlib.Path(__file__).resolve().parents[2] / "tests/data/roots_in_zp.tsv"
    target.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
