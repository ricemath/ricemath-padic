"""Generate exact principal-unit rows; route S uses higher-precision log/exp series."""

import argparse
import pathlib
import platform
import sys
from importlib import import_module

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
F = import_module("formulas")
PRIMES = [2, 3, 5, 7, 101, 65537, 2**61 - 1]


def show(x: tuple) -> str:
    """Serialize a normalized value."""
    return ":".join(map(str, x))


def evaluate(name: str, p: int, x: tuple, arg: tuple | int, q: int) -> tuple:
    """Route O by modular powers; verify against route S before returning."""
    _, u, r = x
    if not u:
        raise F.no_value()
    b, exponent = r, 1
    if name == "principal_unit":
        w = (1 if r == 1 or u % 4 == 1 else -1) if p == 2 else F.teichmuller(p, u % p, r)[1]
        result = (0, u * pow(w, -1, p**r) % p**r, r)
    else:
        if x[0] != 0 or u % (4 if p == 2 else p) != 1:
            raise F.no_value()
        if name == "unit_power":
            if q != p:
                name_a = "a"
                raise F.invalid(name_a)
            if arg[0] < 0:
                raise F.no_value()
            s = F.val_int(p, u - 1) if u != 1 else r
            b = min(r, F.abs_prec(arg) + s)
            exponent = 0 if arg[1] == 0 or arg[0] >= b else arg[1] * p**arg[0]
        else:
            if arg == 0 or arg % p == 0:
                name_n = "n"
                raise F.invalid(name_n)
            exponent = pow(arg, -1, p**r)
        result = (0, pow(u, exponent, p**b), b)
    other = series_route(name, p, u, b, arg)
    if other != result:
        message = f"route S mismatch: {name} p={p} x={x}: {result} != {other}"
        raise RuntimeError(message)
    return result


def series_route(name: str, p: int, u: int, b: int, arg: tuple | int) -> tuple:
    """Lift representatives, use log/exp series, and reduce to the promised precision."""
    hi = b + 3
    logarithm = F.log(p, (0, u, hi))
    ell = logarithm[1] * p**logarithm[0]
    exponent = 1
    if name == "principal_root":
        exponent = pow(arg, -1, p**hi)
    elif name == "unit_power":
        exponent = 0 if arg[1] == 0 or arg[0] >= hi else arg[1] * p**arg[0]
    series = F.exp(p, F.normalized(p, 0, ell * exponent, hi))
    return (0, series[1] % p**b, b)


def cases(p: int) -> list:
    """Cover precisions, depth, rational signs, uncertain exponents, and all domain errors."""
    r = min(12, F.max_precision(p))
    rows = []
    for s in range(1, 5):
        x = F.normalized(p, 0, 1 + p ** max(s, 2 if p == 2 else 1), r)
        for num, den in [(0, 1), (1, 1), (-1, 1), (p, 1), (-7, p + 1), (5, p + 1)]:
            a = F.from_rational(p, num, den, min(r, 2))
            rows.append(("unit_power", x, a, p))
        rows.extend(("principal_root", x, n, p) for n in [2, 3, 5, 12])
    for u in [1, p - 1, p + 1, 2 * p - 1]:
        x = F.normalized(p, -3, u, r)
        rows.append(("principal_unit", x, 1, p))
    x = (0, 1, r)
    rows.extend(("unit_power", x, a, p) for a in [(0, 0, 0), (10**6, 1, 1), (-1, 1, 1), (-1, 0, 0)])
    rows.extend([("unit_power", x, (0, 1, 1), 3 if p != 3 else 5),
                 ("principal_root", x, 0, p), ("principal_root", x, p, p),
                 ("principal_root", x, 2**64 - 1, p)])
    for bad in [(r, 0, 0), (1, 1, r), (-1, 1, r), (0, 3 if p == 2 else 2, r)]:
        rows.extend((name, bad, (0, 1, 1) if name == "unit_power" else 1, p)
                    for name in ["unit_power", "principal_root"])
    rows.append(("principal_unit", (r, 0, 0), 1, p))
    rows.extend(("unit_power", (0, 1, prec), (0, 0, 0), p)
                for prec in [1, F.max_precision(p)])
    return rows


def main() -> None:
    """Write the generated table only after every independent comparison succeeds."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    lines = [(f"# generator: tools/oracle/gen_unit_power.py 1.0; "
             f"Python {platform.python_version()}; date {date}"),
             "# exact equality; O: modular powers; S: higher-precision log/exp in formulas.py",
             "function\tcase\tp\tx\targ\terror\to"]
    for p in PRIMES:
        for i, (name, x, arg, q) in enumerate(cases(p)):
            try:
                result, error = show(evaluate(name, p, x, arg, q)), "-"
            except F.Fail as fail:
                result, error = "-", fail.kind
            text = show(arg) + (f"@{q}" if q != p else "") if isinstance(arg, tuple) else str(arg)
            lines.append(f"{name}\t{i}\t{p}\t{show(x)}\t{text}\t{error}\t{result}")
    output = HERE.parent.parent / "tests/data/unit_power.tsv"
    output.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"wrote {len(lines) - 3} rows")


if __name__ == "__main__":
    main()
