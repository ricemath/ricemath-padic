# pyrmathpadic: notes for Python users

## Integers only

All numbers are Python `int` values, and all results are exact.
The package has no `float` functions and no `f32` forms.
An integer outside the range of its C type raises `OverflowError`.

```python
import pyrmathpadic as padic

try:
    padic.valuation(5, 2**127)
except OverflowError:
    print("too large")
```

## NaN and infinity

A `float` is not accepted, so NaN and infinity raise `TypeError`.
The valuation of 0 is infinite, so `valuation(p, 0)` raises `NoValueError`.

```python
import pyrmathpadic as padic

try:
    padic.valuation(5, float("nan"))
except TypeError:
    print("not an integer")
```

## Input sequences and buffers

The inputs `coeffs`, `digits`, `values` and `diag` need a length and items.
A `list` and a `tuple` work. Put the lowest degree or the lowest digit first.
Integer inputs also accept an `array.array` or a `memoryview` of integers.
The package does not depend on NumPy.

```python
from array import array

import pyrmathpadic as padic

assert padic.from_digits(5, 0, (1, 2)) == padic.from_digits(5, 0, array("Q", [1, 2]))
```

## Output lists

Some functions write to a list `out` that you give, and return the count of written items.
The length of `out` is the capacity, and later items do not change.
For example, `digits` raises `InvalidInputError` when `out` is too short.
Use a separate list for each call that runs at the same time.

```python
import pyrmathpadic as padic

out = [None] * 8
count = padic.roots_mod_p(7, [-2, 0, 1], out)
assert out[:count] == [3, 4]
```

## Exceptions

A failed call raises a subclass of `PadicError`.
The status kind is the low 8 bits of the C status code in `status`.

| Python class | Also a subclass of | Rust error | C status kind |
|---|---|---|---|
| `InvalidInputError` | `ValueError` | `Error::InvalidInput` | 1 |
| `NoValueError` | `ArithmeticError` | `Error::NoValue` | 2 |
| `NullPointerError` | none | none | 3 |
| `PanicError` | none | none | 4 |
| `UnknownError` | none | an unknown variant | 5 |

An error has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
The field `position` is the zero-based position of the bad argument, or `None`.
The value of `kind` compares equal to a member of `padic.Kind`.

```python
import pyrmathpadic as padic

try:
    padic.valuation(4, 8)
except padic.InvalidInputError as error:
    assert (error.name, error.position) == ("p", 0)
    assert error.kind == padic.Kind.INVALID_INPUT
```

A wrong argument type raises `TypeError`, not `PadicError`.
`LibraryNotFoundError` is a subclass of `OSError`, not of `PadicError`.

## Keyword arguments and defaults

You can give each argument by position or by name.
No argument has a default value.

```python
import pyrmathpadic as padic

assert padic.from_rational(p=5, num=1, den=3, prec=4) == padic.from_rational(5, 1, 3, 4)
```

## Threads and the GIL

The compiled module releases the GIL while the Rust mathematics runs.
It holds the GIL while it converts arguments and results.
The `ctypes` layer also releases the GIL during each library call.

## Compiled module or ctypes layer

An installed wheel uses the compiled pyo3 module.
The `ctypes` layer is used only when the compiled module is not present.
Both give the same public names, signatures, results and error classes.
The private name `_COMPILED` shows the module in use. It is `None` for the `ctypes` layer.

```python
import pyrmathpadic

print(pyrmathpadic._COMPILED)
```

## Differences from the Rust API

- All functions are in one namespace, `pyrmathpadic`.
- `Padic` takes `(p, unit, val, prec)`, but the Rust `Padic::new` takes `(p, val, unit, prec)`.
- `Padic` is a frozen dataclass that does not check its fields. A function call checks them.
- Python has no `new` function and no `zero` function.
- A Rust output slice is a Python list `out`.
- `to_rational` and `padic_abs` return a tuple `(numerator, denominator)`.

```python
import pyrmathpadic as padic

x = padic.from_rational(5, 1, 3, 4)
assert padic.to_rational(x) == (1, 3)
assert padic.padic_abs(5, 250, 1) == (1, 125)
```

## The name pow

The function `pyrmathpadic.pow(x, e)` raises a p-adic value to an integer power.
A star import of the package replaces the built-in `pow`, so import the module by name.

## Limits

The value `p**prec` is at most `2**62`, where `prec` counts base-p digits.
The Mahler functions accept at most 64 values.

## Source package and free-threaded Python

The source package is made by `maturin sdist`; it holds the Rust sources and no built C library, because the pyo3 module keeps the exported C functions (`python/pyo3/src/keep.rs`, made by `tools/gen_keep.py`) and the ctypes layer loads that module file as its last step. The free-threaded wheel is built with `--no-default-features --features free-threaded`, which turns off abi3 and declares the module with `gil_used = false`. The workflow `wheels.yml` uploads both as `extra-` artifacts, so the job `publish` does not send them to PyPI.
