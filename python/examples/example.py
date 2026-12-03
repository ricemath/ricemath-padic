#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Print the C example's results through the public Python package."""

import sys

import ricemath_padic as padic

x = padic.from_rational(7, -2, 3, 5)
sys.stdout.write(f"from_rational code=0 val={x.val} unit={x.unit} prec={x.prec}\n")
digits = [0] * 8
count = padic.digits(x, digits)
sys.stdout.write(f"digits code=0 count={count}:" + "".join(f" {d}" for d in digits[:count]) + "\n")
num, den = padic.to_rational(x)
# The C example prints the low unsigned 64-bit words of the signed fraction.
sys.stdout.write(f"to_rational code=0 {num % (1 << 64)}/{den % (1 << 64)}\n")
sys.stdout.write(f"valuation code=0 value={padic.valuation(2, -96)}\n")
roots = [x] * 2
count = padic.simple_roots(7, [-2, 0, 1], 3, roots)
sys.stdout.write(f"simple_roots code=0 count={count} units={roots[0].unit} {roots[1].unit}\n")
root = padic.sqrt(padic.from_integer(7, 2, 4))
sys.stdout.write(f"sqrt code=0 val={root.val} unit={root.unit} prec={root.prec}\n")
try:
    padic.valuation(2, 0)
except padic.NoValueError as error:
    position = "-" if error.position is None else str(error.position)
    sys.stdout.write(
        f"error code={error.status} kind={error.kind_name} "
        f"position={position} reason={error.reason}\n",
    )
