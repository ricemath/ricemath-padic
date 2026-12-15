# ricemath-padic

**Languages:** [Rust](https://github.com/ricemath/ricemath-padic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-padic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-padic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-padic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-padic/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-padic/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-padic/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-padic/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-padic/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#vb)

**Perl install:** run `cpanm Math::RiceMath::Padic`. See [docs/perl.md](https://github.com/ricemath/ricemath-padic/blob/main/docs/perl.md) for details.

**Ada install:** run `alr with ricemath_padic`. See [docs/ada.md](https://github.com/ricemath/ricemath-padic/blob/main/docs/ada.md) for details.

`ricemath-padic` is a library for a kind of number called a p-adic number. A p-adic number is a way to look at whole numbers and fractions through one prime number `p`. Two numbers are "close" when their difference is divisible by many factors of `p`. The library keeps an exact count of the digits that you know, so the answer never claims more than the data supports. People use it in number theory and computer algebra. Example: you want a square root of 2 that works modulo 7, then modulo 49, then modulo 343. The library finds the root 3 modulo 7 and improves it to as many digits as you ask for. All results are exact.

Words to know:

- **Prime number:** a whole number above 1 that only 1 and itself divide, for example 2, 3, 5, 7.
- **p-adic number:** a number written with digits in base `p`, with a power of `p` in front. The digits run to the left, not to the right.
- **Valuation:** how many times `p` divides a number. A number with many factors of `p` has a high valuation.
- **Unit:** the part of a number that `p` does not divide.
- **Precision:** how many digits of a number are known. Relative precision counts digits from the first digit. Absolute precision counts from the power of `p` where the error starts.
- **Zero with precision:** a number known only to be divisible by a power of `p`. It is written `O(p^a)`.
- **Modulo:** "modulo `m`" means that you keep only the remainder after division by `m`.
- **Residue:** the remainder after division by `p`.
- **Root of a polynomial:** a number that makes the polynomial equal to 0.
- **Hensel lifting:** a method that improves a root modulo `p` into a root with many more digits.
- **Newton polygon:** a picture made from the valuations of the coefficients of a polynomial. It shows the sizes of the roots.
- **Square class:** two numbers are in one class when one is the other times a square.
- **Hilbert symbol:** a sign, 1 or -1, that tells whether a certain equation with two squares can be solved.
- **Quadratic form:** a sum such as `a x^2 + b y^2`. The numbers on the diagonal are `a` and `b`.
- **Teichmuller representative:** the root of 1 that has a given last digit.
- **Mahler coefficients:** numbers that describe a function on the whole numbers, built from differences of its values.
- **Morita gamma:** a p-adic version of the factorial function.

- `no_std`: the crate works without the standard library.
- It does not allocate and has no unsafe code.
- It does not use floating point. Every result is exact integer arithmetic, so `f32` and `f64` are not used.
- It gives the same result on every platform.
- It has no dependency.

## Install

```sh
cargo add ricemath-padic
```

Or add this line to the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-padic = "0.1"
```

- Releases: 0.1.0 and 0.1.1 on crates.io, both from 2026-12-08.
- Rust version: 1.85 or later.
- Platforms: every platform that Rust supports. The crate has no platform code.
- Feature `std`: on by default. For `no_std`, set `default-features = false` on the dependency.
- Import: `use ricemath_padic::{valuation, from_rational, to_rational, Padic, Error};`

## Quick start

This program finds a p-adic valuation and expands a rational number. It prints a result.

```rust
use ricemath_padic::{digits, from_rational, to_rational, valuation};

assert_eq!(valuation(5, 250), Ok(3)); // 250 = 2 * 5^3
let x = from_rational(5, 1, 3, 4).unwrap(); // 1/3 in Z_5, known modulo 5^4
assert_eq!((x.valuation(), x.unit(), x.precision()), (0, 417, 4));
let mut out = [0; 62];
let n = digits(&x, &mut out).unwrap(); // base-5 digits, lowest first
assert_eq!(out[..n], [2, 3, 1, 3]);
assert_eq!(to_rational(&x), Ok((1, 3))); // rational reconstruction
```

This program shows an error. A call with a wrong input gives an `Error`. It does not panic.

```rust
use ricemath_padic::{Error, from_rational, valuation};

assert!(matches!(valuation(5, 0), Err(Error::NoValue { .. })));
assert!(matches!(valuation(4, 8), Err(Error::InvalidInput { name: "p", .. })));
let bad = from_rational(5, 1, 0, 4);
assert!(matches!(bad, Err(Error::InvalidInput { name: "den", .. })));
```

For a guide by task, see the [guide index and function chooser](https://github.com/ricemath/ricemath-padic/blob/main/docs/guide/index.md).

To choose a function by task, read one of these guides:

- [p-adic valuation of an integer, rational, factorial (Legendre) or binomial coefficient](https://github.com/ricemath/ricemath-padic/blob/main/docs/guide/compute-p-adic-valuation-of-integer-factorial-binomial.md)
- [p-adic expansion and digits of a rational number, and rational reconstruction](https://github.com/ricemath/ricemath-padic/blob/main/docs/guide/convert-rational-to-p-adic-digits-and-back.md)
- [p-adic arithmetic with precision tracking: add, subtract, multiply, divide, invert, power](https://github.com/ricemath/ricemath-padic/blob/main/docs/guide/p-adic-arithmetic-with-precision-tracking.md)
- [Polynomial roots modulo p and Hensel lifting to higher p-adic precision](https://github.com/ricemath/ricemath-padic/blob/main/docs/guide/hensel-lifting-polynomial-roots.md)
- [p-adic square roots, the square test in Q_p and Teichmuller representatives](https://github.com/ricemath/ricemath-padic/blob/main/docs/guide/p-adic-square-roots-and-teichmuller.md)
- [p-adic logarithm, p-adic exponential and Morita's p-adic gamma function](https://github.com/ricemath/ricemath-padic/blob/main/docs/guide/p-adic-logarithm-exponential-and-morita-gamma.md)

## Functions

All numbers are dimensionless. `p` is a prime. `prec` is a number of base-p digits. The crate root also has the constants `MAX_MODULUS` (2^62), `MAX_VALUATION` (2^30) and `VERSION`.

| Function | Group | What it does |
|---|---|---|
| [`add`](#add) | Doing arithmetic | Adds two p-adic numbers. |
| [`div`](#div) | Doing arithmetic | Divides one p-adic number by another. |
| [`inverse`](#inverse) | Doing arithmetic | Gives `1 / x`. |
| [`mul`](#mul) | Doing arithmetic | Multiplies two p-adic numbers. |
| [`neg`](#neg) | Doing arithmetic | Flips the sign of a p-adic number. |
| [`pow`](#pow) | Doing arithmetic | Raises a p-adic number to a whole power. |
| [`sub`](#sub) | Doing arithmetic | Subtracts one p-adic number from another. |
| [`from_integer`](#from_integer) | Making p-adic numbers | Turns a whole number into a p-adic number. |
| [`from_rational`](#from_rational) | Making p-adic numbers | Turns a fraction into a p-adic number. |
| [`digits`](#digits) | Digits and fractions | Writes the digits of a p-adic number into your list, lowest digit first. |
| [`from_digits`](#from_digits) | Making p-adic numbers | Builds a p-adic number from its digits, lowest digit first. |
| [`mahler_coefficients`](#mahler_coefficients) | Digits and fractions | Turns a list of sample values `f(0), f(1), ...` into the Mahler coefficients, which describe a function on whole numbers. |
| [`mahler_values`](#mahler_values) | Digits and fractions | Does the reverse of `mahler_coefficients`: it turns the coefficients back into the sample values. |
| [`to_rational`](#to_rational) | Digits and fractions | Finds the small fraction that a p-adic number stands for. |
| [`binomial_padic`](#binomial_padic) | Special functions | Gives "n choose k" as a p-adic number. |
| [`factorial_padic`](#factorial_padic) | Special functions | Gives `n!` as a p-adic number, with both the power of `p` and the digits. |
| [`factorial_unit`](#factorial_unit) | Special functions | Gives `n!` with all factors of `p` removed. |
| [`morita_gamma`](#morita_gamma) | Special functions | Gives Morita's p-adic gamma function, a smooth stand-in for the factorial on p-adic numbers. |
| [`hensel_lift`](#hensel_lift) | Polynomial roots | Improves one known root modulo `p` to many digits. |
| [`hensel_lift_general`](#hensel_lift_general) | Polynomial roots | Improves a root even when the polynomial is flat at the starting point, if the start is close enough. |
| [`newton_polygon`](#newton_polygon) | Polynomial roots | Draws the "Newton polygon" of a polynomial: a lower outline that shows how big the roots are. |
| [`root_valuations`](#root_valuations) | Polynomial roots | Tells you the sizes of the roots of a polynomial without finding them. |
| [`roots_in_zp`](#roots_in_zp) | Polynomial roots | Finds every root in the p-adic whole numbers, even double roots. |
| [`roots_mod_p`](#roots_mod_p) | Polynomial roots | Finds every whole number from 0 to `p - 1` that makes the polynomial divisible by `p`. |
| [`simple_roots`](#simple_roots) | Polynomial roots | Finds every simple root in the p-adic whole numbers, with many digits. |
| [`exp`](#exp) | Logarithm, exponential and roots of order n | Gives the p-adic exponential of a number that is small enough to converge. |
| [`is_nth_power`](#is_nth_power) | Logarithm, exponential and roots of order n | Tells you whether a number is an n-th power. |
| [`log`](#log) | Logarithm, exponential and roots of order n | Gives the p-adic logarithm of a number. |
| [`nth_root`](#nth_root) | Logarithm, exponential and roots of order n | Finds an n-th root of a number, when one exists. |
| [`nth_root_count`](#nth_root_count) | Logarithm, exponential and roots of order n | Counts how many n-th roots of 1 exist in the p-adic numbers. |
| [`principal_root`](#principal_root) | Logarithm, exponential and roots of order n | Finds the n-th root of a number that is close to 1. |
| [`principal_unit`](#principal_unit) | Logarithm, exponential and roots of order n | Strips the power of `p` and the root-of-1 factor from a number, and leaves the part that is close to 1. |
| [`unit_power`](#unit_power) | Logarithm, exponential and roots of order n | Raises a number that is close to 1 to a p-adic power, not just a whole power. |
| [`form_discriminant`](#form_discriminant) | Square roots and quadratic forms | Gives the square class of the product of the numbers on the diagonal of a quadratic form. |
| [`hasse_invariant`](#hasse_invariant) | Square roots and quadratic forms | Gives a sign that, with the discriminant, tells quadratic forms apart. |
| [`hilbert_symbol`](#hilbert_symbol) | Square roots and quadratic forms | Gives the Hilbert symbol of two numbers: `1` if `a x^2 + b y^2 = 1` can be solved, `-1` if not. |
| [`is_isotropic`](#is_isotropic) | Square roots and quadratic forms | Tells you whether a quadratic form can be zero for some input that is not all zeros. |
| [`is_square`](#is_square) | Square roots and quadratic forms | Tells you whether a p-adic number has a square root. |
| [`sqrt`](#sqrt) | Square roots and quadratic forms | Finds a square root of a p-adic number, if one exists. |
| [`square_class`](#square_class) | Square roots and quadratic forms | Sorts a number into its "square class": two numbers share a class when one is the other times a square. |
| [`teichmuller`](#teichmuller) | Making p-adic numbers | Gives the "cleanest" p-adic number that has the same last digit as `a`. |
| [`binomial_valuation`](#binomial_valuation) | Size of a number (valuation) | Tells you how many times your prime divides "n choose k", the number of ways to pick `k` items from `n`. |
| [`factorial_valuation`](#factorial_valuation) | Size of a number (valuation) | Tells you how many times your prime divides `n!` (1 x 2 x . |
| [`padic_abs`](#padic_abs) | Size of a number (valuation) | Tells you how "big" a fraction is when you look at it through your prime. |
| [`rational_valuation`](#rational_valuation) | Size of a number (valuation) | Tells you how many times your prime divides a fraction. |
| [`valuation`](#valuation) | Methods of the `Padic` type | Reads the power of `p` that stands in front of the digits. |

### `add`

- **In plain words:** Adds two p-adic numbers. The answer is only as exact as the less exact input.
- **Call:**

  ```rust
  pub fn add(a: &Padic, b: &Padic) -> Result<Padic, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `&Padic` | none (p-adic number) | p-adic numbers with the same prime | any value of the type |
  | `b` | `&Padic` | none (p-adic number) | p-adic numbers with the same prime | any value of the type |

- **Result:** type `Result<Padic, Error>`. Unit: none. The sum. It keeps the smaller absolute precision.
- **Errors:**
  - `Error::InvalidInput`. Cause: The primes differ. Change the input that the `name` field of the error names.
  - `Error::NoValue`. Cause: The result power is out of range (beyond 2^30). Use an input that has a result. The `reason` field says why there is none.
- **Example:**

  ```rust
  use ricemath_padic::{add, from_integer};

  let a = from_integer(5, 7, 4).unwrap();
  let b = from_integer(5, 3, 4).unwrap();
  let y = add(&a, &b).unwrap();
  println!("{:?}", (y.valuation(), y.unit(), y.precision()));
  ```

  Printed result:

  ```text
  (1, 2, 3)
  ```

  The printed tuple is `(valuation, unit, precision)`. A zero shows as its absolute precision, unit 0 and precision 0.

- **Method:** Add the aligned digits and cut to the smaller precision.

### `div`

- **In plain words:** Divides one p-adic number by another.
- **Call:**

  ```rust
  pub fn div(a: &Padic, b: &Padic) -> Result<Padic, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `&Padic` | none (p-adic number) | p-adic numbers with the same prime | `b` may not be a zero |
  | `b` | `&Padic` | none (p-adic number) | p-adic numbers with the same prime | `b` may not be a zero |

- **Result:** type `Result<Padic, Error>`. Unit: none. The quotient. It keeps the smaller relative precision.
- **Errors:**
  - `Error::InvalidInput`. Cause: The primes differ. Change the input that the `name` field of the error names.
  - `Error::NoValue`. Cause: `b` is a zero. Use an input that has a result. The `reason` field says why there is none.
  - `Error::InvalidInput`. Cause: The result power is out of range. Change the input that the `name` field of the error names.
- **Example:**

  ```rust
  use ricemath_padic::{div, from_integer};

  let a = from_integer(5, 7, 4).unwrap();
  let b = from_integer(5, 3, 4).unwrap();
  let y = div(&a, &b).unwrap();
  println!("{:?}", (y.valuation(), y.unit(), y.precision()));
  ```

  Printed result:

  ```text
  (0, 419, 4)
  ```

  The printed tuple is `(valuation, unit, precision)`. A zero shows as its absolute precision, unit 0 and precision 0.

- **Method:** Multiply `a` by the inverse of the unit of `b`.

### `inverse`

- **In plain words:** Gives `1 / x`. Use it when you need to divide by `x` later.
- **Call:**

  ```rust
  pub fn inverse(x: &Padic) -> Result<Padic, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `&Padic` | none (p-adic number) | a p-adic number that is not zero | any value of the type |

- **Result:** type `Result<Padic, Error>`. Unit: none. The inverse, with the same relative precision.
- **Errors:**
  - `Error::NoValue`. Cause: `x` is a zero. Use an input that has a result. The `reason` field says why there is none.
- **Example:**

  ```rust
  use ricemath_padic::{from_integer, inverse};

  let a = from_integer(5, 7, 4).unwrap();
  let y = inverse(&a).unwrap();
  println!("{:?}", (y.valuation(), y.unit(), y.precision()));
  ```

  Printed result:

  ```text
  (0, 268, 4)
  ```

  The printed tuple is `(valuation, unit, precision)`. A zero shows as its absolute precision, unit 0 and precision 0.

- **Method:** Invert the unit modulo `p^precision` and negate the valuation.

### `mul`

- **In plain words:** Multiplies two p-adic numbers.
- **Call:**

  ```rust
  pub fn mul(a: &Padic, b: &Padic) -> Result<Padic, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `&Padic` | none (p-adic number) | p-adic numbers with the same prime | any value of the type |
  | `b` | `&Padic` | none (p-adic number) | p-adic numbers with the same prime | any value of the type |

- **Result:** type `Result<Padic, Error>`. Unit: none. The product. It keeps the smaller relative precision (number of good digits).
- **Errors:**
  - `Error::InvalidInput`. Cause: The primes differ. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: The result power is out of range. Change the input that the `name` field of the error names.
- **Example:**

  ```rust
  use ricemath_padic::{from_integer, mul};

  let a = from_integer(5, 7, 4).unwrap();
  let b = from_integer(5, 3, 4).unwrap();
  let y = mul(&a, &b).unwrap();
  println!("{:?}", (y.valuation(), y.unit(), y.precision()));
  ```

  Printed result:

  ```text
  (0, 21, 4)
  ```

  The printed tuple is `(valuation, unit, precision)`. A zero shows as its absolute precision, unit 0 and precision 0.

- **Method:** Multiply the units, add the valuations and cut to the smaller precision.

### `neg`

- **In plain words:** Flips the sign of a p-adic number.
- **Call:**

  ```rust
  pub fn neg(x: &Padic) -> Padic
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `&Padic` | none (p-adic number) | a p-adic number | any value of the type |

- **Result:** type `Padic`. Unit: none. The negative of `x`, with the same precision.
- **Errors:**
  - `Error::NoValue`. Cause: It never fails. Use an input that has a result. The `reason` field says why there is none.
- **Example:**

  ```rust
  use ricemath_padic::{from_integer, neg};

  let a = from_integer(5, 7, 4).unwrap();
  let y = neg(&a);
  println!("{:?}", (y.valuation(), y.unit(), y.precision()));
  ```

  Printed result:

  ```text
  (0, 618, 4)
  ```

  The printed tuple is `(valuation, unit, precision)`. A zero shows as its absolute precision, unit 0 and precision 0.

- **Method:** Subtract the unit from `p^precision` and keep the valuation.

### `pow`

- **In plain words:** Raises a p-adic number to a whole power. A negative power divides.
- **Call:**

  ```rust
  pub fn pow(x: &Padic, e: i64) -> Result<Padic, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `&Padic` | none (p-adic number) | a p-adic number | any value of the type |
  | `e` | `i64` | none | a whole number (64 bits) | positive, zero or negative |

- **Result:** type `Result<Padic, Error>`. Unit: none. `x` to the power `e`, with the same relative precision.
- **Errors:**
  - `Error::NoValue`. Cause: `x` is a zero and `e` is 0. Use an input that has a result. The `reason` field says why there is none.
  - `Error::NoValue`. Cause: Less. Use an input that has a result. The `reason` field says why there is none.
  - `Error::InvalidInput`. Cause: The result power is out of range. Change the input that the `name` field of the error names.
- **Example:**

  ```rust
  use ricemath_padic::{from_integer, pow};

  let a = from_integer(5, 7, 4).unwrap();
  let y = pow(&a, 3).unwrap();
  println!("{:?}", (y.valuation(), y.unit(), y.precision()));
  ```

  Printed result:

  ```text
  (0, 343, 4)
  ```

  The printed tuple is `(valuation, unit, precision)`. A zero shows as its absolute precision, unit 0 and precision 0.

- **Method:** Repeated squaring modulo `p^precision`.

### `sub`

- **In plain words:** Subtracts one p-adic number from another. A zero answer means only that the two agree to their precision.
- **Call:**

  ```rust
  pub fn sub(a: &Padic, b: &Padic) -> Result<Padic, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `&Padic` | none (p-adic number) | p-adic numbers with the same prime | any value of the type |
  | `b` | `&Padic` | none (p-adic number) | p-adic numbers with the same prime | any value of the type |

- **Result:** type `Result<Padic, Error>`. Unit: none. The difference. It keeps the smaller absolute precision.
- **Errors:**
  - `Error::InvalidInput`. Cause: The primes differ. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: The result power is out of range. Change the input that the `name` field of the error names.
- **Example:**

  ```rust
  use ricemath_padic::{from_integer, sub};

  let a = from_integer(5, 7, 4).unwrap();
  let b = from_integer(5, 3, 4).unwrap();
  let y = sub(&a, &b).unwrap();
  println!("{:?}", (y.valuation(), y.unit(), y.precision()));
  ```

  Printed result:

  ```text
  (0, 4, 4)
  ```

  The printed tuple is `(valuation, unit, precision)`. A zero shows as its absolute precision, unit 0 and precision 0.

- **Method:** Add `a` and the negation of `b`.

### `from_integer`

- **In plain words:** Turns a whole number into a p-adic number. Use it to enter your data.
- **Call:**

  ```rust
  pub fn from_integer(p: u64, n: i128, prec: u32) -> Result<Padic, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `u64` | none (a prime) | a prime | any value of the type |
  | `n` | `i128` | none | a whole number (128 bits) | any value of the type |
  | `prec` | `u32` | base-p digits | how many base-`p` digits to keep | at least 1, and `p^prec` at most 2^62 |

- **Result:** type `Result<Padic, Error>`. Unit: none. A p-adic number. The number 0 gives a zero with the stated precision.

  Used by this and other functions: `Padic`. A `Padic` is a p-adic number `p^val * unit + O(p^(val + prec))`. It has four fields. The fields are private. Read them with these methods:

  - `p`: the prime. Read it with `prime()` (`u64`).
  - `val`: the valuation, an exponent of `p`. Read it with `valuation()` (`i32`). Its limit is +-`MAX_VALUATION` (2^30).
  - `unit`: the part that `p` does not divide, a number below `p^prec`. Read it with `unit()` (`u64`).
  - `prec`: the relative precision, a count of base-p digits. Read it with `precision()` (`u32`). `p^prec` is at most `MAX_MODULUS` (2^62).

  A zero is `O(p^a)`: `unit()` is 0 and `precision()` is 0. `is_zero()` tests for it. `absolute_precision()` gives `val + prec` (`i64`). `Padic::new(p, val, unit, prec)` and `Padic::zero(p, absolute_precision)` make a value.
- **Errors:**
  - `Error::InvalidInput`. Cause: `p` is not prime. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: `prec` is 0. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: `p^prec` is more than 2^62. Change the input that the `name` field of the error names.
- **Example:**

  ```rust
  use ricemath_padic::{from_integer};

  let y = from_integer(5, 250, 6).unwrap();
  println!("{:?}", (y.valuation(), y.unit(), y.precision()));
  ```

  Printed result:

  ```text
  (3, 2, 6)
  ```

  The printed tuple is `(valuation, unit, precision)`. A zero shows as its absolute precision, unit 0 and precision 0.

- **Method:** Reduce `n` modulo `p^prec` and store the digits.

### `from_rational`

- **In plain words:** Turns a fraction into a p-adic number. Use it when your data is a fraction such as 3/7.
- **Call:**

  ```rust
  pub fn from_rational(p: u64, num: i128, den: i128, prec: u32) -> Result<Padic, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `u64` | none (a prime) | a prime | any value of the type |
  | `num` | `i128` | none | whole numbers, the top and bottom | `den` may not be 0 |
  | `den` | `i128` | none | whole numbers, the top and bottom | `den` may not be 0 |
  | `prec` | `u32` | base-p digits | digits to keep | at least 1, `p^prec` at most 2^62 |

- **Result:** type `Result<Padic, Error>`. Unit: none. A p-adic number.
- **Errors:**
  - `Error::InvalidInput`. Cause: `p` is not prime. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: `den` is 0. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: `prec` is 0. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: `p^prec` is more than 2^62. Change the input that the `name` field of the error names.
- **Example:**

  ```rust
  use ricemath_padic::{from_rational};

  let y = from_rational(5, 1, 3, 4).unwrap();
  println!("{:?}", (y.valuation(), y.unit(), y.precision()));
  ```

  Printed result:

  ```text
  (0, 417, 4)
  ```

  The printed tuple is `(valuation, unit, precision)`. A zero shows as its absolute precision, unit 0 and precision 0.

- **Method:** Divide `num` by `den` using exact modular arithmetic.

### `digits`

- **In plain words:** Writes the digits of a p-adic number into your list, lowest digit first.
- **Call:**

  ```rust
  pub fn digits(x: &Padic, out: &mut [u64]) -> Result<usize, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `&Padic` | none (p-adic number) | a p-adic number | any value of the type |
  | `out` | `&mut [u64]` | none (output list) | a list with room for at least `x.precision()` digits (at most 62) | any value of the type |

- **Result:** type `Result<usize, Error>`. Unit: none. The count of digits written. A zero writes none.
- **Errors:**
  - `Error::InvalidInput`. Cause: `out` is too short. Change the input that the `name` field of the error names.
- **Example:**

  ```rust
  use ricemath_padic::{digits, from_rational};

  let x = from_rational(5, 1, 3, 4).unwrap();
  let mut out = [0u64; 62];
  let n = digits(&x, &mut out).unwrap();
  println!("{:?}", &out[..n]);
  ```

  Printed result:

  ```text
  [2, 3, 1, 3]
  ```

- **Method:** Read the unit in base `p`.

### `from_digits`

- **In plain words:** Builds a p-adic number from its digits, lowest digit first.
- **Call:**

  ```rust
  pub fn from_digits(p: u64, val: i32, digits: &[u64]) -> Result<Padic, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `u64` | none (a prime) | a prime | any value of the type |
  | `val` | `i32` | exponent of p | the power of `p` of the first digit | from -2^30 to 2^30 |
  | `digits` | `&[u64]` | none | a list of 1 or more digits | each below `p`, with `p^length` at most 2^62 |

- **Result:** type `Result<Padic, Error>`. Unit: none. A p-adic number.
- **Errors:**
  - `Error::InvalidInput`. Cause: `p` is not prime. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: `val` is out of range. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: `digits` is empty. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: A digit is `p`. Change the input that the `name` field of the error names.
  - `Error::NoValue`. Cause: More. Use an input that has a result. The `reason` field says why there is none.
  - `Error::InvalidInput`. Cause: There are too many digits. It also fails when the final power is out of range. Change the input that the `name` field of the error names.
- **Example:**

  ```rust
  use ricemath_padic::{from_digits};

  let y = from_digits(5, 0, &[2, 3, 1, 3]).unwrap();
  println!("{:?}", (y.valuation(), y.unit(), y.precision()));
  ```

  Printed result:

  ```text
  (0, 417, 4)
  ```

  The printed tuple is `(valuation, unit, precision)`. A zero shows as its absolute precision, unit 0 and precision 0.

- **Method:** Sum `digit[i] x p^i`, multiply by `p^val` and store the result in normal form.

### `mahler_coefficients`

- **In plain words:** Turns a list of sample values `f(0), f(1), ...` into the Mahler coefficients, which describe a function on whole numbers.
- **Call:**

  ```rust
  pub fn mahler_coefficients(values: &[Padic], out: &mut [Padic]) -> Result<usize, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `values` | `&[Padic]` | none (p-adic number) | 1 to 64 p-adic numbers with one prime | any value of the type |
  | `out` | `&mut [Padic]` | none (p-adic number) | a list at least as long | any value of the type |

- **Result:** type `Result<usize, Error>`. Unit: none. The count written (same as the input length).
- **Errors:**
  - `Error::InvalidInput`. Cause: `values` is empty. Change the input that the `name` field of the error names.
  - `Error::NoValue`. Cause: Longer than 64. Use an input that has a result. The `reason` field says why there is none.
  - `Error::InvalidInput`. Cause: Mixes primes. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: `out` is too short. Change the input that the `name` field of the error names.
  - `Error::NoValue`. Cause: Or a step overflows the power range. Use an input that has a result. The `reason` field says why there is none.
- **Example:**

  ```rust
  use ricemath_padic::{Padic, from_integer, mahler_coefficients};

  let zero = Padic::zero(5, 4).unwrap();
  let values = [0, 1, 4, 9].map(|i| from_integer(5, i, 4).unwrap());
  let mut out = [zero; 4];
  let n = mahler_coefficients(&values, &mut out).unwrap();
  println!("{:?}", out[..n].iter().map(|c| (c.valuation(), c.unit(), c.precision())).collect::<Vec<_>>());
  ```

  Printed result:

  ```text
  [(4, 0, 0), (0, 1, 4), (0, 2, 4), (4, 0, 0)]
  ```

  The printed tuple is `(valuation, unit, precision)`. A zero shows as its absolute precision, unit 0 and precision 0.

- **Method:** Take repeated forward differences.

### `mahler_values`

- **In plain words:** Does the reverse of `mahler_coefficients`: it turns the coefficients back into the sample values.
- **Call:**

  ```rust
  pub fn mahler_values(coeffs: &[Padic], out: &mut [Padic]) -> Result<usize, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coeffs` | `&[Padic]` | none (p-adic number) | 1 to 64 p-adic numbers with one prime | any value of the type |
  | `out` | `&mut [Padic]` | none (p-adic number) | a list at least as long | any value of the type |

- **Result:** type `Result<usize, Error>`. Unit: none. The count written.
- **Errors:**
  - `Error::InvalidInput`. Cause: `coeffs` is empty. Change the input that the `name` field of the error names.
  - `Error::NoValue`. Cause: Longer than 64. Use an input that has a result. The `reason` field says why there is none.
  - `Error::InvalidInput`. Cause: Mixes primes. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: `out` is too short. Change the input that the `name` field of the error names.
  - `Error::NoValue`. Cause: Or a step overflows. Use an input that has a result. The `reason` field says why there is none.
- **Example:**

  ```rust
  use ricemath_padic::{Padic, from_integer, mahler_values};

  let zero = Padic::zero(5, 4).unwrap();
  let coeffs = [0, 1, 2, 0].map(|i| from_integer(5, i, 4).unwrap());
  let mut out = [zero; 4];
  let n = mahler_values(&coeffs, &mut out).unwrap();
  println!("{:?}", out[..n].iter().map(|c| (c.valuation(), c.unit(), c.precision())).collect::<Vec<_>>());
  ```

  Printed result:

  ```text
  [(4, 0, 0), (0, 1, 4), (0, 4, 4), (0, 9, 4)]
  ```

  The printed tuple is `(valuation, unit, precision)`. A zero shows as its absolute precision, unit 0 and precision 0.

- **Method:** Sum with binomial weights, in place.

### `to_rational`

- **In plain words:** Finds the small fraction that a p-adic number stands for. Use it to get a readable answer back.
- **Call:**

  ```rust
  pub fn to_rational(x: &Padic) -> Result<(i128, i128), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `&Padic` | none (p-adic number) | a p-adic number with enough digits to hold the fraction | any value of the type |

- **Result:** type `Result<(i128, i128), Error>`. Unit: none. A pair `(top, bottom)` with the bottom above 0.
- **Errors:**
  - `Error::InvalidInput`. Cause: No small enough fraction fits the digits. Change the input that the `name` field of the error names.
  - `Error::NoValue`. Cause: The numbers do not fit 128 bits. Use an input that has a result. The `reason` field says why there is none.
- **Example:**

  ```rust
  use ricemath_padic::{from_rational, to_rational};

  let x = from_rational(5, 1, 3, 4).unwrap();
  println!("{:?}", to_rational(&x));
  ```

  Printed result:

  ```text
  Ok((1, 3))
  ```

- **Method:** Rational reconstruction: find the fraction whose parts are at most the square root of half the modulus.

### `binomial_padic`

- **In plain words:** Gives "n choose k" as a p-adic number.
- **Call:**

  ```rust
  pub fn binomial_padic(p: u64, n: u64, k: u64, prec: u32) -> Result<Padic, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `u64` | none (a prime) | a prime up to 2^20 | any value of the type |
  | `n` | `u64` | none | whole numbers with `k` not above `n` | any value of the type |
  | `k` | `u64` | none | whole numbers with `k` not above `n` | any value of the type |
  | `prec` | `u32` | base-p digits | digits | at least 1, with `p^prec` at most 2^20 |

- **Result:** type `Result<Padic, Error>`. Unit: none. A p-adic number with precision `prec`.
- **Errors:**
  - `Error::NoValue`. Cause: `p`. Use an input that has a result. The `reason` field says why there is none.
  - `Error::InvalidInput`. Cause: `prec` is out of range. Change the input that the `name` field of the error names.
  - `Error::NoValue`. Cause: `k` is above `n`. Use an input that has a result. The `reason` field says why there is none.
  - `Error::InvalidInput`. Cause: The power of `p` is above 2^30. Change the input that the `name` field of the error names.
- **Example:**

  ```rust
  use ricemath_padic::{binomial_padic};

  let y = binomial_padic(5, 10, 5, 4).unwrap();
  println!("{:?}", (y.valuation(), y.unit(), y.precision()));
  ```

  Printed result:

  ```text
  (0, 252, 4)
  ```

  The printed tuple is `(valuation, unit, precision)`. A zero shows as its absolute precision, unit 0 and precision 0.

- **Method:** Divide the factorial units and use the binomial valuation.

### `factorial_padic`

- **In plain words:** Gives `n!` as a p-adic number, with both the power of `p` and the digits.
- **Call:**

  ```rust
  pub fn factorial_padic(p: u64, n: u64, prec: u32) -> Result<Padic, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `u64` | none (a prime) | a prime up to 2^20 | any value of the type |
  | `n` | `u64` | none | a whole number | any value of the type |
  | `prec` | `u32` | base-p digits | digits | at least 1, with `p^prec` at most 2^20 |

- **Result:** type `Result<Padic, Error>`. Unit: none. A p-adic number with precision `prec`.
- **Errors:**
  - `Error::NoValue`. Cause: `p`. Use an input that has a result. The `reason` field says why there is none.
  - `Error::InvalidInput`. Cause: `prec` is out of range. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: The power of `p` in `n!` is above 2^30. Change the input that the `name` field of the error names.
- **Example:**

  ```rust
  use ricemath_padic::{factorial_padic};

  let y = factorial_padic(5, 10, 4).unwrap();
  println!("{:?}", (y.valuation(), y.unit(), y.precision()));
  ```

  Printed result:

  ```text
  (2, 152, 4)
  ```

  The printed tuple is `(valuation, unit, precision)`. A zero shows as its absolute precision, unit 0 and precision 0.

- **Method:** Use Legendre's formula for the power and `factorial_unit` for the digits.

### `factorial_unit`

- **In plain words:** Gives `n!` with all factors of `p` removed. Use it when only the part that `p` does not divide matters.
- **Call:**

  ```rust
  pub fn factorial_unit(p: u64, n: u64, prec: u32) -> Result<Padic, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `u64` | none (a prime) | a prime up to 2^20 | any value of the type |
  | `n` | `u64` | none | a whole number up to 2^64 - 1 | any value of the type |
  | `prec` | `u32` | base-p digits | digits | at least 1, with `p^prec` at most 2^20 |

- **Result:** type `Result<Padic, Error>`. Unit: none. A p-adic number with valuation 0 and precision `prec`.
- **Errors:**
  - `Error::InvalidInput`. Cause: `p` is not prime. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: Is above 2^20. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: `prec` is out of range. Change the input that the `name` field of the error names.
- **Example:**

  ```rust
  use ricemath_padic::{factorial_unit};

  let y = factorial_unit(5, 10, 4).unwrap();
  println!("{:?}", (y.valuation(), y.unit(), y.precision()));
  ```

  Printed result:

  ```text
  (0, 152, 4)
  ```

  The printed tuple is `(valuation, unit, precision)`. A zero shows as its absolute precision, unit 0 and precision 0.

- **Method:** Multiply complete blocks of residues modulo `p^prec` and recurse on `n/p`.

### `morita_gamma`

- **In plain words:** Gives Morita's p-adic gamma function, a smooth stand-in for the factorial on p-adic numbers. It is not the usual gamma function.
- **Call:**

  ```rust
  pub fn morita_gamma(x: &Padic) -> Result<Padic, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `&Padic` | none (p-adic number) | a p-adic number with a prime up to 2^20 | a valuation of 0 or more, and an absolute precision of at least 1 |

- **Result:** type `Result<Padic, Error>`. Unit: none. A unit (valuation 0). Its precision is capped near 2^20 residues.
- **Errors:**
  - `Error::InvalidInput`. Cause: The prime is above 2^20. Change the input that the `name` field of the error names.
  - `Error::NoValue`. Cause: The valuation is negative. Use an input that has a result. The `reason` field says why there is none.
  - `Error::InvalidInput`. Cause: The absolute precision is below 1. Change the input that the `name` field of the error names.
- **Example:**

  ```rust
  use ricemath_padic::{from_integer, morita_gamma};

  let x = from_integer(5, 3, 4).unwrap();
  let y = morita_gamma(&x).unwrap();
  println!("{:?}", (y.valuation(), y.unit(), y.precision()));
  ```

  Printed result:

  ```text
  (0, 623, 4)
  ```

  The printed tuple is `(valuation, unit, precision)`. A zero shows as its absolute precision, unit 0 and precision 0.

- **Method:** Multiply the integers below `n` that `p` does not divide, with a sign, and extend by continuity.

### `hensel_lift`

- **In plain words:** Improves one known root modulo `p` to many digits. Use it when the root is simple (the polynomial is not flat there).
- **Call:**

  ```rust
  pub fn hensel_lift(p: u64, coeffs: &[i64], a0: u64, prec: u32) -> Result<Padic, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `u64` | none (a prime) | a prime | any value of the type |
  | `coeffs` | `&[i64]` | none | 1 to 33 whole numbers | any value of the type |
  | `a0` | `u64` | none | the known root | below `p` |
  | `prec` | `u32` | base-p digits | digits | at least 1, `p^prec` at most 2^62 |

- **Result:** type `Result<Padic, Error>`. Unit: none. A p-adic number with absolute precision `prec`.
- **Errors:**
  - `Error::InvalidInput`. Cause: `p` is not prime. Change the input that the `name` field of the error names.
  - `Error::NoValue`. Cause: `coeffs` has a bad length. Use an input that has a result. The `reason` field says why there is none.
  - `Error::NoValue`. Cause: `a0` is `p`. Use an input that has a result. The `reason` field says why there is none.
  - `Error::NoValue`. Cause: More. Use an input that has a result. The `reason` field says why there is none.
  - `Error::InvalidInput`. Cause: `prec` is out of range. Change the input that the `name` field of the error names.
  - `Error::NoValue`. Cause: `a0` is not a simple root. Use an input that has a result. The `reason` field says why there is none.
- **Example:**

  ```rust
  use ricemath_padic::{hensel_lift};

  let y = hensel_lift(5, &[-6, 0, 1], 1, 4).unwrap();
  println!("{:?}", (y.valuation(), y.unit(), y.precision()));
  ```

  Printed result:

  ```text
  (0, 516, 4)
  ```

  The printed tuple is `(valuation, unit, precision)`. A zero shows as its absolute precision, unit 0 and precision 0.

- **Method:** Newton's method modulo `p^prec`.

### `hensel_lift_general`

- **In plain words:** Improves a root even when the polynomial is flat at the starting point, if the start is close enough.
- **Call:**

  ```rust
  pub fn hensel_lift_general(p: u64, coeffs: &[i64], a0: u64, k: u32, prec: u32) -> Result<Padic, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `u64` | none (a prime) | a prime | any value of the type |
  | `coeffs` | `&[i64]` | none | 1 to 33 whole numbers | any value of the type |
  | `a0` | `u64` | none | a start below `p^k` | any value of the type |
  | `k` | `u32` | none | the digits of `a0` | with `p^k` at most 2^62 |
  | `prec` | `u32` | base-p digits | digits | at least 1 |

- **Result:** type `Result<Padic, Error>`. Unit: none. A p-adic number with absolute precision `prec`.
- **Errors:**
  - `Error::InvalidInput`. Cause: An input is out of range. Change the input that the `name` field of the error names.
  - `Error::NoValue`. Cause: The derivative is 0. Use an input that has a result. The `reason` field says why there is none.
  - `Error::NoValue`. Cause: The start is not close enough to a root. Use an input that has a result. The `reason` field says why there is none.
  - `Error::InvalidInput`. Cause: The work modulus is above 2^62. Change the input that the `name` field of the error names.
- **Example:**

  ```rust
  use ricemath_padic::{hensel_lift_general};

  let y = hensel_lift_general(5, &[-6, 0, 1], 1, 1, 4).unwrap();
  println!("{:?}", (y.valuation(), y.unit(), y.precision()));
  ```

  Printed result:

  ```text
  (0, 516, 4)
  ```

  The printed tuple is `(valuation, unit, precision)`. A zero shows as its absolute precision, unit 0 and precision 0.

- **Method:** Newton's method after dividing out the power of `p` of the derivative.

### `newton_polygon`

- **In plain words:** Draws the "Newton polygon" of a polynomial: a lower outline that shows how big the roots are.
- **Call:**

  ```rust
  pub fn newton_polygon(p: u64, coeffs: &[i64], out: &mut [(u32, u32)]) -> Result<usize, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `u64` | none (a prime) | a prime | any value of the type |
  | `coeffs` | `&[i64]` | none | 1 to 33 whole numbers | not all 0 |
  | `out` | `&mut [(u32, u32)]` | none (output list) | room for `coeffs.len()` corner points | any value of the type |

- **Result:** type `Result<usize, Error>`. Unit: none. The count of corner points written. Each is a pair (index, valuation).
- **Errors:**
  - `Error::InvalidInput`. Cause: `p` is not prime. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: `coeffs` is empty. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: Too long. Change the input that the `name` field of the error names.
  - `Error::NoValue`. Cause: All zero. Use an input that has a result. The `reason` field says why there is none.
  - `Error::InvalidInput`. Cause: `out` is too short. Change the input that the `name` field of the error names.
- **Example:**

  ```rust
  use ricemath_padic::{newton_polygon};

  let mut out = [(0u32, 0u32); 3];
  let n = newton_polygon(5, &[5, 0, 1], &mut out).unwrap(); // x^2 + 5
  println!("{:?}", &out[..n]);
  ```

  Printed result:

  ```text
  [(0, 1), (2, 0)]
  ```

- **Method:** Take the lower convex hull of the points (index, valuation of the coefficient).

### `root_valuations`

- **In plain words:** Tells you the sizes of the roots of a polynomial without finding them.
- **Call:**

  ```rust
  pub fn root_valuations(p: u64, coeffs: &[i64], out: &mut [(i64, u64, u32)]) -> Result<usize, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `u64` | none (a prime) | a prime | any value of the type |
  | `coeffs` | `&[i64]` | none | 1 to 33 whole numbers | not all 0 |
  | `out` | `&mut [(i64, u64, u32)]` | none (output list) | room for `coeffs.len()` triples | any value of the type |

- **Result:** type `Result<usize, Error>`. Unit: none. The count of triples (top, bottom, count): a size as a fraction and how many roots have it.
- **Errors:**
  - `Error::InvalidInput`. Cause: `p` is not prime. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: `coeffs` is empty. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: Too long. Change the input that the `name` field of the error names.
  - `Error::NoValue`. Cause: All zero. Use an input that has a result. The `reason` field says why there is none.
  - `Error::InvalidInput`. Cause: `out` is too short. Change the input that the `name` field of the error names.
- **Example:**

  ```rust
  use ricemath_padic::{root_valuations};

  let mut out = [(0i64, 0u64, 0u32); 3];
  let n = root_valuations(5, &[5, 0, 1], &mut out).unwrap(); // x^2 + 5
  println!("{:?}", &out[..n]);
  ```

  Printed result:

  ```text
  [(1, 2, 2)]
  ```

- **Method:** Read the slopes of the Newton polygon.

### `roots_in_zp`

- **In plain words:** Finds every root in the p-adic whole numbers, even double roots.
- **Call:**

  ```rust
  pub fn roots_in_zp(p: u64, coeffs: &[i64], prec: u32, out: &mut [Padic]) -> Result<usize, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `u64` | none (a prime) | a prime up to 2^20 | any value of the type |
  | `coeffs` | `&[i64]` | none | 1 to 33 whole numbers | degree at most 32 |
  | `prec` | `u32` | base-p digits | digits | at least 1 |
  | `out` | `&mut [Padic]` | none (p-adic number) | room for the degree many roots | any value of the type |

- **Result:** type `Result<usize, Error>`. Unit: none. The count of roots found.
- **Errors:**
  - `Error::InvalidInput`. Cause: An input is out of range. Change the input that the `name` field of the error names.
  - `Error::NoValue`. Cause: Every coefficient is divisible by `p`. Use an input that has a result. The `reason` field says why there is none.
  - `Error::NoValue`. Cause: A repeated root cannot be resolved. Use an input that has a result. The `reason` field says why there is none.
  - `Error::InvalidInput`. Cause: The work modulus is above 2^62. Change the input that the `name` field of the error names.
- **Example:**

  ```rust
  use ricemath_padic::{Padic, roots_in_zp};

  let zero = Padic::zero(5, 4).unwrap();
  let mut out = [zero; 2];
  let n = roots_in_zp(5, &[-6, 0, 1], 4, &mut out).unwrap(); // x^2 - 6
  println!("{:?}", out[..n].iter().map(|c| (c.valuation(), c.unit(), c.precision())).collect::<Vec<_>>());
  ```

  Printed result:

  ```text
  [(0, 516, 4), (0, 109, 4)]
  ```

  The printed tuple is `(valuation, unit, precision)`. A zero shows as its absolute precision, unit 0 and precision 0.

- **Method:** Search digit by digit and lift each branch.

### `roots_mod_p`

- **In plain words:** Finds every whole number from 0 to `p - 1` that makes the polynomial divisible by `p`. These are the starting points for exact roots.
- **Call:**

  ```rust
  pub fn roots_mod_p(p: u64, coeffs: &[i64], out: &mut [u64]) -> Result<usize, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `u64` | none (a prime) | a prime up to 2^20 | any value of the type |
  | `coeffs` | `&[i64]` | none | 1 to 33 whole numbers (64 bits) | any value of the type |
  | `out` | `&mut [u64]` | none (output list) | room for at least `coeffs.len() - 1` roots | any value of the type |

- **Result:** type `Result<usize, Error>`. Unit: none. The count of roots, listed once each in rising order.
- **Errors:**
  - `Error::InvalidInput`. Cause: `p` is out of range. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: `coeffs` is empty. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: Too long. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: `out` is too short. Change the input that the `name` field of the error names.
  - `Error::NoValue`. Cause: Every coefficient is divisible by `p`. Use an input that has a result. The `reason` field says why there is none.
- **Example:**

  ```rust
  use ricemath_padic::{roots_mod_p};

  let mut out = [0u64; 2];
  let n = roots_mod_p(5, &[-1, 0, 1], &mut out).unwrap(); // x^2 - 1
  println!("{:?}", &out[..n]);
  ```

  Printed result:

  ```text
  [1, 4]
  ```

- **Method:** Test every residue.

### `simple_roots`

- **In plain words:** Finds every simple root in the p-adic whole numbers, with many digits.
- **Call:**

  ```rust
  pub fn simple_roots(p: u64, coeffs: &[i64], prec: u32, out: &mut [Padic]) -> Result<usize, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `u64` | none (a prime) | a prime up to 2^20 | any value of the type |
  | `coeffs` | `&[i64]` | none | 1 to 33 whole numbers | any value of the type |
  | `prec` | `u32` | base-p digits | digits | at least 1, `p^prec` at most 2^62 |
  | `out` | `&mut [Padic]` | none (p-adic number) | room for `coeffs.len() - 1` roots | any value of the type |

- **Result:** type `Result<usize, Error>`. Unit: none. The count of roots, in order modulo `p`. Double roots are skipped.
- **Errors:**
  - `Error::InvalidInput`. Cause: An input is out of range. Change the input that the `name` field of the error names.
  - `Error::NoValue`. Cause: Every coefficient is divisible by `p`. Use an input that has a result. The `reason` field says why there is none.
- **Example:**

  ```rust
  use ricemath_padic::{Padic, simple_roots};

  let zero = Padic::zero(5, 4).unwrap();
  let mut out = [zero; 2];
  let n = simple_roots(5, &[-6, 0, 1], 4, &mut out).unwrap(); // x^2 - 6
  println!("{:?}", out[..n].iter().map(|c| (c.valuation(), c.unit(), c.precision())).collect::<Vec<_>>());
  ```

  Printed result:

  ```text
  [(0, 516, 4), (0, 109, 4)]
  ```

  The printed tuple is `(valuation, unit, precision)`. A zero shows as its absolute precision, unit 0 and precision 0.

- **Method:** Find roots modulo `p` and lift each with Newton's method.

### `exp`

- **In plain words:** Gives the p-adic exponential of a number that is small enough to converge.
- **Call:**

  ```rust
  pub fn exp(x: &Padic) -> Result<Padic, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `&Padic` | none (p-adic number) | a p-adic number with valuation at least 1 (at least 2 for prime 2) | A zero needs the same bound |

- **Result:** type `Result<Padic, Error>`. Unit: none. A unit. Its precision is the smaller of the input precision and the most that fits in 2^62.
- **Errors:**
  - `Error::NoValue`. Cause: `x` is outside the range where the series converges. Use an input that has a result. The `reason` field says why there is none.
- **Example:**

  ```rust
  use ricemath_padic::{exp, from_integer};

  let x = from_integer(5, 5, 4).unwrap();
  let y = exp(&x).unwrap();
  println!("{:?}", (y.valuation(), y.unit(), y.precision()));
  ```

  Printed result:

  ```text
  (0, 2956, 5)
  ```

  The printed tuple is `(valuation, unit, precision)`. A zero shows as its absolute precision, unit 0 and precision 0.

- **Method:** Sum the series `x^k / k!`.

### `is_nth_power`

- **In plain words:** Tells you whether a number is an n-th power.
- **Call:**

  ```rust
  pub fn is_nth_power(x: &Padic, n: u64) -> Result<bool, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `&Padic` | none (p-adic number) | a p-adic number that is not zero | The prime is at most 2^20 |
  | `n` | `u64` | none | a whole number from 1 up | not divisible by the prime |

- **Result:** type `Result<bool, Error>`. Unit: none. `true` or `false`.
- **Errors:**
  - `Error::NoValue`. Cause: `x` is a zero. Use an input that has a result. The `reason` field says why there is none.
  - `Error::InvalidInput`. Cause: The prime is above 2^20. Change the input that the `name` field of the error names.
  - `Error::NoValue`. Cause: `n` is 0. Use an input that has a result. The `reason` field says why there is none.
  - `Error::InvalidInput`. Cause: Divisible by the prime. Change the input that the `name` field of the error names.
- **Example:**

  ```rust
  use ricemath_padic::{from_integer, is_nth_power};

  let x = from_integer(5, 6, 4).unwrap();
  println!("{:?}", is_nth_power(&x, 2));
  ```

  Printed result:

  ```text
  Ok(true)
  ```

- **Method:** Check that `n` divides the valuation and that the residue is an n-th power.

### `log`

- **In plain words:** Gives the p-adic logarithm of a number. Use it to turn products into sums.
- **Call:**

  ```rust
  pub fn log(x: &Padic) -> Result<Padic, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `&Padic` | none (p-adic number) | a p-adic number that is not zero | any value of the type |

- **Result:** type `Result<Padic, Error>`. Unit: none. A p-adic number known to the relative precision of `x`.
- **Errors:**
  - `Error::NoValue`. Cause: `x` is a zero. Use an input that has a result. The `reason` field says why there is none.
- **Example:**

  ```rust
  use ricemath_padic::{from_integer, log};

  let x = from_integer(5, 6, 4).unwrap();
  let y = log(&x).unwrap();
  println!("{:?}", (y.valuation(), y.unit(), y.precision()));
  ```

  Printed result:

  ```text
  (1, 111, 3)
  ```

  The printed tuple is `(valuation, unit, precision)`. A zero shows as its absolute precision, unit 0 and precision 0.

- **Method:** Use the series on the unit part. The factors `p` and `-1` give 0.

### `nth_root`

- **In plain words:** Finds an n-th root of a number, when one exists.
- **Call:**

  ```rust
  pub fn nth_root(x: &Padic, n: u64) -> Result<Padic, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `&Padic` | none (p-adic number) | a p-adic number that is not zero, with a valuation that `n` divides | The prime is at most 2^20 |
  | `n` | `u64` | none | a whole number from 1 up | not divisible by the prime |

- **Result:** type `Result<Padic, Error>`. Unit: none. A root with the relative precision of `x`.
- **Errors:**
  - `Error::NoValue`. Cause: `x` is a zero. Use an input that has a result. The `reason` field says why there is none.
  - `Error::NoValue`. Cause: Not an n-th power. Use an input that has a result. The `reason` field says why there is none.
  - `Error::InvalidInput`. Cause: The prime is above 2^20. Change the input that the `name` field of the error names.
  - `Error::NoValue`. Cause: `n` is 0. Use an input that has a result. The `reason` field says why there is none.
  - `Error::InvalidInput`. Cause: Divisible by the prime. Change the input that the `name` field of the error names.
- **Example:**

  ```rust
  use ricemath_padic::{from_integer, nth_root};

  let x = from_integer(5, 6, 4).unwrap();
  let y = nth_root(&x, 2).unwrap();
  println!("{:?}", (y.valuation(), y.unit(), y.precision()));
  ```

  Printed result:

  ```text
  (0, 516, 4)
  ```

  The printed tuple is `(valuation, unit, precision)`. A zero shows as its absolute precision, unit 0 and precision 0.

- **Method:** Take the root of the residue, then lift it with Newton's method.

### `nth_root_count`

- **In plain words:** Counts how many n-th roots of 1 exist in the p-adic numbers.
- **Call:**

  ```rust
  pub fn nth_root_count(p: u64, n: u64) -> Result<u64, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `u64` | none (a prime) | a prime up to 2^20 | any value of the type |
  | `n` | `u64` | none | a whole number from 1 up | not divisible by `p` |

- **Result:** type `Result<u64, Error>`. Unit: none. A count. It is the greatest common divisor of `n` and `p - 1` (1 for prime 2).
- **Errors:**
  - `Error::InvalidInput`. Cause: `p` is not prime. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: Is above 2^20. Change the input that the `name` field of the error names.
  - `Error::NoValue`. Cause: `n` is 0. Use an input that has a result. The `reason` field says why there is none.
  - `Error::NoValue`. Cause: Divisible by `p`. Use an input that has a result. The `reason` field says why there is none.
- **Example:**

  ```rust
  use ricemath_padic::{nth_root_count};

  println!("{:?}", nth_root_count(5, 2));
  ```

  Printed result:

  ```text
  Ok(2)
  ```

- **Method:** Compute the greatest common divisor.

### `principal_root`

- **In plain words:** Finds the n-th root of a number that is close to 1.
- **Call:**

  ```rust
  pub fn principal_root(x: &Padic, n: u64) -> Result<Padic, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `&Padic` | none (p-adic number) | a unit that is 1 modulo `p` (modulo 4 for prime 2) | any value of the type |
  | `n` | `u64` | none | a whole number from 1 up | not divisible by `p` |

- **Result:** type `Result<Padic, Error>`. Unit: none. The one root that is also close to 1.
- **Errors:**
  - `Error::NoValue`. Cause: `x` is a zero. Use an input that has a result. The `reason` field says why there is none.
  - `Error::NoValue`. Cause: Not close to 1. Use an input that has a result. The `reason` field says why there is none.
  - `Error::NoValue`. Cause: `n` is 0. Use an input that has a result. The `reason` field says why there is none.
  - `Error::NoValue`. Cause: Divisible by `p`. Use an input that has a result. The `reason` field says why there is none.
- **Example:**

  ```rust
  use ricemath_padic::{from_integer, principal_root};

  let x = from_integer(5, 6, 4).unwrap();
  let y = principal_root(&x, 3).unwrap();
  println!("{:?}", (y.valuation(), y.unit(), y.precision()));
  ```

  Printed result:

  ```text
  (0, 486, 4)
  ```

  The printed tuple is `(valuation, unit, precision)`. A zero shows as its absolute precision, unit 0 and precision 0.

- **Method:** Raise `x` to the inverse of `n` modulo `p^precision`.

### `principal_unit`

- **In plain words:** Strips the power of `p` and the root-of-1 factor from a number, and leaves the part that is close to 1.
- **Call:**

  ```rust
  pub fn principal_unit(x: &Padic) -> Result<Padic, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `&Padic` | none (p-adic number) | a p-adic number that is not zero | any value of the type |

- **Result:** type `Result<Padic, Error>`. Unit: none. A number that is 1 modulo `p` (modulo 4 for prime 2).
- **Errors:**
  - `Error::NoValue`. Cause: `x` is a zero. Use an input that has a result. The `reason` field says why there is none.
- **Example:**

  ```rust
  use ricemath_padic::{from_integer, principal_unit};

  let x = from_integer(5, 7, 4).unwrap();
  let y = principal_unit(&x).unwrap();
  println!("{:?}", (y.valuation(), y.unit(), y.precision()));
  ```

  Printed result:

  ```text
  (0, 601, 4)
  ```

  The printed tuple is `(valuation, unit, precision)`. A zero shows as its absolute precision, unit 0 and precision 0.

- **Method:** Divide by the Teichmuller factor of the unit.

### `unit_power`

- **In plain words:** Raises a number that is close to 1 to a p-adic power, not just a whole power.
- **Call:**

  ```rust
  pub fn unit_power(x: &Padic, a: &Padic) -> Result<Padic, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `&Padic` | none (p-adic number) | a unit that is 1 modulo `p` (modulo 4 for prime 2) | any value of the type |
  | `a` | `&Padic` | none (p-adic number) | a p-adic number with the same prime and valuation 0 or more | any value of the type |

- **Result:** type `Result<Padic, Error>`. Unit: none. A p-adic number.
- **Errors:**
  - `Error::NoValue`. Cause: `x` is not close to 1. Use an input that has a result. The `reason` field says why there is none.
  - `Error::NoValue`. Cause: `a` has a negative valuation. Use an input that has a result. The `reason` field says why there is none.
  - `Error::InvalidInput`. Cause: The primes differ. Change the input that the `name` field of the error names.
- **Example:**

  ```rust
  use ricemath_padic::{from_integer, unit_power};

  let x = from_integer(5, 6, 4).unwrap();
  let a = from_integer(5, 3, 4).unwrap();
  let y = unit_power(&x, &a).unwrap();
  println!("{:?}", (y.valuation(), y.unit(), y.precision()));
  ```

  Printed result:

  ```text
  (0, 216, 4)
  ```

  The printed tuple is `(valuation, unit, precision)`. A zero shows as its absolute precision, unit 0 and precision 0.

- **Method:** Raise `x` to a whole power that agrees with `a` to the needed digits.

### `form_discriminant`

- **In plain words:** Gives the square class of the product of the numbers on the diagonal of a quadratic form.
- **Call:**

  ```rust
  pub fn form_discriminant(diag: &[Padic]) -> Result<i128, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diag` | `&[Padic]` | none (p-adic number) | 1 to 8 nonzero p-adic numbers with the same prime | For prime 2, each needs 3 good digits |

- **Result:** type `Result<i128, Error>`. Unit: none. A small whole number (the class).
- **Errors:**
  - `Error::InvalidInput`. Cause: `diag` is empty. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: Too long. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: Mixes primes. Change the input that the `name` field of the error names.
  - `Error::NoValue`. Cause: An entry is zero. Use an input that has a result. The `reason` field says why there is none.
  - `Error::InvalidInput`. Cause: Has too few digits. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: Or the product is out of range. Change the input that the `name` field of the error names.
- **Example:**

  ```rust
  use ricemath_padic::{form_discriminant, from_integer};

  let a = from_integer(5, 2, 4).unwrap();
  let b = from_integer(5, 5, 4).unwrap();
  println!("{:?}", form_discriminant(&[a, b]));
  ```

  Printed result:

  ```text
  Ok(10)
  ```

- **Method:** Multiply the entries and take the square class.

### `hasse_invariant`

- **In plain words:** Gives a sign that, with the discriminant, tells quadratic forms apart.
- **Call:**

  ```rust
  pub fn hasse_invariant(diag: &[Padic]) -> Result<i8, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diag` | `&[Padic]` | none (p-adic number) | 1 to 8 nonzero p-adic numbers with the same prime | For prime 2, each needs 3 good digits |

- **Result:** type `Result<i8, Error>`. Unit: none. `1` or `-1`.
- **Errors:**
  - `Error::InvalidInput`. Cause: `diag` is empty. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: Too long. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: Mixes primes. Change the input that the `name` field of the error names.
  - `Error::NoValue`. Cause: An entry is zero. Use an input that has a result. The `reason` field says why there is none.
  - `Error::InvalidInput`. Cause: Has too few digits. Change the input that the `name` field of the error names.
- **Example:**

  ```rust
  use ricemath_padic::{from_integer, hasse_invariant};

  let a = from_integer(5, 2, 4).unwrap();
  let b = from_integer(5, 5, 4).unwrap();
  println!("{:?}", hasse_invariant(&[a, b]));
  ```

  Printed result:

  ```text
  Ok(-1)
  ```

- **Method:** Multiply the Hilbert symbols of all pairs of entries.

### `hilbert_symbol`

- **In plain words:** Gives the Hilbert symbol of two numbers: `1` if `a x^2 + b y^2 = 1` can be solved, `-1` if not.
- **Call:**

  ```rust
  pub fn hilbert_symbol(a: &Padic, b: &Padic) -> Result<i8, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `&Padic` | none (p-adic number) | nonzero p-adic numbers with the same prime | For prime 2, each needs at least 3 good digits |
  | `b` | `&Padic` | none (p-adic number) | nonzero p-adic numbers with the same prime | For prime 2, each needs at least 3 good digits |

- **Result:** type `Result<i8, Error>`. Unit: none. `1` or `-1`.
- **Errors:**
  - `Error::InvalidInput`. Cause: The primes differ. Change the input that the `name` field of the error names.
  - `Error::NoValue`. Cause: A number is zero. Use an input that has a result. The `reason` field says why there is none.
  - `Error::InvalidInput`. Cause: Prime 2 has too few digits. Change the input that the `name` field of the error names.
- **Example:**

  ```rust
  use ricemath_padic::{from_integer, hilbert_symbol};

  let a = from_integer(5, 2, 4).unwrap();
  let b = from_integer(5, 5, 4).unwrap();
  println!("{:?}", hilbert_symbol(&a, &b));
  ```

  Printed result:

  ```text
  Ok(-1)
  ```

- **Method:** Use the standard formula with Legendre symbols.

### `is_isotropic`

- **In plain words:** Tells you whether a quadratic form can be zero for some input that is not all zeros.
- **Call:**

  ```rust
  pub fn is_isotropic(diag: &[Padic]) -> Result<bool, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diag` | `&[Padic]` | none (p-adic number) | 1 to 8 nonzero p-adic numbers with the same prime | For prime 2, each needs 3 good digits |

- **Result:** type `Result<bool, Error>`. Unit: none. `true` or `false`.
- **Errors:**
  - `Error::InvalidInput`. Cause: `diag` is empty. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: Too long. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: Mixes primes. Change the input that the `name` field of the error names.
  - `Error::NoValue`. Cause: An entry is zero. Use an input that has a result. The `reason` field says why there is none.
  - `Error::InvalidInput`. Cause: Has too few digits. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: The determinant is out of range. Change the input that the `name` field of the error names.
- **Example:**

  ```rust
  use ricemath_padic::{from_integer, is_isotropic};

  let a = from_integer(5, 1, 4).unwrap();
  let b = from_integer(5, -1, 4).unwrap();
  println!("{:?}", is_isotropic(&[a, b]));
  ```

  Printed result:

  ```text
  Ok(true)
  ```

- **Method:** Use the size of the form, the discriminant and the Hasse invariant.

### `is_square`

- **In plain words:** Tells you whether a p-adic number has a square root. Use it when you do not need the root itself.
- **Call:**

  ```rust
  pub fn is_square(x: &Padic) -> Result<bool, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `&Padic` | none (p-adic number) | a p-adic number | For prime 2, it needs at least 3 good digits |

- **Result:** type `Result<bool, Error>`. Unit: none. `true` or `false`. A zero gives `true`.
- **Errors:**
  - `Error::InvalidInput`. Cause: Prime 2 with an even valuation and fewer than 3 good digits. Change the input that the `name` field of the error names.
- **Example:**

  ```rust
  use ricemath_padic::{from_integer, is_square};

  let x = from_integer(5, 6, 4).unwrap();
  println!("{:?}", is_square(&x));
  ```

  Printed result:

  ```text
  Ok(true)
  ```

- **Method:** Check that the valuation is even and the unit is a square.

### `sqrt`

- **In plain words:** Finds a square root of a p-adic number, if one exists.
- **Call:**

  ```rust
  pub fn sqrt(x: &Padic) -> Result<Padic, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `&Padic` | none (p-adic number) | a p-adic number | For prime 2, it needs at least 3 good digits |

- **Result:** type `Result<Padic, Error>`. Unit: none. A root. For odd primes it keeps the precision. For prime 2 it loses one digit.
- **Errors:**
  - `Error::NoValue`. Cause: `x` has an odd valuation. Use an input that has a result. The `reason` field says why there is none.
  - `Error::NoValue`. Cause: Its unit is not a square. Use an input that has a result. The `reason` field says why there is none.
  - `Error::InvalidInput`. Cause: (prime 2) it has fewer than 3 good digits. Change the input that the `name` field of the error names.
- **Example:**

  ```rust
  use ricemath_padic::{from_integer, sqrt};

  let x = from_integer(5, 6, 4).unwrap();
  let y = sqrt(&x).unwrap();
  println!("{:?}", (y.valuation(), y.unit(), y.precision()));
  ```

  Printed result:

  ```text
  (0, 516, 4)
  ```

  The printed tuple is `(valuation, unit, precision)`. A zero shows as its absolute precision, unit 0 and precision 0.

- **Method:** Newton's method on the unit, then halve the valuation.

### `square_class`

- **In plain words:** Sorts a number into its "square class": two numbers share a class when one is the other times a square.
- **Call:**

  ```rust
  pub fn square_class(x: &Padic) -> Result<i128, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `&Padic` | none (p-adic number) | a nonzero p-adic number | For prime 2, it needs at least 3 good digits |

- **Result:** type `Result<i128, Error>`. Unit: none. A small whole number that stands for the class.
- **Errors:**
  - `Error::NoValue`. Cause: `x` is a zero. Use an input that has a result. The `reason` field says why there is none.
  - `Error::InvalidInput`. Cause: Prime 2 has too few digits. Change the input that the `name` field of the error names.
- **Example:**

  ```rust
  use ricemath_padic::{from_integer, square_class};

  let a = from_integer(5, 10, 4).unwrap();
  println!("{:?}", square_class(&a));
  ```

  Printed result:

  ```text
  Ok(10)
  ```

- **Method:** Look at the valuation and the unit modulo 8 (prime 2) or the residue (odd prime).

### `teichmuller`

- **In plain words:** Gives the "cleanest" p-adic number that has the same last digit as `a`. Use it when you need a root of 1 that matches a residue.
- **Call:**

  ```rust
  pub fn teichmuller(p: u64, a: u64, prec: u32) -> Result<Padic, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `u64` | none (a prime) | a prime | any value of the type |
  | `a` | `u64` | none | a whole number from 0 to `p - 1` | any value of the type |
  | `prec` | `u32` | base-p digits | digits to keep | at least 1, `p^prec` at most 2^62 |

- **Result:** type `Result<Padic, Error>`. Unit: none. A p-adic number. Input 0 gives a zero.
- **Errors:**
  - `Error::InvalidInput`. Cause: `p` is not prime. Change the input that the `name` field of the error names.
  - `Error::NoValue`. Cause: `a` is `p`. Use an input that has a result. The `reason` field says why there is none.
  - `Error::NoValue`. Cause: More. Use an input that has a result. The `reason` field says why there is none.
  - `Error::InvalidInput`. Cause: `prec` is 0. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: `p^prec` is more than 2^62. Change the input that the `name` field of the error names.
- **Example:**

  ```rust
  use ricemath_padic::{teichmuller};

  let y = teichmuller(5, 2, 4).unwrap();
  println!("{:?}", (y.valuation(), y.unit(), y.precision()));
  ```

  Printed result:

  ```text
  (0, 182, 4)
  ```

  The printed tuple is `(valuation, unit, precision)`. A zero shows as its absolute precision, unit 0 and precision 0.

- **Method:** Raise `a` to the power `p` again and again until the digits stop changing.

### `binomial_valuation`

- **In plain words:** Tells you how many times your prime divides "n choose k", the number of ways to pick `k` items from `n`.
- **Call:**

  ```rust
  pub fn binomial_valuation(p: u64, n: u64, k: u64) -> Result<u64, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `u64` | none (a prime) | a prime | any value of the type |
  | `n` | `u64` | none | whole numbers with `k` not larger than `n` | any value of the type |
  | `k` | `u64` | none | whole numbers with `k` not larger than `n` | any value of the type |

- **Result:** type `Result<u64, Error>`. Unit: none. A count of factors, 0 or more.
- **Errors:**
  - `Error::InvalidInput`. Cause: `p` is not prime. Change the input that the `name` field of the error names.
  - `Error::NoValue`. Cause: `k` is larger than `n`. Use an input that has a result. The `reason` field says why there is none.
- **Example:**

  ```rust
  use ricemath_padic::{binomial_valuation};

  println!("{:?}", binomial_valuation(5, 10, 5));
  ```

  Printed result:

  ```text
  Ok(0)
  ```

- **Method:** Take the count for `n!` and subtract the counts for `k!` and `(n-k)!`.

### `factorial_valuation`

- **In plain words:** Tells you how many times your prime divides `n!` (1 x 2 x ... x n). You get the answer without building the huge product.
- **Call:**

  ```rust
  pub fn factorial_valuation(p: u64, n: u64) -> Result<u64, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `u64` | none (a prime) | a prime | any value of the type |
  | `n` | `u64` | none | a whole number from 0 up to 2^64 - 1 | any value of the type |

- **Result:** type `Result<u64, Error>`. Unit: none. A count of factors, 0 or more.
- **Errors:**
  - `Error::InvalidInput`. Cause: `p` is not prime. Change the input that the `name` field of the error names.
- **Example:**

  ```rust
  use ricemath_padic::{factorial_valuation};

  println!("{:?}", factorial_valuation(5, 100));
  ```

  Printed result:

  ```text
  Ok(24)
  ```

- **Method:** Add `n/p`, `n/p^2`, `n/p^3` and so on, each rounded down (Legendre's formula).

### `padic_abs`

- **In plain words:** Tells you how "big" a fraction is when you look at it through your prime. A number with many factors of `p` counts as small.
- **Call:**

  ```rust
  pub fn padic_abs(p: u64, num: i128, den: i128) -> Result<(u128, u128), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `u64` | none (a prime) | a prime | any value of the type |
  | `num` | `i128` | none | whole numbers, the top and bottom of the fraction | `den` may not be 0 |
  | `den` | `i128` | none | whole numbers, the top and bottom of the fraction | `den` may not be 0 |

- **Result:** type `Result<(u128, u128), Error>`. Unit: none. An exact fraction `(top, bottom)`. Zero gives `(0, 1)`.
- **Errors:**
  - `Error::InvalidInput`. Cause: `p` is not prime. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: `den` is 0. Change the input that the `name` field of the error names.
  - `Error::NoValue`. Cause: The answer does not fit in 128 bits. Use an input that has a result. The `reason` field says why there is none.
- **Example:**

  ```rust
  use ricemath_padic::{padic_abs};

  println!("{:?}", padic_abs(5, 1, 25));
  ```

  Printed result:

  ```text
  Ok((25, 1))
  ```

- **Method:** Find the valuation `v` and return `p` to the power `-v` as a fraction.

### `rational_valuation`

- **In plain words:** Tells you how many times your prime divides a fraction. A negative answer means the prime divides the bottom part more often.
- **Call:**

  ```rust
  pub fn rational_valuation(p: u64, num: i128, den: i128) -> Result<i32, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `u64` | none (a prime) | a prime | any value of the type |
  | `num` | `i128` | none | whole numbers, the top and the bottom of the fraction | Neither may be 0 |
  | `den` | `i128` | none | whole numbers, the top and the bottom of the fraction | Neither may be 0 |

- **Result:** type `Result<i32, Error>`. Unit: none. A whole number, positive, zero or negative.
- **Errors:**
  - `Error::InvalidInput`. Cause: `p` is not prime. Change the input that the `name` field of the error names.
  - `Error::InvalidInput`. Cause: `den` is 0. Change the input that the `name` field of the error names.
  - `Error::NoValue`. Cause: `num` is 0. Use an input that has a result. The `reason` field says why there is none.
- **Example:**

  ```rust
  use ricemath_padic::{rational_valuation};

  println!("{:?}", rational_valuation(5, 1, 25));
  ```

  Printed result:

  ```text
  Ok(-2)
  ```

- **Method:** Count the factors of `p` in `num` and subtract the count for `den`.

### `valuation`

- **In plain words:** Reads the power of `p` that stands in front of the digits. For a zero it gives the power of the error term.
- **Call:**

  ```rust
  pub fn valuation(p: u64, n: i128) -> Result<u32, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `u64` | none (a prime) | see the plain words | any value of the type |
  | `n` | `i128` | none | see the plain words | any value of the type |

- **Result:** type `Result<u32, Error>`. Unit: none. A whole number.
- **Errors:**
  - `Error::NoValue`. Cause: It never fails. Use an input that has a result. The `reason` field says why there is none.
- **Example:**

  ```rust
  use ricemath_padic::{valuation};

  println!("{:?}", valuation(5, 250));
  ```

  Printed result:

  ```text
  Ok(3)
  ```

- **Method:** Return the stored valuation.

## Errors

`Error` has two variants. It is `#[non_exhaustive]`. It implements `Display` and `core::error::Error`. Each function checks its inputs before it calculates.

- `Error::InvalidInput { name, reason }`: `p` is not a prime (every function that takes `p`); `prec` is 0 or `p^prec > 2^62`; `den = 0`; a digit or residue is out of range; the two values of `add`, `sub`, `mul` or `div` have different primes (`name` is `b`); an output slice is too short; `p > 2^20` in `roots_mod_p`, `simple_roots` or `morita_gamma`.
- `Error::NoValue { reason }`: the valuation of 0; `k > n` in `binomial_valuation`; division by a zero or the inverse of a zero; a zero to a power `e <= 0`; a result valuation outside +-2^30; `to_rational` finds no bounded fraction or it does not fit `i128`; a zero polynomial modulo `p`; `a0` is not a simple root; `sqrt` of a non-square; `sqrt` or `is_square` for `p = 2` when the precision does not decide; `log` of a zero; `exp` outside its disc of convergence; `morita_gamma` outside `Z_p` or with absolute precision below 1.

The crate uses capped relative precision. A sum is known to the smaller absolute precision of its terms. A product is known to the smaller relative precision. A function never returns a digit that its inputs do not fix. An overflow is an error, never a wrong value.

## Number types

- `u64`: primes, counts, residues and digits. `i64`: polynomial coefficients and exponents. `i128`: integers, numerators and denominators. `u32` and `i32`: precisions and valuations.
- `Padic`: a p-adic number. See the section of `from_integer`.
- `f32` and `f64`: not used. The crate has no floating point.
- A limit on a size is an error, never a silent cut: `p^prec` is at most 2^62 and a valuation is within +-2^30.

## Accuracy

The tests compare each result with the exact value. They allow no tolerance, so the largest error is 0. The file [docs/validation-report.json](https://github.com/ricemath/ricemath-padic/blob/main/docs/validation-report.json) counts 4315 reference rows over 26 functions.

- 3347 rows equal the result of an exact Python program that is independent of this crate.
- 968 rows expect an error, and the crate gives that error.
- 655 rows also equal the result of the sympy library, for the 9 functions where sympy has such a result.
- There is no comparison with PARI/GP or Sage. Speed is not measured.

## Sources

- Methods: valuation by repeated division, Legendre's formula, Hensel's lemma and Newton's method, Teichmuller lifts, the Iwasawa logarithm, the p-adic exponential series, Morita's gamma function and rational reconstruction. The code is written new from the definitions.
- Sources: the specs cite books and papers by Gouvea, Koblitz, Robert, Serre, Cohen, Morita, Wang, Mahler and Granville. No source text was read: the citation table has `none` in its "Read" column.
- The tests use values from sympy 1.14.0 and mpmath 1.3.0 (BSD-3-Clause).

For the full table, see [PROVENANCE.md](https://github.com/ricemath/ricemath-padic/blob/main/PROVENANCE.md).

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-padic/blob/main/CHANGELOG.md).

- 0.1.1 (2026-12-08): the functions are the same as in 0.1.0. The package on crates.io is `ricemath-padic` 0.1.1.
- 0.1.0 (2026-12-08): first release. It has the `Padic` type, valuations, conversions, arithmetic, digits and rational reconstruction, Mahler coefficients, Morita gamma, Hensel lifting, roots, square roots, quadratic forms, logarithm, exponential and n-th roots.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-padic/issues).

The licence is MIT OR Apache-2.0.

**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
