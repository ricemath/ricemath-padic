# pyrmathpadic

`pyrmathpadic` calculates with p-adic numbers in Python.
It is for work in number theory, computer algebra and teaching.
It gives valuations, expansions, Hensel lifts, square roots, logarithms, exponentials and Morita's gamma function.
All results are exact, with the capped relative precision method.

## Install

```sh
pip install pyrmathpadic
```

The package supports CPython 3.11 and later (`requires-python = ">=3.11"`).
Wheels are built for these platforms:

- Linux x86_64 and aarch64 (manylinux and musllinux 1.2)
- macOS x86_64 and arm64
- Windows x64

A wheel has no runtime dependency outside the Python standard library.

## Example

This example expands a rational number, takes a square root and finds a valuation.

```python
import pyrmathpadic as padic

x = padic.from_rational(5, 1, 3, 4)  # 1/3 in Z_5, known modulo 5**4
print(x.val, x.unit, x.prec)

digits = [0] * 4
count = padic.digits(x, digits)  # base-5 digits, lowest first
print(digits[:count])
print(padic.to_rational(x))

root = padic.sqrt(padic.from_integer(7, 2, 4))  # square root of 2 in Z_7
print(root.unit)
print(padic.valuation(5, 250))  # 250 = 2 * 5**3

try:
    padic.valuation(5, 0)
except padic.NoValueError as error:
    print(error.reason)
```

The example prints this output:

```text
0 417 4
[2, 3, 1, 3]
(1, 3)
2166
3
the valuation of 0 is infinite
```

## What you can calculate

All numbers are dimensionless.
`p` is a prime.
`prec` is a number of base-p digits, and `p**prec <= 2**62`.
A valuation is at most `2**30` in absolute value.

- Records: `Padic`, `Vertex`, `RootValuation`.
- Conversions: `from_integer`, `from_rational`, `from_digits`, `digits`, `to_rational`.
- Arithmetic: `add`, `sub`, `neg`, `mul`, `div`, `inverse`, `pow`.
- Valuations and absolute value: `valuation`, `rational_valuation`, `factorial_valuation`, `binomial_valuation`, `padic_abs`.
- Polynomial roots and Hensel lifting: `roots_mod_p`, `hensel_lift`, `hensel_lift_general`, `simple_roots`, `roots_in_zp`.
- Newton polygons: `newton_polygon`, `root_valuations`.
- Squares and Teichmuller representatives: `sqrt`, `is_square`, `teichmuller`, `square_class`.
- Quadratic forms: `hilbert_symbol`, `form_discriminant`, `hasse_invariant`, `is_isotropic`.
- Logarithm, exponential and powers: `log`, `exp`, `principal_unit`, `unit_power`.
- n-th roots: `principal_root`, `nth_root_count`, `is_nth_power`, `nth_root`.
- Gamma function and factorials: `morita_gamma`, `factorial_unit`, `factorial_padic`, `binomial_padic`.
- Mahler series: `mahler_coefficients`, `mahler_values`.

The [Python document](https://github.com/ricemath/ricemath-padic/blob/main/docs/python.md) gives each signature.

## Errors and number types

Functions take Python `int` values and the records above.
Records hold Python `int` fields.
Coefficient and digit inputs are lists, lowest degree or digit first.
An output argument is a list that you supply, and its length is the capacity.
An integer outside the range of its argument type raises `OverflowError`.
A malformed argument can raise `TypeError`.

All calculation errors are subclasses of `PadicError`:

- `InvalidInputError` (also a `ValueError`): an input breaks a rule, for example `p` is not a prime.
- `NoValueError` (also an `ArithmeticError`): the result does not exist, for example the valuation of 0.
- `NullPointerError`: the core received a null pointer.
- `PanicError`: the core stopped with an internal failure.
- `UnknownError`: the core reported an unknown error.

`Kind` is an enumeration of these error kinds.
`LibraryNotFoundError` (an `OSError`) reports that the shared library did not load.

## Accuracy

The tests compare results for equality, with no tolerance.
The [validation report](https://github.com/ricemath/ricemath-padic/blob/main/docs/validation-report.json) counts 4315 reference rows over 26 functions.
Of these rows, 3347 equal an exact Python oracle, and 968 expect an error.
A total of 655 rows also equal sympy, for the 9 functions where the report counts such rows.
There is no comparison with PARI/GP or Sage.
Speed is not measured.

## Rust core

The package calls the Rust crate [`ricemath-padic`](https://crates.io/crates/ricemath-padic).
Python does not implement the formulas a second time.

## Licence

The licence is `MIT OR Apache-2.0`.
