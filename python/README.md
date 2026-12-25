# pyrmathpadic

**Languages:** [Rust](https://github.com/ricemath/ricemath-padic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-padic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-padic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-padic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-padic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-padic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-padic/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-padic/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-padic/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-padic/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-padic/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-padic/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-padic/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-padic/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#vb)

`ricemath-padic` is a library for a kind of number called a p-adic number. A p-adic number is a way to look at whole numbers and fractions through one prime number `p`. Two numbers are "close" when their difference is divisible by many factors of `p`. The library keeps an exact count of the digits that you know, so the answer never claims more than the data supports. People use it in number theory and computer algebra. Example: you want a square root of 2 that works modulo 7, then modulo 49, then modulo 343. The library finds the root 3 modulo 7 and improves it to as many digits as you ask for. All results are exact.

`pyrmathpadic` brings this library to Python. Every result is exact, at a stated precision. You need no knowledge of Rust.

## Install

```sh
pip install pyrmathpadic
```

- Python 3.11 or later is required.
- The wheel is one file for each platform: Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (x64).
- The wheel has no runtime dependency.
- Import the package with this line:

```python
import pyrmathpadic as padic
```

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS, Windows | abi3 wheel | On PyPI |
| Other platforms with Rust (for example FreeBSD, riscv64, ppc64le) | Source package | Not on PyPI yet |
| Free-threaded Python 3.14t | Wheel built with the `free-threaded` feature | Built by the workflow on a manual run or a `.0.0` tag; not on PyPI yet |

Read the [install guide](https://github.com/ricemath/ricemath-padic/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-padic/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-padic/blob/main/docs/python-notes.md).

## Quick start

This program finds a valuation, expands the fraction 1/3 in base 5 and rebuilds the fraction.

```python
import pyrmathpadic as padic

print(f"valuation of 250 at 5: {padic.valuation(5, 250)}")
x = padic.from_rational(5, 1, 3, 4)
print(f"unit: {x.unit}, precision: {x.prec}")
digits = [0] * 8
count = padic.digits(x, digits)
print(f"digits: {digits[:count]}")
print(f"fraction: {padic.to_rational(x)}")
```

```text
valuation of 250 at 5: 3
unit: 417, precision: 4
digits: [2, 3, 1, 3]
fraction: (1, 3)
```

This program shows an error. The valuation of 0 does not exist, so the call raises `NoValueError`.

```python
import pyrmathpadic as padic

try:
    padic.valuation(5, 0)
except padic.NoValueError as error:
    print(f"error: {error.reason}")
```

```text
error: the valuation of 0 is infinite
```

## Functions

All numbers are dimensionless. The letter `p` is a prime. The value `prec` is a number of base-p digits, and `p**prec <= 2**62`. A p-adic number is `Padic(p, unit, val, prec)`. It is the value `p**val * unit + O(p**(val + prec))`. A function that writes many values takes an `out` list and returns the count of values that it wrote. The package has no `_f32` form of any function: all numbers are Python `int` values.

This index links each function to its section.

- **Size of a number (valuation):** [`valuation`](#valuation), [`rational_valuation`](#rational_valuation), [`factorial_valuation`](#factorial_valuation), [`binomial_valuation`](#binomial_valuation), [`padic_abs`](#padic_abs)
- **Making p-adic numbers:** [`from_integer`](#from_integer), [`from_rational`](#from_rational), [`teichmuller`](#teichmuller), [`from_digits`](#from_digits)
- **Doing arithmetic:** [`add`](#add), [`sub`](#sub), [`neg`](#neg), [`mul`](#mul), [`div`](#div), [`inverse`](#inverse), [`pow`](#pow)
- **Digits and fractions:** [`digits`](#digits), [`to_rational`](#to_rational), [`mahler_coefficients`](#mahler_coefficients), [`mahler_values`](#mahler_values)
- **Special functions:** [`morita_gamma`](#morita_gamma), [`factorial_unit`](#factorial_unit), [`factorial_padic`](#factorial_padic), [`binomial_padic`](#binomial_padic)
- **Polynomial roots:** [`roots_mod_p`](#roots_mod_p), [`hensel_lift`](#hensel_lift), [`hensel_lift_general`](#hensel_lift_general), [`simple_roots`](#simple_roots), [`newton_polygon`](#newton_polygon), [`root_valuations`](#root_valuations), [`roots_in_zp`](#roots_in_zp)
- **Square roots and quadratic forms:** [`sqrt`](#sqrt), [`is_square`](#is_square), [`hilbert_symbol`](#hilbert_symbol), [`square_class`](#square_class), [`form_discriminant`](#form_discriminant), [`hasse_invariant`](#hasse_invariant), [`is_isotropic`](#is_isotropic)
- **Logarithm, exponential and roots of order n:** [`log`](#log), [`exp`](#exp), [`principal_unit`](#principal_unit), [`unit_power`](#unit_power), [`principal_root`](#principal_root), [`nth_root_count`](#nth_root_count), [`is_nth_power`](#is_nth_power), [`nth_root`](#nth_root)

### `valuation`

- **In plain words:** Tells you how many times your prime divides a whole number. Use it when you want to know how "p-heavy" a number is.
- **Call:** `def valuation(p: int, n: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `int` | none | a prime number | up to 2^64 |
| `n` | `int` | none | a whole number | not zero (up to 128 bits) |

- **Result:** `int`. A count of factors, 0 or more.
- **Errors:** It fails when: `p` is not prime, or `n` is 0 (a count would never end). Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

print(padic.valuation(5, 250))
```

```text
3
```

- **Method:** Divide `n` by `p` again and again and count the divisions.
- **See also:** the Rust method `valuation` of `Padic` is the field `val` in Python. In plain words: Reads the power of `p` that stands in front of the digits. For a zero it gives the power of the error term.

### `rational_valuation`

- **In plain words:** Tells you how many times your prime divides a fraction. A negative answer means the prime divides the bottom part more often.
- **Call:** `def rational_valuation(p: int, num: int, den: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `int` | none | a prime | none |
| `num` | `int` | none | whole numbers | the top and the bottom of the fraction. Neither may be 0 |
| `den` | `int` | none | whole numbers | the top and the bottom of the fraction. Neither may be 0 |

- **Result:** `int`. A whole number, positive, zero or negative.
- **Errors:** It fails when: `p` is not prime, `den` is 0, or `num` is 0. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

print(padic.rational_valuation(5, 3, 250))
```

```text
-3
```

- **Method:** Count the factors of `p` in `num` and subtract the count for `den`.

### `factorial_valuation`

- **In plain words:** Tells you how many times your prime divides `n!` (1 x 2 x ... x n). You get the answer without building the huge product.
- **Call:** `def factorial_valuation(p: int, n: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `int` | none | a prime | none |
| `n` | `int` | none | a whole number from 0 up to 2^64 - 1 | none |

- **Result:** `int`. A count of factors, 0 or more.
- **Errors:** It fails when: `p` is not prime. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

print(padic.factorial_valuation(5, 100))
```

```text
24
```

- **Method:** Add `n/p`, `n/p^2`, `n/p^3` and so on, each rounded down (Legendre's formula).

### `binomial_valuation`

- **In plain words:** Tells you how many times your prime divides "n choose k", the number of ways to pick `k` items from `n`.
- **Call:** `def binomial_valuation(p: int, n: int, k: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `int` | none | a prime | none |
| `n` | `int` | none | whole numbers with `k` not larger than `n` | none |
| `k` | `int` | none | whole numbers with `k` not larger than `n` | none |

- **Result:** `int`. A count of factors, 0 or more.
- **Errors:** It fails when: `p` is not prime, or `k` is larger than `n`. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

print(padic.binomial_valuation(5, 10, 3))
```

```text
1
```

- **Method:** Take the count for `n!` and subtract the counts for `k!` and `(n-k)!`.

### `padic_abs`

- **In plain words:** Tells you how "big" a fraction is when you look at it through your prime. A number with many factors of `p` counts as small.
- **Call:** `def padic_abs(p: int, num: int, den: int) -> tuple[int, int]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `int` | none | a prime | none |
| `num` | `int` | none | whole numbers | the top and bottom of the fraction. `den` may not be 0 |
| `den` | `int` | none | whole numbers | the top and bottom of the fraction. `den` may not be 0 |

- **Result:** `tuple[int, int]`. An exact fraction `(top, bottom)`. Zero gives `(0, 1)`.
- **Errors:** It fails when: `p` is not prime, `den` is 0, or the answer does not fit in 128 bits. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

print(padic.padic_abs(5, 3, 250))
```

```text
(125, 1)
```

- **Method:** Find the valuation `v` and return `p` to the power `-v` as a fraction.

### `from_integer`

- **In plain words:** Turns a whole number into a p-adic number. Use it to enter your data.
- **Call:** `def from_integer(p: int, n: int, prec: int) -> Padic`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `int` | none | a prime | none |
| `n` | `int` | none | a whole number (128 bits) | none |
| `prec` | `int` | digits | how many base-`p` digits to keep | at least 1, and `p^prec` at most 2^62 |

- **Result:** `Padic`. A p-adic number. The number 0 gives a zero with the stated precision. Fields of `Padic`: see [Number types](#number-types).
- **Errors:** It fails when: `p` is not prime, `prec` is 0, or `p^prec` is more than 2^62. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

print(padic.from_integer(5, 7, 4))
```

```text
Padic(p=5, unit=7, val=0, prec=4)
```

- **Method:** Reduce `n` modulo `p^prec` and store the digits.

### `from_rational`

- **In plain words:** Turns a fraction into a p-adic number. Use it when your data is a fraction such as 3/7.
- **Call:** `def from_rational(p: int, num: int, den: int, prec: int) -> Padic`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `int` | none | a prime | none |
| `num` | `int` | none | whole numbers | the top and bottom. `den` may not be 0 |
| `den` | `int` | none | whole numbers | the top and bottom. `den` may not be 0 |
| `prec` | `int` | digits | digits to keep | at least 1, `p^prec` at most 2^62 |

- **Result:** `Padic`. A p-adic number. Fields of `Padic`: see [Number types](#number-types).
- **Errors:** It fails when: `p` is not prime, `den` is 0, `prec` is 0, or `p^prec` is more than 2^62. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

print(padic.from_rational(5, 1, 3, 4))
```

```text
Padic(p=5, unit=417, val=0, prec=4)
```

- **Method:** Divide `num` by `den` using exact modular arithmetic.

### `teichmuller`

- **In plain words:** Gives the "cleanest" p-adic number that has the same last digit as `a`. Use it when you need a root of 1 that matches a residue.
- **Call:** `def teichmuller(p: int, a: int, prec: int) -> Padic`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `int` | none | a prime | none |
| `a` | `int` | none | a whole number from 0 to `p - 1` | none |
| `prec` | `int` | digits | digits to keep | at least 1, `p^prec` at most 2^62 |

- **Result:** `Padic`. A p-adic number. Input 0 gives a zero. Fields of `Padic`: see [Number types](#number-types).
- **Errors:** It fails when: `p` is not prime, `a` is `p` or more, `prec` is 0, or `p^prec` is more than 2^62. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

print(padic.teichmuller(5, 2, 4))
```

```text
Padic(p=5, unit=182, val=0, prec=4)
```

- **Method:** Raise `a` to the power `p` again and again until the digits stop changing.

### `from_digits`

- **In plain words:** Builds a p-adic number from its digits, lowest digit first.
- **Call:** `def from_digits(p: int, val: int, digits: list[int]) -> Padic`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `int` | none | a prime | none |
| `val` | `int` | power of `p` | the power of `p` of the first digit | from -2^30 to 2^30 |
| `digits` | `list[int]` | none | a list of 1 or more digits | each below `p`, with `p^length` at most 2^62 |

- **Result:** `Padic`. A p-adic number. Fields of `Padic`: see [Number types](#number-types).
- **Errors:** It fails when: `p` is not prime, `val` is out of range, `digits` is empty, a digit is `p` or more, or there are too many digits. It also fails when the final power is out of range. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

print(padic.from_digits(5, 0, [2, 3, 1, 3]))
```

```text
Padic(p=5, unit=417, val=0, prec=4)
```

- **Method:** Sum `digit[i] x p^i`, multiply by `p^val` and store the result in normal form.

### `add`

- **In plain words:** Adds two p-adic numbers. The answer is only as exact as the less exact input.
- **Call:** `def add(a: Padic, b: Padic) -> Padic`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `Padic` | none | p-adic numbers with the same prime | none |
| `b` | `Padic` | none | p-adic numbers with the same prime | none |

- **Result:** `Padic`. The sum. It keeps the smaller absolute precision. Fields of `Padic`: see [Number types](#number-types).
- **Errors:** It fails when: The primes differ, or the result power is out of range (beyond 2^30). Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

a = padic.from_integer(5, 7, 4)
b = padic.from_integer(5, 9, 4)
print(padic.add(a, b))
```

```text
Padic(p=5, unit=16, val=0, prec=4)
```

- **Method:** Add the aligned digits and cut to the smaller precision.

### `sub`

- **In plain words:** Subtracts one p-adic number from another. A zero answer means only that the two agree to their precision.
- **Call:** `def sub(a: Padic, b: Padic) -> Padic`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `Padic` | none | p-adic numbers with the same prime | none |
| `b` | `Padic` | none | p-adic numbers with the same prime | none |

- **Result:** `Padic`. The difference. It keeps the smaller absolute precision. Fields of `Padic`: see [Number types](#number-types).
- **Errors:** It fails when: The primes differ, or the result power is out of range. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

a = padic.from_integer(5, 7, 4)
b = padic.from_integer(5, 9, 4)
print(padic.sub(a, b))
```

```text
Padic(p=5, unit=623, val=0, prec=4)
```

- **Method:** Add `a` and the negation of `b`.

### `neg`

- **In plain words:** Flips the sign of a p-adic number.
- **Call:** `def neg(x: Padic) -> Padic`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Padic` | none | a p-adic number | none |

- **Result:** `Padic`. The negative of `x`, with the same precision. Fields of `Padic`: see [Number types](#number-types).
- **Errors:** None. This function raises no package error. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

a = padic.from_integer(5, 7, 4)
b = padic.from_integer(5, 9, 4)
print(padic.neg(a))
```

```text
Padic(p=5, unit=618, val=0, prec=4)
```

- **Method:** Subtract the unit from `p^precision` and keep the valuation.

### `mul`

- **In plain words:** Multiplies two p-adic numbers.
- **Call:** `def mul(a: Padic, b: Padic) -> Padic`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `Padic` | none | p-adic numbers with the same prime | none |
| `b` | `Padic` | none | p-adic numbers with the same prime | none |

- **Result:** `Padic`. The product. It keeps the smaller relative precision (number of good digits). Fields of `Padic`: see [Number types](#number-types).
- **Errors:** It fails when: The primes differ, or the result power is out of range. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

a = padic.from_integer(5, 7, 4)
b = padic.from_integer(5, 9, 4)
print(padic.mul(a, b))
```

```text
Padic(p=5, unit=63, val=0, prec=4)
```

- **Method:** Multiply the units, add the valuations and cut to the smaller precision.

### `div`

- **In plain words:** Divides one p-adic number by another.
- **Call:** `def div(a: Padic, b: Padic) -> Padic`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `Padic` | none | p-adic numbers with the same prime | `b` may not be a zero |
| `b` | `Padic` | none | p-adic numbers with the same prime | `b` may not be a zero |

- **Result:** `Padic`. The quotient. It keeps the smaller relative precision. Fields of `Padic`: see [Number types](#number-types).
- **Errors:** It fails when: The primes differ, `b` is a zero, or the result power is out of range. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

a = padic.from_integer(5, 7, 4)
b = padic.from_integer(5, 9, 4)
print(padic.div(a, b))
```

```text
Padic(p=5, unit=348, val=0, prec=4)
```

- **Method:** Multiply `a` by the inverse of the unit of `b`.

### `inverse`

- **In plain words:** Gives `1 / x`. Use it when you need to divide by `x` later.
- **Call:** `def inverse(x: Padic) -> Padic`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Padic` | none | a p-adic number that is not zero | none |

- **Result:** `Padic`. The inverse, with the same relative precision. Fields of `Padic`: see [Number types](#number-types).
- **Errors:** It fails when: `x` is a zero. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

a = padic.from_integer(5, 7, 4)
b = padic.from_integer(5, 9, 4)
print(padic.inverse(a))
```

```text
Padic(p=5, unit=268, val=0, prec=4)
```

- **Method:** Invert the unit modulo `p^precision` and negate the valuation.

### `pow`

- **In plain words:** Raises a p-adic number to a whole power. A negative power divides.
- **Call:** `def pow(x: Padic, e: int) -> Padic`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Padic` | none | a p-adic number | none |
| `e` | `int` | none | a whole number (64 bits) | positive, zero or negative |

- **Result:** `Padic`. `x` to the power `e`, with the same relative precision. Fields of `Padic`: see [Number types](#number-types).
- **Errors:** It fails when: `x` is a zero and `e` is 0 or less, or the result power is out of range. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

a = padic.from_integer(5, 7, 4)
b = padic.from_integer(5, 9, 4)
print(padic.pow(a, 3))
```

```text
Padic(p=5, unit=343, val=0, prec=4)
```

- **Method:** Repeated squaring modulo `p^precision`.

### `digits`

- **In plain words:** Writes the digits of a p-adic number into your list, lowest digit first.
- **Call:** `def digits(x: Padic, out: list[int]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Padic` | none | a p-adic number | none |
| `out` | `list[int]` | list that the call fills | a list with room for at least `x.prec` digits (at most 62) | none |

- **Result:** `int`. The count of digits written. A zero writes none.
- **Errors:** It fails when: `out` is too short. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

x = padic.from_rational(5, 1, 3, 4)
out = [0] * 8
count = padic.digits(x, out)
print(out[:count])
```

```text
[2, 3, 1, 3]
```

- **Method:** Read the unit in base `p`.

### `to_rational`

- **In plain words:** Finds the small fraction that a p-adic number stands for. Use it to get a readable answer back.
- **Call:** `def to_rational(x: Padic) -> tuple[int, int]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Padic` | none | a p-adic number with enough digits to hold the fraction | none |

- **Result:** `tuple[int, int]`. A pair `(top, bottom)` with the bottom above 0.
- **Errors:** It fails when: No small enough fraction fits the digits, or the numbers do not fit 128 bits. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

x = padic.from_rational(5, 1, 3, 4)
print(padic.to_rational(x))
```

```text
(1, 3)
```

- **Method:** Rational reconstruction: find the fraction whose parts are at most the square root of half the modulus.

### `mahler_coefficients`

- **In plain words:** Turns a list of sample values `f(0), f(1), ...` into the Mahler coefficients, which describe a function on whole numbers.
- **Call:** `def mahler_coefficients(values: list[Padic], out: list[Padic]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `values` | `list[Padic]` | none | 1 to 64 p-adic numbers with one prime | none |
| `out` | `list[Padic]` | list that the call fills | a list at least as long | none |

- **Result:** `int`. The count written (same as the input length).
- **Errors:** It fails when: `values` is empty, longer than 64, or mixes primes; `out` is too short; or a step overflows the power range. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

values = [padic.from_integer(5, n * n, 4) for n in range(4)]
out = [padic.from_integer(5, 1, 4)] * 4
count = padic.mahler_coefficients(values, out)
print(count)
print(out[:count])
```

```text
4
[Padic(p=5, unit=0, val=4, prec=0), Padic(p=5, unit=1, val=0, prec=4), Padic(p=5, unit=2, val=0, prec=4), Padic(p=5, unit=0, val=4, prec=0)]
```

- **Method:** Take repeated forward differences.

### `mahler_values`

- **In plain words:** Does the reverse of `mahler_coefficients`: it turns the coefficients back into the sample values.
- **Call:** `def mahler_values(coeffs: list[Padic], out: list[Padic]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coeffs` | `list[Padic]` | none | 1 to 64 p-adic numbers with one prime | none |
| `out` | `list[Padic]` | list that the call fills | a list at least as long | none |

- **Result:** `int`. The count written.
- **Errors:** It fails when: `coeffs` is empty, longer than 64, or mixes primes; `out` is too short; or a step overflows. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

coeffs = [padic.from_integer(5, c, 4) for c in (1, 2, 3)]
out = [padic.from_integer(5, 1, 4)] * 3
count = padic.mahler_values(coeffs, out)
print(count)
print(out[:count])
```

```text
3
[Padic(p=5, unit=1, val=0, prec=4), Padic(p=5, unit=3, val=0, prec=4), Padic(p=5, unit=8, val=0, prec=4)]
```

- **Method:** Sum with binomial weights, in place.

### `morita_gamma`

- **In plain words:** Gives Morita's p-adic gamma function, a smooth stand-in for the factorial on p-adic numbers. It is not the usual gamma function.
- **Call:** `def morita_gamma(x: Padic) -> Padic`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Padic` | none | a p-adic number with a prime up to 2^20 | a valuation of 0 or more, and an absolute precision of at least 1 |

- **Result:** `Padic`. A unit (valuation 0). Its precision is capped near 2^20 residues. Fields of `Padic`: see [Number types](#number-types).
- **Errors:** It fails when: The prime is above 2^20, the valuation is negative, or the absolute precision is below 1. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

x = padic.from_integer(5, 7, 4)
print(padic.morita_gamma(x))
```

```text
Padic(p=5, unit=481, val=0, prec=4)
```

- **Method:** Multiply the integers below `n` that `p` does not divide, with a sign, and extend by continuity.

### `factorial_unit`

- **In plain words:** Gives `n!` with all factors of `p` removed. Use it when only the part that `p` does not divide matters.
- **Call:** `def factorial_unit(p: int, n: int, prec: int) -> Padic`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `int` | none | a prime up to 2^20 | none |
| `n` | `int` | none | a whole number up to 2^64 - 1 | none |
| `prec` | `int` | digits | digits | at least 1, with `p^prec` at most 2^20 |

- **Result:** `Padic`. A p-adic number with valuation 0 and precision `prec`. Fields of `Padic`: see [Number types](#number-types).
- **Errors:** It fails when: `p` is not prime or is above 2^20, or `prec` is out of range. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

print(padic.factorial_unit(5, 10, 4))
```

```text
Padic(p=5, unit=152, val=0, prec=4)
```

- **Method:** Multiply complete blocks of residues modulo `p^prec` and recurse on `n/p`.

### `factorial_padic`

- **In plain words:** Gives `n!` as a p-adic number, with both the power of `p` and the digits.
- **Call:** `def factorial_padic(p: int, n: int, prec: int) -> Padic`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `int` | none | a prime up to 2^20 | none |
| `n` | `int` | none | a whole number | none |
| `prec` | `int` | digits | digits | at least 1, with `p^prec` at most 2^20 |

- **Result:** `Padic`. A p-adic number with precision `prec`. Fields of `Padic`: see [Number types](#number-types).
- **Errors:** It fails when: `p` or `prec` is out of range, or the power of `p` in `n!` is above 2^30. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

print(padic.factorial_padic(5, 10, 4))
```

```text
Padic(p=5, unit=152, val=2, prec=4)
```

- **Method:** Use Legendre's formula for the power and `factorial_unit` for the digits.

### `binomial_padic`

- **In plain words:** Gives "n choose k" as a p-adic number.
- **Call:** `def binomial_padic(p: int, n: int, k: int, prec: int) -> Padic`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `int` | none | a prime up to 2^20 | none |
| `n` | `int` | none | whole numbers with `k` not above `n` | none |
| `k` | `int` | none | whole numbers with `k` not above `n` | none |
| `prec` | `int` | digits | digits | at least 1, with `p^prec` at most 2^20 |

- **Result:** `Padic`. A p-adic number with precision `prec`. Fields of `Padic`: see [Number types](#number-types).
- **Errors:** It fails when: `p` or `prec` is out of range, `k` is above `n`, or the power of `p` is above 2^30. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

print(padic.binomial_padic(5, 10, 3, 4))
```

```text
Padic(p=5, unit=24, val=1, prec=4)
```

- **Method:** Divide the factorial units and use the binomial valuation.

### `roots_mod_p`

- **In plain words:** Finds every whole number from 0 to `p - 1` that makes the polynomial divisible by `p`. These are the starting points for exact roots.
- **Call:** `def roots_mod_p(p: int, coeffs: list[int], out: list[int]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `int` | none | a prime up to 2^20 | none |
| `coeffs` | `list[int]` | none | 1 to 33 whole numbers (64 bits) | none |
| `out` | `list[int]` | list that the call fills | room for at least `coeffs.len() - 1` roots | none |

- **Result:** `int`. The count of roots, listed once each in rising order.
- **Errors:** It fails when: `p` is out of range, `coeffs` is empty or too long, `out` is too short, or every coefficient is divisible by `p`. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

out = [0] * 4
count = padic.roots_mod_p(7, [-2, 0, 1], out)
print(out[:count])
```

```text
[3, 4]
```

- **Method:** Test every residue.

### `hensel_lift`

- **In plain words:** Improves one known root modulo `p` to many digits. Use it when the root is simple (the polynomial is not flat there).
- **Call:** `def hensel_lift(p: int, coeffs: list[int], a0: int, prec: int) -> Padic`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `int` | none | a prime | none |
| `coeffs` | `list[int]` | none | 1 to 33 whole numbers | none |
| `a0` | `int` | none | the known root | below `p` |
| `prec` | `int` | digits | digits | at least 1, `p^prec` at most 2^62 |

- **Result:** `Padic`. A p-adic number with absolute precision `prec`. Fields of `Padic`: see [Number types](#number-types).
- **Errors:** It fails when: `p` is not prime, `coeffs` has a bad length, `a0` is `p` or more, `prec` is out of range, or `a0` is not a simple root. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

print(padic.hensel_lift(7, [-2, 0, 1], 3, 4))
```

```text
Padic(p=7, unit=2166, val=0, prec=4)
```

- **Method:** Newton's method modulo `p^prec`.

### `hensel_lift_general`

- **In plain words:** Improves a root even when the polynomial is flat at the starting point, if the start is close enough.
- **Call:** `def hensel_lift_general(p: int, coeffs: list[int], a0: int, k: int, prec: int) -> Padic`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `int` | none | a prime | none |
| `coeffs` | `list[int]` | none | 1 to 33 whole numbers | none |
| `a0` | `int` | none | a start below `p^k` | none |
| `k` | `int` | none | the digits of `a0` | with `p^k` at most 2^62 |
| `prec` | `int` | digits | digits | at least 1 |

- **Result:** `Padic`. A p-adic number with absolute precision `prec`. Fields of `Padic`: see [Number types](#number-types).
- **Errors:** It fails when: An input is out of range, the derivative is 0, the start is not close enough to a root, or the work modulus is above 2^62. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

print(padic.hensel_lift_general(7, [-2, 0, 1], 3, 1, 4))
```

```text
Padic(p=7, unit=2166, val=0, prec=4)
```

- **Method:** Newton's method after dividing out the power of `p` of the derivative.

### `simple_roots`

- **In plain words:** Finds every simple root in the p-adic whole numbers, with many digits.
- **Call:** `def simple_roots(p: int, coeffs: list[int], prec: int, out: list[Padic]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `int` | none | a prime up to 2^20 | none |
| `coeffs` | `list[int]` | none | 1 to 33 whole numbers | none |
| `prec` | `int` | digits | digits | at least 1, `p^prec` at most 2^62 |
| `out` | `list[Padic]` | list that the call fills | room for `coeffs.len() - 1` roots | none |

- **Result:** `int`. The count of roots, in order modulo `p`. Double roots are skipped.
- **Errors:** It fails when: An input is out of range, or every coefficient is divisible by `p`. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

out = [padic.from_integer(7, 1, 4)] * 4
count = padic.simple_roots(7, [-2, 0, 1], 4, out)
print(count)
print(out[:count])
```

```text
2
[Padic(p=7, unit=2166, val=0, prec=4), Padic(p=7, unit=235, val=0, prec=4)]
```

- **Method:** Find roots modulo `p` and lift each with Newton's method.

### `newton_polygon`

- **In plain words:** Draws the "Newton polygon" of a polynomial: a lower outline that shows how big the roots are.
- **Call:** `def newton_polygon(p: int, coeffs: list[int], out: list[Vertex]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `int` | none | a prime | none |
| `coeffs` | `list[int]` | none | 1 to 33 whole numbers | not all 0 |
| `out` | `list[Vertex]` | list that the call fills | room for `coeffs.len()` corner points | none |

- **Result:** `int`. The count of corner points written. Each is a pair (index, valuation).
- **Errors:** It fails when: `p` is not prime, `coeffs` is empty, too long or all zero, or `out` is too short. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

out = [padic.Vertex(0, 0)] * 4
count = padic.newton_polygon(5, [25, 0, 1], out)
print(out[:count])
```

```text
[Vertex(degree=0, valuation=2), Vertex(degree=2, valuation=0)]
```

- **Method:** Take the lower convex hull of the points (index, valuation of the coefficient).

### `root_valuations`

- **In plain words:** Tells you the sizes of the roots of a polynomial without finding them.
- **Call:** `def root_valuations(p: int, coeffs: list[int], out: list[RootValuation]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `int` | none | a prime | none |
| `coeffs` | `list[int]` | none | 1 to 33 whole numbers | not all 0 |
| `out` | `list[RootValuation]` | list that the call fills | room for `coeffs.len()` triples | none |

- **Result:** `int`. The count of triples (top, bottom, count): a size as a fraction and how many roots have it.
- **Errors:** It fails when: `p` is not prime, `coeffs` is empty, too long or all zero, or `out` is too short. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

out = [padic.RootValuation(0, 1, 1)] * 4
count = padic.root_valuations(5, [25, 0, 1], out)
print(out[:count])
```

```text
[RootValuation(numerator=1, denominator=1, multiplicity=2)]
```

- **Method:** Read the slopes of the Newton polygon.

### `roots_in_zp`

- **In plain words:** Finds every root in the p-adic whole numbers, even double roots.
- **Call:** `def roots_in_zp(p: int, coeffs: list[int], prec: int, out: list[Padic]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `int` | none | a prime up to 2^20 | none |
| `coeffs` | `list[int]` | none | 1 to 33 whole numbers | degree at most 32 |
| `prec` | `int` | digits | digits | at least 1 |
| `out` | `list[Padic]` | list that the call fills | room for the degree many roots | none |

- **Result:** `int`. The count of roots found.
- **Errors:** It fails when: An input is out of range, every coefficient is divisible by `p`, a repeated root cannot be resolved, or the work modulus is above 2^62. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

out = [padic.from_integer(7, 1, 4)] * 4
count = padic.roots_in_zp(7, [-2, 0, 1], 4, out)
print(count)
print(out[:count])
```

```text
2
[Padic(p=7, unit=2166, val=0, prec=4), Padic(p=7, unit=235, val=0, prec=4)]
```

- **Method:** Search digit by digit and lift each branch.

### `sqrt`

- **In plain words:** Finds a square root of a p-adic number, if one exists.
- **Call:** `def sqrt(x: Padic) -> Padic`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Padic` | none | a p-adic number | For prime 2, it needs at least 3 good digits |

- **Result:** `Padic`. A root. For odd primes it keeps the precision. For prime 2 it loses one digit. Fields of `Padic`: see [Number types](#number-types).
- **Errors:** It fails when: `x` has an odd valuation, its unit is not a square, or (prime 2) it has fewer than 3 good digits. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

x = padic.from_integer(7, 2, 4)
print(padic.sqrt(x))
```

```text
Padic(p=7, unit=2166, val=0, prec=4)
```

- **Method:** Newton's method on the unit, then halve the valuation.

### `is_square`

- **In plain words:** Tells you whether a p-adic number has a square root. Use it when you do not need the root itself.
- **Call:** `def is_square(x: Padic) -> bool`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Padic` | none | a p-adic number | For prime 2, it needs at least 3 good digits |

- **Result:** `bool`. `True` or `False`. A zero gives `True`.
- **Errors:** It fails when: Prime 2 with an even valuation and fewer than 3 good digits. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

x = padic.from_integer(7, 2, 4)
print(padic.is_square(x))
```

```text
True
```

- **Method:** Check that the valuation is even and the unit is a square.

### `hilbert_symbol`

- **In plain words:** Gives the Hilbert symbol of two numbers: `1` if `a x^2 + b y^2 = 1` can be solved, `-1` if not.
- **Call:** `def hilbert_symbol(a: Padic, b: Padic) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `Padic` | none | nonzero p-adic numbers with the same prime | For prime 2, each needs at least 3 good digits |
| `b` | `Padic` | none | nonzero p-adic numbers with the same prime | For prime 2, each needs at least 3 good digits |

- **Result:** `int`. `1` or `-1`.
- **Errors:** It fails when: The primes differ, a number is zero, or prime 2 has too few digits. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

a = padic.from_integer(5, 2, 4)
b = padic.from_integer(5, 5, 4)
print(padic.hilbert_symbol(a, b))
```

```text
-1
```

- **Method:** Use the standard formula with Legendre symbols.

### `square_class`

- **In plain words:** Sorts a number into its "square class": two numbers share a class when one is the other times a square.
- **Call:** `def square_class(x: Padic) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Padic` | none | a nonzero p-adic number | For prime 2, it needs at least 3 good digits |

- **Result:** `int`. A small whole number that stands for the class.
- **Errors:** It fails when: `x` is a zero, or prime 2 has too few digits. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

x = padic.from_integer(5, 10, 4)
print(padic.square_class(x))
```

```text
10
```

- **Method:** Look at the valuation and the unit modulo 8 (prime 2) or the residue (odd prime).

### `form_discriminant`

- **In plain words:** Gives the square class of the product of the numbers on the diagonal of a quadratic form.
- **Call:** `def form_discriminant(diag: list[Padic]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `diag` | `list[Padic]` | none | 1 to 8 nonzero p-adic numbers with the same prime | For prime 2, each needs 3 good digits |

- **Result:** `int`. A small whole number (the class).
- **Errors:** It fails when: `diag` is empty, too long or mixes primes; an entry is zero or has too few digits; or the product is out of range. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

diag = [padic.from_integer(5, 2, 4), padic.from_integer(5, 3, 4)]
print(padic.form_discriminant(diag))
```

```text
1
```

- **Method:** Multiply the entries and take the square class.

### `hasse_invariant`

- **In plain words:** Gives a sign that, with the discriminant, tells quadratic forms apart.
- **Call:** `def hasse_invariant(diag: list[Padic]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `diag` | `list[Padic]` | none | 1 to 8 nonzero p-adic numbers with the same prime | For prime 2, each needs 3 good digits |

- **Result:** `int`. `1` or `-1`.
- **Errors:** It fails when: `diag` is empty, too long or mixes primes, or an entry is zero or has too few digits. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

diag = [padic.from_integer(5, 2, 4), padic.from_integer(5, 3, 4)]
print(padic.hasse_invariant(diag))
```

```text
1
```

- **Method:** Multiply the Hilbert symbols of all pairs of entries.

### `is_isotropic`

- **In plain words:** Tells you whether a quadratic form can be zero for some input that is not all zeros.
- **Call:** `def is_isotropic(diag: list[Padic]) -> bool`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `diag` | `list[Padic]` | none | 1 to 8 nonzero p-adic numbers with the same prime | For prime 2, each needs 3 good digits |

- **Result:** `bool`. `True` or `False`.
- **Errors:** It fails when: `diag` is empty, too long or mixes primes, an entry is zero or has too few digits, or the determinant is out of range. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

diag = [padic.from_integer(5, 1, 4), padic.from_integer(5, -1, 4)]
print(padic.is_isotropic(diag))
```

```text
True
```

- **Method:** Use the size of the form, the discriminant and the Hasse invariant.

### `log`

- **In plain words:** Gives the p-adic logarithm of a number. Use it to turn products into sums.
- **Call:** `def log(x: Padic) -> Padic`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Padic` | none | a p-adic number that is not zero | none |

- **Result:** `Padic`. A p-adic number known to the relative precision of `x`. Fields of `Padic`: see [Number types](#number-types).
- **Errors:** It fails when: `x` is a zero. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

x = padic.from_integer(5, 6, 4)
print(padic.log(x))
```

```text
Padic(p=5, unit=111, val=1, prec=3)
```

- **Method:** Use the series on the unit part. The factors `p` and `-1` give 0.

### `exp`

- **In plain words:** Gives the p-adic exponential of a number that is small enough to converge.
- **Call:** `def exp(x: Padic) -> Padic`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Padic` | none | a p-adic number with valuation at least 1 (at least 2 for prime 2) | A zero needs the same bound |

- **Result:** `Padic`. A unit. Its precision is the smaller of the input precision and the most that fits in 2^62. Fields of `Padic`: see [Number types](#number-types).
- **Errors:** It fails when: `x` is outside the range where the series converges. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

x = padic.from_integer(5, 5, 4)
print(padic.exp(x))
```

```text
Padic(p=5, unit=2956, val=0, prec=5)
```

- **Method:** Sum the series `x^k / k!`.

### `principal_unit`

- **In plain words:** Strips the power of `p` and the root-of-1 factor from a number, and leaves the part that is close to 1.
- **Call:** `def principal_unit(x: Padic) -> Padic`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Padic` | none | a p-adic number that is not zero | none |

- **Result:** `Padic`. A number that is 1 modulo `p` (modulo 4 for prime 2). Fields of `Padic`: see [Number types](#number-types).
- **Errors:** It fails when: `x` is a zero. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

x = padic.from_integer(5, 7, 4)
print(padic.principal_unit(x))
```

```text
Padic(p=5, unit=601, val=0, prec=4)
```

- **Method:** Divide by the Teichmuller factor of the unit.

### `unit_power`

- **In plain words:** Raises a number that is close to 1 to a p-adic power, not just a whole power.
- **Call:** `def unit_power(x: Padic, a: Padic) -> Padic`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Padic` | none | a unit that is 1 modulo `p` (modulo 4 for prime 2) | none |
| `a` | `Padic` | none | a p-adic number with the same prime and valuation 0 or more | none |

- **Result:** `Padic`. A p-adic number. Fields of `Padic`: see [Number types](#number-types).
- **Errors:** It fails when: `x` is not close to 1, `a` has a negative valuation, or the primes differ. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

x = padic.from_integer(5, 6, 4)
a = padic.from_integer(5, 5, 4)
print(padic.unit_power(x, a))
```

```text
Padic(p=5, unit=276, val=0, prec=4)
```

- **Method:** Raise `x` to a whole power that agrees with `a` to the needed digits.

### `principal_root`

- **In plain words:** Finds the n-th root of a number that is close to 1.
- **Call:** `def principal_root(x: Padic, n: int) -> Padic`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Padic` | none | a unit that is 1 modulo `p` (modulo 4 for prime 2) | none |
| `n` | `int` | none | a whole number from 1 up | not divisible by `p` |

- **Result:** `Padic`. The one root that is also close to 1. Fields of `Padic`: see [Number types](#number-types).
- **Errors:** It fails when: `x` is a zero or not close to 1, or `n` is 0 or divisible by `p`. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

x = padic.from_integer(5, 6, 4)
print(padic.principal_root(x, 3))
```

```text
Padic(p=5, unit=486, val=0, prec=4)
```

- **Method:** Raise `x` to the inverse of `n` modulo `p^precision`.

### `nth_root_count`

- **In plain words:** Counts how many n-th roots of 1 exist in the p-adic numbers.
- **Call:** `def nth_root_count(p: int, n: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `int` | none | a prime up to 2^20 | none |
| `n` | `int` | none | a whole number from 1 up | not divisible by `p` |

- **Result:** `int`. A count. It is the greatest common divisor of `n` and `p - 1` (1 for prime 2).
- **Errors:** It fails when: `p` is not prime or is above 2^20, or `n` is 0 or divisible by `p`. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

print(padic.nth_root_count(7, 3))
```

```text
3
```

- **Method:** Compute the greatest common divisor.

### `is_nth_power`

- **In plain words:** Tells you whether a number is an n-th power.
- **Call:** `def is_nth_power(x: Padic, n: int) -> bool`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Padic` | none | a p-adic number that is not zero | The prime is at most 2^20 |
| `n` | `int` | none | a whole number from 1 up | not divisible by the prime |

- **Result:** `bool`. `True` or `False`.
- **Errors:** It fails when: `x` is a zero, the prime is above 2^20, or `n` is 0 or divisible by the prime. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

x = padic.from_integer(7, 6, 4)
print(padic.is_nth_power(x, 3))
```

```text
True
```

- **Method:** Check that `n` divides the valuation and that the residue is an n-th power.

### `nth_root`

- **In plain words:** Finds an n-th root of a number, when one exists.
- **Call:** `def nth_root(x: Padic, n: int) -> Padic`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Padic` | none | a p-adic number that is not zero | with a valuation that `n` divides. The prime is at most 2^20 |
| `n` | `int` | none | a whole number from 1 up | not divisible by the prime |

- **Result:** `Padic`. A root with the relative precision of `x`. Fields of `Padic`: see [Number types](#number-types).
- **Errors:** It fails when: `x` is a zero or not an n-th power, the prime is above 2^20, or `n` is 0 or divisible by the prime. Cause and fix: `InvalidInputError` (also a `ValueError`) means that an input is not valid: correct the input. `NoValueError` (also an `ArithmeticError`) means that the inputs are valid but the result has no value: use other inputs. An integer outside its C range raises `OverflowError`: use a smaller number.
- **Example:**

```python
import pyrmathpadic as padic

x = padic.from_integer(7, 6, 4)
print(padic.nth_root(x, 3))
```

```text
Padic(p=7, unit=808, val=0, prec=4)
```

- **Method:** Take the root of the residue, then lift it with Newton's method.

## Errors

A failed call raises a subclass of `PadicError`. Catch `PadicError` for every package error.

```python
import pyrmathpadic as padic

try:
    padic.valuation(5, 0)
except padic.PadicError as error:
    print(type(error).__name__, error.kind_name, error.reason)
    print(error.status, error.kind, error.name, error.position)
```

```text
NoValueError no_value the valuation of 0 is infinite
2 2  None
```

The error classes:

- `InvalidInputError` (also a `ValueError`): an input is not valid, for example `p` is not a prime.
- `NoValueError` (also an `ArithmeticError`): the input is valid, but the result has no value.
- `NullPointerError`, `PanicError` and `UnknownError`: errors from the library layer. You do not expect them.
- `LibraryNotFoundError` (also an `OSError`): the package did not find its compiled library. Reinstall the wheel.
- `OverflowError` (built in): an integer is too big for its C type. The error comes before the call.

An error has these attributes:

- `status`: the numeric status code.
- `kind`: the `Kind` value, for example `Kind.NO_VALUE`.
- `kind_name`: the name of the kind, as text.
- `name`: the name of the input that the error is about.
- `reason`: a sentence that tells the cause.
- `position`: the position in a list, or `None`.

Because `InvalidInputError` is also a `ValueError`, you can catch it with the built-in class:

```python
import pyrmathpadic as padic

try:
    padic.valuation(4, 12)
except ValueError as error:
    print(type(error).__name__, error.reason)
```

```text
InvalidInputError must be a prime
```

The [Python guide](https://github.com/ricemath/ricemath-padic/blob/main/docs/python.md) explains how the package works inside.

## Number types

- All numbers that you give are Python `int` values. All results are exact integers.
- `Padic(p, unit, val, prec)`: a p-adic number. The field `p` is the prime. The field `unit` is the digits as one integer that `p` does not divide (0 for a zero). The field `val` is the power of `p` in front. The field `prec` is the count of known digits. The value is `p**val * unit + O(p**(val + prec))`.
- `Vertex(degree, valuation)`: one corner of a Newton polygon. The field `degree` is the power of `x`. The field `valuation` is the valuation of that coefficient.
- `RootValuation(numerator, denominator, multiplicity)`: the valuation `numerator / denominator` of a group of roots, and how many roots have it.
- A function that gives several values takes an `out` list and returns the count of values that it wrote.
- A function that gives a fraction gives a `tuple` of two `int` values.

## Accuracy

The tests compare results for equality, with no tolerance. The largest error is 0 for every compared result.
The validation report counts 4315 reference rows over 26 functions.
3347 rows equal an exact Python oracle, and 968 rows expect an error.
Read the [validation report](https://github.com/ricemath/ricemath-padic/blob/main/docs/validation-report.json) for all numbers.

## Release notes

Newest first. The [full change log](https://github.com/ricemath/ricemath-padic/blob/main/CHANGELOG.md) has all notes.

### 0.1.2 (2026-12-14)

- No user-visible change after 0.1.1 yet.

### 0.1.1 (2026-12-10)

- First release of `pyrmathpadic` on PyPI. It has the same functions as the Rust crate `ricemath-padic` 0.1.1.
- The wheel is one abi3 file for each platform and needs Python 3.11 or later.

### 0.1.0 (Rust crate only, 2026-12-08)

- The first release of the Rust crate. It has no Python package. The functions of this release are all in `pyrmathpadic` 0.1.1.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-padic/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
