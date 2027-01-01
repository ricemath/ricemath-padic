"""Generate n-th roots by decomposition; verify with independent exhaustive searches."""

import argparse
import math
import pathlib
import platform


def evaluate(p: int, v: int, u: int, r: int, n: int) -> tuple[str, str]:
    """Route O: split valuation, torsion, and principal unit; route X: enumerate roots."""
    if not u:
        return "NoValue", "-"
    if p > 2**20:
        return "InvalidInput:p", "-"
    if 0 in (n, n % p):
        return "InvalidInput:n", "-"
    m = p**r
    residues = [b for b in range(1, p) if pow(b, n, p) == u % p]
    exists = v % n == 0 and pow(u % p, (p - 1) // math.gcd(n, p - 1), p) == 1
    brute = [y for y in range(m) if pow(y, n, m) == u]
    assert bool(brute) == bool(residues)
    assert exists == (v % n == 0 and bool(brute))
    if not exists:
        return "NoValue", "-"
    if p == 2:
        w = 1 if 1 in (r, u % 4) else m - 1
        t = w
    else:
        w = pow(u % p, p ** (r - 1), m)
        t = pow(min(residues), p ** (r - 1), m)
    root = t * pow(u * pow(w, -1, m) % m, pow(n, -1, m), m) % m
    chosen = min(brute, key=lambda y: y % p)
    assert root == chosen
    assert len(brute) == math.gcd(n, p - 1)
    return "-", f"{v // n}:{root}:{r}"


def nth_root_count_reference(p: int, n: int) -> int:
    """Number of n-th roots of unity in Z_p: gcd(n, p - 1) (p odd, p not dividing n)."""
    return math.gcd(n, p - 1)


def main() -> None:
    """Write exact rows only after the independent routes agree."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    lines = [(f"# generator: tools/oracle/gen_nth_root.py 1.0; "
             f"Python {platform.python_version()}; date {date}"),
             "# exact equality; O: decomposition; X: exhaustive roots modulo p^r <= 100000",
             "function\tcase\tp\tx\tn\terror\to"]
    cases = []
    for p in (2, 3, 5, 7, 101):
        r = 2 if p == 101 else 4
        for n in (1, 2, 3, 4, 5, 6, 10):
            v = n * ((n % 3) - 1)
            base = p - 1 if n % 2 else (p + 1 if p == 2 else p + 2)
            cases.append(("nth_root", p, v, pow(base, n, p**r), r, n))
        cases.extend(("nth_root_count", p, 0, 1, r, n) for n in (1, 2))
        cases.extend(("is_nth_power", p, -1, p - 1, r, n) for n in (2, 3))
    cases.extend(("nth_root", *args) for args in (
        (2, -3, 3, 2, 3), (2, 0, 1, 1, 3), (5, 0, 2, 3, 2),
        (7, 0, 3, 3, 3), (5, 0, 1, 2, 0), (5, 0, 0, 0, 1),
        (1048583, 0, 1, 1, 1), (3, 0, 2, 4, 2**64 - 2)))
    for i, (name, p, v, u, r, n) in enumerate(cases):
        error, result = evaluate(p, v, u, r, n)
        if name == "is_nth_power" and error in ("-", "NoValue"):
            error, result = "-", str(int(error == "-"))
        if name == "nth_root_count" and error == "-":
            result = str(nth_root_count_reference(p, n))
            assert int(result) == sum(pow(y, n, p**r) == 1 for y in range(p**r))
        lines.append(f"{name}\t{i}\t{p}\t{v}:{u}:{r}\t{n}\t{error}\t{result}")
    output = pathlib.Path(__file__).resolve().parents[2] / "tests/data/nth_root.tsv"
    output.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"wrote {len(cases)} independently checked rows")


if __name__ == "__main__":
    main()
