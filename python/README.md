# pyrmathpadic

This package calculates with p-adic numbers in Python.
It gives p-adic valuations, p-adic digits of integers and rational numbers, and Hensel lifts of polynomial roots.
It also gives square roots, Teichmuller representatives, the p-adic logarithm, the p-adic exponential and Morita's p-adic gamma function.
Every result is exact, at a stated precision.
The package is for number theory, computer algebra and teaching.

## Install

```sh
pip install pyrmathpadic
```

- Python 3.11 or later is required (`requires-python = ">=3.11"`).
- The wheel is one abi3 file for each platform: Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (x64).
- The wheel has no runtime dependency.

Read the [install guide](https://github.com/ricemath/ricemath-padic/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-padic/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-padic/blob/main/docs/python-notes.md).

## Example

This example finds a valuation, expands the fraction 1/3 in base 5 and reconstructs the fraction.
It also shows the error for the valuation of 0.

```python
import pyrmathpadic as padic

print(f"valuation of 250 at 5: {padic.valuation(5, 250)}")
x = padic.from_rational(5, 1, 3, 4)
print(f"unit: {x.unit}, precision: {x.prec}")
digits = [0] * 8
count = padic.digits(x, digits)
print(f"digits: {digits[:count]}")
print(f"fraction: {padic.to_rational(x)}")
try:
    padic.valuation(5, 0)
except padic.NoValueError as error:
    print(f"error: {error.reason}")
```

The program prints these lines:

```text
valuation of 250 at 5: 3
unit: 417, precision: 4
digits: [2, 3, 1, 3]
fraction: (1, 3)
error: the valuation of 0 is infinite
```

## What you can calculate

All numbers are dimensionless. The letter `p` is a prime. The value `prec` is a number of base-p digits, and `p**prec <= 2**62`.

- Valuations: `valuation`, `rational_valuation`, `factorial_valuation`, `binomial_valuation`, `padic_abs`.
- Conversion: `from_integer`, `from_rational`, `digits`, `from_digits`, `to_rational`.
- Arithmetic: `add`, `sub`, `neg`, `mul`, `div`, `inverse`, `pow`.
- Mahler series: `mahler_coefficients`, `mahler_values`.
- Polynomial roots: `roots_mod_p`, `hensel_lift`, `hensel_lift_general`, `simple_roots`, `newton_polygon`, `root_valuations`, `roots_in_zp`.
- Squares and roots: `sqrt`, `is_square`, `teichmuller`, `principal_root`, `nth_root`, `nth_root_count`, `is_nth_power`.
- Quadratic forms: `hilbert_symbol`, `square_class`, `form_discriminant`, `hasse_invariant`, `is_isotropic`.
- Logarithm and exponential: `log`, `exp`, `principal_unit`, `unit_power`.
- Gamma and factorials: `morita_gamma`, `factorial_unit`, `factorial_padic`, `binomial_padic`.

A p-adic number is `Padic(p, unit, val, prec)`. It is the value `p**val * unit + O(p**(val + prec))`.
The records `Vertex` and `RootValuation` hold the Newton polygon vertices and the root valuations.
A function that writes many values takes an `out` list and returns the count of values that it wrote.

## Errors and number types

A failed call raises a subclass of `PadicError`.

- `InvalidInputError` (also a `ValueError`): an input is not valid, for example `p` is not a prime.
- `NoValueError` (also an `ArithmeticError`): the input is valid, but the result has no value.
- `NullPointerError`, `PanicError` and `UnknownError`: errors from the library layer.
- `LibraryNotFoundError` (also an `OSError`): the ctypes layer did not find its shared library.

An error has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
All numbers are Python `int` values, and all results are exact integers.
An integer outside the range of its C type raises `OverflowError` before the call.

## Accuracy

The tests compare results for equality, with no tolerance.
The validation report counts 4315 reference rows over 26 functions.
3347 rows equal an exact Python oracle, and 968 rows expect an error.
Read the [validation report](https://github.com/ricemath/ricemath-padic/blob/main/docs/validation-report.json) for all numbers.

## Rust core

The package calls the Rust crate `ricemath-padic` (https://crates.io/crates/ricemath-padic).
The [Python guide](https://github.com/ricemath/ricemath-padic/blob/main/docs/python.md) describes the package in full.

## Licence

MIT OR Apache-2.0
