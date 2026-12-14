# ricemath-padic, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-padic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-padic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-padic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-padic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-padic/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-padic/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-padic/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-padic/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#vb)

`ricemath-padic` is a library for a kind of number called a p-adic number. A p-adic number is a way to look at whole numbers and fractions through one prime number `p`. Two numbers are "close" when their difference is divisible by many factors of `p`. The library keeps an exact count of the digits that you know, so the answer never claims more than the data supports. People use it in number theory and computer algebra. Example: you want a square root of 2 that works modulo 7, then modulo 49, then modulo 343. The library finds the root 3 modulo 7 and improves it to as many digits as you ask for. All results are exact.

In Excel you use the library as worksheet functions with the prefix `PADIC`. You type a formula in a cell, for example `=PADIC.VALUATION(5,3125)`. This page shows every function.

## Install

There are two add-ins. Both give the same `PADIC.<NAME>` functions. Load only one at a time.

- **Office add-in** (the main route). It runs in Excel on the web, on Mac and on Windows. It needs an Excel version that supports custom functions and the shared runtime. You serve it from your own computer.
- **XLL add-in**. It is a native file for **64-bit Excel for Windows desktop only**. It needs no web server and it is not signed. Its build, unblock and install steps are in the [XLL page](https://github.com/ricemath/ricemath-padic/blob/main/docs/excel-xll.md). Its scalar arguments accept whole numbers up to 2^53 only.

Which one to choose: use the Office add-in when you can. Use the XLL when you work in Windows desktop Excel and cannot run a local web server.

Neither add-in is in a registry or in AppSource today. Build them from a checkout of the repository. There is no import line: after the add-in loads, the `PADIC` functions work in any cell.

### Install the Office add-in

These are owner steps. The gate does not run them. Use an Excel host that supports
custom functions and the shared runtime. From the repository root:

1. Install the Rust target once: `rustup target add wasm32-unknown-unknown`.
2. Build the module:

   ```sh
   nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-padic-wasm
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_padic_wasm.wasm target/wasm/padic.wasm
   ```

3. Build the add-in: `node excel/tools/addin.mjs build target/excel/dist`.
   Confirm that `target/excel/dist/excel/src/padic.wasm` exists; the add-in build alone can
   finish with a skipped module copy if the module has not been built.
4. Serve `target/excel/dist` over HTTPS on `localhost:3000`, using a certificate trusted by
   the Excel host. Keep the output directory structure intact.
5. In Excel, choose **Insert > Add-ins > Upload My Add-in** and select
   `target/excel/dist/excel/manifest.xml`. Try `=PADIC.VALUATION(5,3125)`; it should give `5`.

The `https://localhost:3000/` URLs in the manifest are sideload placeholders, not a deployed
service. The runtime is `/excel/src/functions.html`, the script is `/excel/src/register.js`,
and the metadata is `/excel/generated/functions.json`. The local manifest check verifies these
resources and namespace. Online `office-addin-manifest validate` is a separate owner check
against the built manifest; it is not run by the offline gate. Nothing here publishes the add-in.

For the XLL, see the [XLL page](https://github.com/ricemath/ricemath-padic/blob/main/docs/excel-xll.md).

## Quick start

Type this formula in a cell. The cell shows how many times 5 divides 3125.

```text
=PADIC.VALUATION(5,3125) => 5
```

Type this formula to see an error. The number 4 is not a prime, so the cell shows `#NUM!`. Hover over the cell to read the message.

```text
=PADIC.VALUATION(4,1) => #NUM!: p: must be a prime
```

A p-adic number is one row of four cells: `[p, val, unit, prec]`. This formula adds two of them. The result spills into four cells.

```text
=PADIC.ADD({7,0,2,4},{7,0,3,4}) => 7 | 0 | 5 | 4
```

## Functions

Use the namespace `PADIC`, for example `=PADIC.VALUATION(5,3125)`. This list has the 48 functions of the add-in. Each name links to its section.

| Function | What it does |
|---|---|
| [`ADD`](#add) | Sum known to the smaller absolute precision. |
| [`SUB`](#sub) | Difference known to the smaller absolute precision. |
| [`NEG`](#neg) | Additive inverse with the same valuation and precision. |
| [`MUL`](#mul) | Product known to the smaller relative precision. |
| [`DIV`](#div) | Quotient known to the smaller relative precision. |
| [`INVERSE`](#inverse) | Multiplicative inverse of a nonzero p-adic number. |
| [`POW`](#pow) | Integer power of a p-adic number. |
| [`FROM_INTEGER`](#from_integer) | Exact integer as a p-adic number with the given absolute precision. |
| [`FROM_RATIONAL`](#from_rational) | Fraction num/den as a p-adic number with the given precision. |
| [`DIGITS`](#digits) | Digits of a p-adic number, lowest first. |
| [`FROM_DIGITS`](#from_digits) | P-adic number from its digits, lowest first. |
| [`TO_RATIONAL`](#to_rational) | Rational number [num, den] that the p-adic number represents. |
| [`MAHLER_COEFFICIENTS`](#mahler_coefficients) | Mahler coefficients of a function given by its values at 0, 1, 2, and so on. |
| [`MAHLER_VALUES`](#mahler_values) | Values of a function given by its Mahler coefficients. |
| [`ROOTS_MOD_P`](#roots_mod_p) | Roots modulo p of an integer polynomial. |
| [`HENSEL_LIFT`](#hensel_lift) | Hensel lift of a simple root modulo p. |
| [`HENSEL_LIFT_GENERAL`](#hensel_lift_general) | Hensel lift of a root modulo p whose derivative may vanish to order k. |
| [`SIMPLE_ROOTS`](#simple_roots) | All simple roots in the p-adic integers, lifted to the given precision. |
| [`NEWTON_POLYGON`](#newton_polygon) | Vertices of the Newton polygon of an integer polynomial. |
| [`ROOT_VALUATIONS`](#root_valuations) | Valuations of the roots of an integer polynomial, as slopes of the Newton polygon. |
| [`ROOTS_IN_ZP`](#roots_in_zp) | All roots in the p-adic integers of an integer polynomial. |
| [`SQRT`](#sqrt) | Square root of a p-adic number. |
| [`IS_SQUARE`](#is_square) | Test whether a p-adic number is a square. |
| [`TEICHMULLER`](#teichmuller) | Teichmuller representative of a residue. |
| [`HILBERT_SYMBOL`](#hilbert_symbol) | Hilbert symbol of two p-adic numbers. |
| [`SQUARE_CLASS`](#square_class) | Square class representative of a nonzero p-adic number. |
| [`LOG`](#log) | Iwasawa logarithm with log p = 0. |
| [`EXP`](#exp) | P-adic exponential on its convergence disc. |
| [`PRINCIPAL_UNIT`](#principal_unit) | Principal factor of the unit part of a nonzero p-adic number. |
| [`MORITA_GAMMA`](#morita_gamma) | Morita gamma on the p-adic integers, with capped precision. |
| [`FORM_DISCRIMINANT`](#form_discriminant) | Square class of the determinant of a diagonal quadratic form. |
| [`HASSE_INVARIANT`](#hasse_invariant) | Product of Hilbert symbols over pairs of diagonal entries. |
| [`IS_ISOTROPIC`](#is_isotropic) | Test whether a diagonal quadratic form has a nonzero zero vector. |
| [`UNIT_POWER`](#unit_power) | Raise a principal unit to an integral p-adic exponent. |
| [`PRINCIPAL_ROOT`](#principal_root) | Unique principal-unit root of coprime order. |
| [`IS_NTH_POWER`](#is_nth_power) | Test whether a nonzero p-adic number is an nth power. |
| [`NTH_ROOT`](#nth_root) | An nth root with the input relative precision. |
| [`NTH_ROOT_COUNT`](#nth_root_count) | Number of nth roots of unity in Q_p. |
| [`VALUATION`](#valuation) | Exponent of p in a nonzero integer. |
| [`RATIONAL_VALUATION`](#rational_valuation) | P-adic valuation of an exact fraction. |
| [`PADIC_ABS`](#padic_abs) | P-adic absolute value of an exact fraction. |
| [`FACTORIAL_VALUATION`](#factorial_valuation) | Exponent of p in n!. |
| [`BINOMIAL_VALUATION`](#binomial_valuation) | Exponent of p in C(n, k). |
| [`FACTORIAL_UNIT`](#factorial_unit) | Unit part of n! at valuation zero. |
| [`FACTORIAL_PADIC`](#factorial_padic) | Factorial n! with relative precision prec. |
| [`BINOMIAL_PADIC`](#binomial_padic) | Binomial coefficient C(n, k) with relative precision prec. |
| [`NEW`](#new) | Reserved wrapper constructor; reports an Excel error. |
| [`ZERO`](#zero) | Reserved wrapper zero constructor; reports an Excel error. |

How to give inputs:

- A p-adic input is one horizontal row `[p, val, unit, prec]`. For a nonzero value it means `p^val * unit + O(p^(val+prec))`. Here `p` is a prime, `|val| <= 2^30`, `1 <= prec <= 62`, `0 < unit < p^prec`, `unit` is not divisible by `p`, and `p^prec <= 2^62`.
- Zero is `[p, a, 0, 0]`. It means `O(p^a)`.
- A range of p-adic values has one such row per value.
- A digit range or a coefficient range is read row by row, with the lowest power first. Polynomial coefficients are whole numbers from -2^63 to 2^63-1, and a polynomial has 1 to 33 of them. A digit is a whole number from 0 to p-1.
- Use worksheet ranges or array constants such as `{7,0,2,4}`. The separators depend on the Excel locale.
- A result spills across cells. Keep the cells next to the formula clear.
- `ADD` and `SUB` keep the smaller absolute precision. `MUL` and `DIV` keep the smaller relative precision.
- `ROOTS_MOD_P` and `SIMPLE_ROOTS` need `p <= 2^20`. `TEICHMULLER` needs `a < p`. At `p=2`, a square test or square root of a nonzero value needs at least three relative digits.

### `ADD`

- **In plain words:** Adds two p-adic numbers. The answer is only as exact as the less exact input.
- **Call:** `=PADIC.ADD(a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | p-adic row (4 cells) | none (dimensionless) | p-adic row [p, val, unit, prec] | prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. |
  | `b` | p-adic row (4 cells) | none (dimensionless) | p-adic row with the same prime and bounds as a. | as stated in the meaning |

- **Result:** cells, no unit (dimensionless). The sum. It keeps the smaller absolute precision. In the sheet: One p-adic row `[p, val, unit, prec]` in four cells. A zero is `[p, a, 0, 0]`.
- **Errors:**
  - `#NUM!`: The primes differ, or the result power is out of range (beyond 2^30). Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.ADD({7,0,2,4},{7,0,3,4}) => 7 | 0 | 5 | 4
  ```

- **Method:** Add the aligned digits and cut to the smaller precision.

### `SUB`

- **In plain words:** Subtracts one p-adic number from another. A zero answer means only that the two agree to their precision.
- **Call:** `=PADIC.SUB(a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | p-adic row (4 cells) | none (dimensionless) | p-adic row [p, val, unit, prec] | prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. |
  | `b` | p-adic row (4 cells) | none (dimensionless) | p-adic row with the same prime and bounds as a. | as stated in the meaning |

- **Result:** cells, no unit (dimensionless). The difference. It keeps the smaller absolute precision. In the sheet: One p-adic row `[p, val, unit, prec]` in four cells. A zero is `[p, a, 0, 0]`.
- **Errors:**
  - `#NUM!`: The primes differ, or the result power is out of range. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.SUB({7,0,2,4},{7,0,3,4}) => 7 | 0 | 2400 | 4
  ```

- **Method:** Add `a` and the negation of `b`.

### `NEG`

- **In plain words:** Flips the sign of a p-adic number.
- **Call:** `=PADIC.NEG(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | p-adic row (4 cells) | none (dimensionless) | p-adic row [p, val, unit, prec] | prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. |

- **Result:** cells, no unit (dimensionless). The negative of `x`, with the same precision. In the sheet: One p-adic row `[p, val, unit, prec]` in four cells. A zero is `[p, a, 0, 0]`.
- **Errors:**
  - `#NUM!`: It never fails. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.NEG({7,0,2,4}) => 7 | 0 | 2399 | 4
  ```

- **Method:** Subtract the unit from `p^precision` and keep the valuation.

### `MUL`

- **In plain words:** Multiplies two p-adic numbers.
- **Call:** `=PADIC.MUL(a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | p-adic row (4 cells) | none (dimensionless) | p-adic row [p, val, unit, prec] | prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. |
  | `b` | p-adic row (4 cells) | none (dimensionless) | p-adic row with the same prime and bounds as a. | as stated in the meaning |

- **Result:** cells, no unit (dimensionless). The product. It keeps the smaller relative precision (number of good digits). In the sheet: One p-adic row `[p, val, unit, prec]` in four cells. A zero is `[p, a, 0, 0]`.
- **Errors:**
  - `#NUM!`: The primes differ, or the result power is out of range. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.MUL({7,0,2,4},{7,0,3,4}) => 7 | 0 | 6 | 4
  ```

- **Method:** Multiply the units, add the valuations and cut to the smaller precision.

### `DIV`

- **In plain words:** Divides one p-adic number by another.
- **Call:** `=PADIC.DIV(a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | p-adic row (4 cells) | none (dimensionless) | p-adic row [p, val, unit, prec] | prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. |
  | `b` | p-adic row (4 cells) | none (dimensionless) | nonzero p-adic row with the same prime and bounds as a. | as stated in the meaning |

- **Result:** cells, no unit (dimensionless). The quotient. It keeps the smaller relative precision. In the sheet: One p-adic row `[p, val, unit, prec]` in four cells. A zero is `[p, a, 0, 0]`.
- **Errors:**
  - `#NUM!`: The primes differ, `b` is a zero, or the result power is out of range. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.DIV({7,0,2,4},{7,0,3,4}) => 7 | 0 | 801 | 4
  ```

- **Method:** Multiply `a` by the inverse of the unit of `b`.

### `INVERSE`

- **In plain words:** Gives `1 / x`. Use it when you need to divide by `x` later.
- **Call:** `=PADIC.INVERSE(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | p-adic row (4 cells) | none (dimensionless) | nonzero p-adic row [p, val, unit, prec] | prime p, &#124;val&#124; <= 2^30. |

- **Result:** cells, no unit (dimensionless). The inverse, with the same relative precision. In the sheet: One p-adic row `[p, val, unit, prec]` in four cells. A zero is `[p, a, 0, 0]`.
- **Errors:**
  - `#NUM!`: `x` is a zero. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.INVERSE({7,0,2,4}) => 7 | 0 | 1201 | 4
  ```

- **Method:** Invert the unit modulo `p^precision` and negate the valuation.

### `POW`

- **In plain words:** Raises a p-adic number to a whole power. A negative power divides.
- **Call:** `=PADIC.POW(x, e)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | p-adic row (4 cells) | none (dimensionless) | p-adic row [p, val, unit, prec] | prime p, &#124;val&#124; <= 2^30. |
  | `e` | whole number | none (dimensionless) | whole exponent | -2^63 to 2^63-1. |

- **Result:** cells, no unit (dimensionless). `x` to the power `e`, with the same relative precision. In the sheet: One p-adic row `[p, val, unit, prec]` in four cells. A zero is `[p, a, 0, 0]`.
- **Errors:**
  - `#NUM!`: `x` is a zero and `e` is 0 or less, or the result power is out of range. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.POW({7,0,2,4},3) => 7 | 0 | 8 | 4
  ```

- **Method:** Repeated squaring modulo `p^precision`.

### `FROM_INTEGER`

- **In plain words:** Turns a whole number into a p-adic number. Use it to enter your data.
- **Call:** `=PADIC.FROM_INTEGER(p, n, prec)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | whole number | none (dimensionless) | prime | 2 to 2^64-1. |
  | `n` | whole number, or digit text | none (dimensionless) | whole number | -2^127 to 2^127-1 (digit text above 2^53). |
  | `prec` | whole number | none (dimensionless) | absolute precision | 0 to 62. |

- **Result:** cells, no unit (dimensionless). A p-adic number. The number 0 gives a zero with the stated precision. In the sheet: One p-adic row `[p, val, unit, prec]` in four cells. A zero is `[p, a, 0, 0]`.
- **Errors:**
  - `#NUM!`: `p` is not prime, `prec` is 0, or `p^prec` is more than 2^62. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.FROM_INTEGER(7,100,5) => 7 | 0 | 100 | 5
  ```

- **Method:** Reduce `n` modulo `p^prec` and store the digits.

### `FROM_RATIONAL`

- **In plain words:** Turns a fraction into a p-adic number. Use it when your data is a fraction such as 3/7.
- **Call:** `=PADIC.FROM_RATIONAL(p, num, den, prec)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | whole number | none (dimensionless) | prime | 2 to 2^64-1. |
  | `num` | whole number | none (dimensionless) | whole numerator | -2^127 to 2^127-1. |
  | `den` | whole number | none (dimensionless) | whole nonzero denominator | -2^127 to 2^127-1. |
  | `prec` | whole number | none (dimensionless) | precision | 0 to 62. |

- **Result:** cells, no unit (dimensionless). A p-adic number. In the sheet: One p-adic row `[p, val, unit, prec]` in four cells. A zero is `[p, a, 0, 0]`.
- **Errors:**
  - `#NUM!`: `p` is not prime, `den` is 0, `prec` is 0, or `p^prec` is more than 2^62. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.FROM_RATIONAL(7,1,2,5) => 7 | 0 | 8404 | 5
  ```

- **Method:** Divide `num` by `den` using exact modular arithmetic.

### `DIGITS`

- **In plain words:** Writes the digits of a p-adic number into your list, lowest digit first.
- **Call:** `=PADIC.DIGITS(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | p-adic row (4 cells) | none (dimensionless) | p-adic row [p, val, unit, prec] | prime p, &#124;val&#124; <= 2^30. |

- **Result:** cells, no unit (dimensionless). The count of digits written. A zero writes none. In the sheet: One column of digits, lowest power first. Each digit is a whole number from 0 to p-1.
- **Errors:**
  - `#NUM!`: `out` is too short. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.DIGITS({7,0,100,4}) => 2 ; 0 ; 2 ; 0
  ```

- **Method:** Read the unit in base `p`.

### `FROM_DIGITS`

- **In plain words:** Builds a p-adic number from its digits, lowest digit first.
- **Call:** `=PADIC.FROM_DIGITS(p, val, digits)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | whole number | none (dimensionless) | prime | 2 to 2^64-1. |
  | `val` | whole number | none (dimensionless) | valuation | &#124;val&#124; <= 2^30. |
  | `digits` | range of cells | none (dimensionless) | range of digits from 0 to p-1 | row by row. |

- **Result:** cells, no unit (dimensionless). A p-adic number. In the sheet: One p-adic row `[p, val, unit, prec]` in four cells. A zero is `[p, a, 0, 0]`.
- **Errors:**
  - `#NUM!`: `p` is not prime, `val` is out of range, `digits` is empty, a digit is `p` or more, or there are too many digits. It also fails when the final power is out of range. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.FROM_DIGITS(7,0,{2,0,1}) => 7 | 0 | 51 | 3
  ```

- **Method:** Sum `digit[i] x p^i`, multiply by `p^val` and store the result in normal form.

### `TO_RATIONAL`

- **In plain words:** Finds the small fraction that a p-adic number stands for. Use it to get a readable answer back.
- **Call:** `=PADIC.TO_RATIONAL(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | p-adic row (4 cells) | none (dimensionless) | p-adic row [p, val, unit, prec] | prime p, &#124;val&#124; <= 2^30. |

- **Result:** cells, no unit (dimensionless). A pair `(top, bottom)` with the bottom above 0. In the sheet: Two cells `[num, den]`: the numerator and the denominator of the fraction.
- **Errors:**
  - `#NUM!`: No small enough fraction fits the digits, or the numbers do not fit 128 bits. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.TO_RATIONAL({7,0,8404,5}) => 1 | 2
  ```

- **Method:** Rational reconstruction: find the fraction whose parts are at most the square root of half the modulus.

### `MAHLER_COEFFICIENTS`

- **In plain words:** Turns a list of sample values `f(0), f(1), ...` into the Mahler coefficients, which describe a function on whole numbers.
- **Call:** `=PADIC.MAHLER_COEFFICIENTS(values)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `values` | range of cells | none (dimensionless) | range | one p-adic row [p, val, unit, prec] per row. |

- **Result:** cells, no unit (dimensionless). The count written (same as the input length). In the sheet: One p-adic row `[p, val, unit, prec]` for each coefficient, in rows that spill down.
- **Errors:**
  - `#NUM!`: `values` is empty, longer than 64, or mixes primes; `out` is too short; or a step overflows the power range. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.MAHLER_COEFFICIENTS({7,0,1,4;7,0,2,4;7,0,4,4}) => 7 | 0 | 1 | 4 ; 7 | 0 | 1 | 4 ; 7 | 0 | 1 | 4
  ```

- **Method:** Take repeated forward differences.

### `MAHLER_VALUES`

- **In plain words:** Does the reverse of `mahler_coefficients`: it turns the coefficients back into the sample values.
- **Call:** `=PADIC.MAHLER_VALUES(coeffs)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coeffs` | range of cells | none (dimensionless) | range | one p-adic row [p, val, unit, prec] per row. |

- **Result:** cells, no unit (dimensionless). The count written. In the sheet: One p-adic row `[p, val, unit, prec]` for each value, in rows that spill down.
- **Errors:**
  - `#NUM!`: `coeffs` is empty, longer than 64, or mixes primes; `out` is too short; or a step overflows. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.MAHLER_VALUES({7,0,1,4;7,0,1,4}) => 7 | 0 | 1 | 4 ; 7 | 0 | 2 | 4
  ```

- **Method:** Sum with binomial weights, in place.

### `ROOTS_MOD_P`

- **In plain words:** Finds every whole number from 0 to `p - 1` that makes the polynomial divisible by `p`. These are the starting points for exact roots.
- **Call:** `=PADIC.ROOTS_MOD_P(p, coeffs)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | whole number | none (dimensionless) | prime | 2 to 2^64-1. |
  | `coeffs` | range of cells | none (dimensionless) | range of whole coefficients | lowest degree first. |

- **Result:** cells, no unit (dimensionless). The count of roots, listed once each in rising order. In the sheet: One column of roots modulo p, each a whole number from 0 to p-1.
- **Errors:**
  - `#NUM!`: `p` is out of range, `coeffs` is empty or too long, `out` is too short, or every coefficient is divisible by `p`. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.ROOTS_MOD_P(7,{-2,0,1}) => 3 ; 4
  ```

- **Method:** Test every residue.

### `HENSEL_LIFT`

- **In plain words:** Improves one known root modulo `p` to many digits. Use it when the root is simple (the polynomial is not flat there).
- **Call:** `=PADIC.HENSEL_LIFT(p, coeffs, a0, prec)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | whole number | none (dimensionless) | prime | 2 to 2^64-1. |
  | `coeffs` | range of cells | none (dimensionless) | range of whole coefficients | lowest degree first. |
  | `a0` | whole number | none (dimensionless) | root modulo p | 0 to 2^64-1. |
  | `prec` | whole number | none (dimensionless) | precision | 0 to 62. |

- **Result:** cells, no unit (dimensionless). A p-adic number with absolute precision `prec`. In the sheet: One p-adic row `[p, val, unit, prec]` in four cells. A zero is `[p, a, 0, 0]`.
- **Errors:**
  - `#NUM!`: `p` is not prime, `coeffs` has a bad length, `a0` is `p` or more, `prec` is out of range, or `a0` is not a simple root. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.HENSEL_LIFT(7,{-2,0,1},3,5) => 7 | 0 | 4567 | 5
  ```

- **Method:** Newton's method modulo `p^prec`.

### `HENSEL_LIFT_GENERAL`

- **In plain words:** Improves a root even when the polynomial is flat at the starting point, if the start is close enough.
- **Call:** `=PADIC.HENSEL_LIFT_GENERAL(p, coeffs, a0, k, prec)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | whole number | none (dimensionless) | prime | 2 to 2^64-1. |
  | `coeffs` | range of cells | none (dimensionless) | range of whole coefficients | lowest degree first. |
  | `a0` | whole number | none (dimensionless) | start value | 0 to 2^64-1. |
  | `k` | whole number | none (dimensionless) | number of digits of a0 | 0 to 62; a0 must be below p^k |
  | `prec` | whole number | none (dimensionless) | precision | 0 to 62. |

- **Result:** cells, no unit (dimensionless). A p-adic number with absolute precision `prec`. In the sheet: One p-adic row `[p, val, unit, prec]` in four cells. A zero is `[p, a, 0, 0]`.
- **Errors:**
  - `#NUM!`: An input is out of range, the derivative is 0, the start is not close enough to a root, or the work modulus is above 2^62. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.HENSEL_LIFT_GENERAL(7,{-2,0,1},3,1,5) => 7 | 0 | 4567 | 5
  ```

- **Method:** Newton's method after dividing out the power of `p` of the derivative.

### `SIMPLE_ROOTS`

- **In plain words:** Finds every simple root in the p-adic whole numbers, with many digits.
- **Call:** `=PADIC.SIMPLE_ROOTS(p, coeffs, prec)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | whole number | none (dimensionless) | prime | 2 to 2^64-1. |
  | `coeffs` | range of cells | none (dimensionless) | range of whole coefficients | lowest degree first. |
  | `prec` | whole number | none (dimensionless) | precision | 0 to 62. |

- **Result:** cells, no unit (dimensionless). The count of roots, in order modulo `p`. Double roots are skipped. In the sheet: One p-adic row `[p, val, unit, prec]` for each root, in rows that spill down.
- **Errors:**
  - `#NUM!`: An input is out of range, or every coefficient is divisible by `p`. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.SIMPLE_ROOTS(7,{-2,0,1},5) => 7 | 0 | 4567 | 5 ; 7 | 0 | 12240 | 5
  ```

- **Method:** Find roots modulo `p` and lift each with Newton's method.

### `NEWTON_POLYGON`

- **In plain words:** Draws the "Newton polygon" of a polynomial: a lower outline that shows how big the roots are.
- **Call:** `=PADIC.NEWTON_POLYGON(p, coeffs)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | whole number | none (dimensionless) | prime | 2 to 2^64-1. |
  | `coeffs` | range of cells | none (dimensionless) | range of whole coefficients | lowest degree first. |

- **Result:** cells, no unit (dimensionless). The count of corner points written. Each is a pair (index, valuation). In the sheet: Rows `[degree, valuation]`, one for each corner of the polygon.
- **Errors:**
  - `#NUM!`: `p` is not prime, `coeffs` is empty, too long or all zero, or `out` is too short. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.NEWTON_POLYGON(7,{-7,0,1}) => 0 | 1 ; 2 | 0
  ```

- **Method:** Take the lower convex hull of the points (index, valuation of the coefficient).

### `ROOT_VALUATIONS`

- **In plain words:** Tells you the sizes of the roots of a polynomial without finding them.
- **Call:** `=PADIC.ROOT_VALUATIONS(p, coeffs)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | whole number | none (dimensionless) | prime | 2 to 2^64-1. |
  | `coeffs` | range of cells | none (dimensionless) | range of whole coefficients | lowest degree first. |

- **Result:** cells, no unit (dimensionless). The count of triples (top, bottom, count): a size as a fraction and how many roots have it. In the sheet: Rows `[numerator, denominator, multiplicity]`: the valuation as a fraction, and how many roots have it.
- **Errors:**
  - `#NUM!`: `p` is not prime, `coeffs` is empty, too long or all zero, or `out` is too short. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.ROOT_VALUATIONS(7,{-7,0,1}) => 1 | 2 | 2
  ```

- **Method:** Read the slopes of the Newton polygon.

### `ROOTS_IN_ZP`

- **In plain words:** Finds every root in the p-adic whole numbers, even double roots.
- **Call:** `=PADIC.ROOTS_IN_ZP(p, coeffs, prec)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | whole number | none (dimensionless) | prime | 2 to 2^64-1. |
  | `coeffs` | range of cells | none (dimensionless) | range of whole coefficients | lowest degree first. |
  | `prec` | whole number | none (dimensionless) | precision | 0 to 62. |

- **Result:** cells, no unit (dimensionless). The count of roots found. In the sheet: One p-adic row `[p, val, unit, prec]` for each root, in rows that spill down.
- **Errors:**
  - `#NUM!`: An input is out of range, every coefficient is divisible by `p`, a repeated root cannot be resolved, or the work modulus is above 2^62. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.ROOTS_IN_ZP(7,{-2,0,1},5) => 7 | 0 | 4567 | 5 ; 7 | 0 | 12240 | 5
  ```

- **Method:** Search digit by digit and lift each branch.

### `SQRT`

- **In plain words:** Finds a square root of a p-adic number, if one exists.
- **Call:** `=PADIC.SQRT(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | p-adic row (4 cells) | none (dimensionless) | p-adic row [p, val, unit, prec] | prime p, &#124;val&#124; <= 2^30. |

- **Result:** cells, no unit (dimensionless). A root. For odd primes it keeps the precision. For prime 2 it loses one digit. In the sheet: One p-adic row `[p, val, unit, prec]` in four cells. A zero is `[p, a, 0, 0]`.
- **Errors:**
  - `#NUM!`: `x` has an odd valuation, its unit is not a square, or (prime 2) it has fewer than 3 good digits. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.SQRT({7,0,2,4}) => 7 | 0 | 2166 | 4
  ```

- **Method:** Newton's method on the unit, then halve the valuation.

### `IS_SQUARE`

- **In plain words:** Tells you whether a p-adic number has a square root. Use it when you do not need the root itself.
- **Call:** `=PADIC.IS_SQUARE(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | p-adic row (4 cells) | none (dimensionless) | p-adic row [p, val, unit, prec] | prime p, &#124;val&#124; <= 2^30. |

- **Result:** logical, no unit (dimensionless). `true` or `false`. A zero gives `true`. In the sheet: `TRUE` or `FALSE` in one cell.
- **Errors:**
  - `#NUM!`: Prime 2 with an even valuation and fewer than 3 good digits. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.IS_SQUARE({7,0,3,4}) => FALSE
  ```

- **Method:** Check that the valuation is even and the unit is a square.

### `TEICHMULLER`

- **In plain words:** Gives the "cleanest" p-adic number that has the same last digit as `a`. Use it when you need a root of 1 that matches a residue.
- **Call:** `=PADIC.TEICHMULLER(p, a, prec)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | whole number | none (dimensionless) | prime | 2 to 2^64-1. |
  | `a` | whole number | none (dimensionless) | residue | 0 to 2^64-1. |
  | `prec` | whole number | none (dimensionless) | precision | 0 to 62. |

- **Result:** cells, no unit (dimensionless). A p-adic number. Input 0 gives a zero. In the sheet: One p-adic row `[p, val, unit, prec]` in four cells. A zero is `[p, a, 0, 0]`.
- **Errors:**
  - `#NUM!`: `p` is not prime, `a` is `p` or more, `prec` is 0, or `p^prec` is more than 2^62. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.TEICHMULLER(7,3,5) => 7 | 0 | 1354 | 5
  ```

- **Method:** Raise `a` to the power `p` again and again until the digits stop changing.

### `HILBERT_SYMBOL`

- **In plain words:** Gives the Hilbert symbol of two numbers: `1` if `a x^2 + b y^2 = 1` can be solved, `-1` if not.
- **Call:** `=PADIC.HILBERT_SYMBOL(a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | p-adic row (4 cells) | none (dimensionless) | nonzero p-adic row [p, val, unit, prec] | prime p, &#124;val&#124; <= 2^30. |
  | `b` | p-adic row (4 cells) | none (dimensionless) | nonzero p-adic row with the same prime as a. | as stated in the meaning |

- **Result:** number, no unit (dimensionless). `1` or `-1`. In the sheet: One number in one cell.
- **Errors:**
  - `#NUM!`: The primes differ, a number is zero, or prime 2 has too few digits. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.HILBERT_SYMBOL({7,0,3,4},{7,1,2,4}) => -1
  ```

- **Method:** Use the standard formula with Legendre symbols.

### `SQUARE_CLASS`

- **In plain words:** Sorts a number into its "square class": two numbers share a class when one is the other times a square.
- **Call:** `=PADIC.SQUARE_CLASS(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | p-adic row (4 cells) | none (dimensionless) | p-adic row [p, val, unit, prec] | prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. Nonzero; at p=2, prec >= 3. |

- **Result:** number, no unit (dimensionless). A small whole number that stands for the class. In the sheet: One number in one cell.
- **Errors:**
  - `#NUM!`: `x` is a zero, or prime 2 has too few digits. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.SQUARE_CLASS({7,0,3,4}) => 3
  ```

- **Method:** Look at the valuation and the unit modulo 8 (prime 2) or the residue (odd prime).

### `LOG`

- **In plain words:** Gives the p-adic logarithm of a number. Use it to turn products into sums.
- **Call:** `=PADIC.LOG(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | p-adic row (4 cells) | none (dimensionless) | p-adic row [p, val, unit, prec] | prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. Nonzero. |

- **Result:** cells, no unit (dimensionless). A p-adic number known to the relative precision of `x`. In the sheet: One p-adic row `[p, val, unit, prec]` in four cells. A zero is `[p, a, 0, 0]`.
- **Errors:**
  - `#NUM!`: `x` is a zero. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.LOG({7,0,8,4}) => 7 | 1 | 71 | 3
  ```

- **Method:** Use the series on the unit part. The factors `p` and `-1` give 0.

### `EXP`

- **In plain words:** Gives the p-adic exponential of a number that is small enough to converge.
- **Call:** `=PADIC.EXP(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | p-adic row (4 cells) | none (dimensionless) | p-adic row [p, val, unit, prec] | prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. Valuation >= 1 for odd p, >= 2 for p=2. |

- **Result:** cells, no unit (dimensionless). A unit. Its precision is the smaller of the input precision and the most that fits in 2^62. In the sheet: One p-adic row `[p, val, unit, prec]` in four cells. A zero is `[p, a, 0, 0]`.
- **Errors:**
  - `#NUM!`: `x` is outside the range where the series converges. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.EXP({7,1,1,4}) => 7 | 0 | 890 | 5
  ```

- **Method:** Sum the series `x^k / k!`.

### `PRINCIPAL_UNIT`

- **In plain words:** Strips the power of `p` and the root-of-1 factor from a number, and leaves the part that is close to 1.
- **Call:** `=PADIC.PRINCIPAL_UNIT(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | p-adic row (4 cells) | none (dimensionless) | p-adic row [p, val, unit, prec] | prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. Nonzero. |

- **Result:** cells, no unit (dimensionless). A number that is 1 modulo `p` (modulo 4 for prime 2). In the sheet: One p-adic row `[p, val, unit, prec]` in four cells. A zero is `[p, a, 0, 0]`.
- **Errors:**
  - `#NUM!`: `x` is a zero. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.PRINCIPAL_UNIT({7,0,3,4}) => 7 | 0 | 743 | 4
  ```

- **Method:** Divide by the Teichmuller factor of the unit.

### `MORITA_GAMMA`

- **In plain words:** Gives Morita's p-adic gamma function, a smooth stand-in for the factorial on p-adic numbers. It is not the usual gamma function.
- **Call:** `=PADIC.MORITA_GAMMA(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | p-adic row (4 cells) | none (dimensionless) | p-adic row [p, val, unit, prec] | prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. p <= 2^20, val >= 0, absolute precision >= 1. |

- **Result:** cells, no unit (dimensionless). A unit (valuation 0). Its precision is capped near 2^20 residues. In the sheet: One p-adic row `[p, val, unit, prec]` in four cells. A zero is `[p, a, 0, 0]`.
- **Errors:**
  - `#NUM!`: The prime is above 2^20, the valuation is negative, or the absolute precision is below 1. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.MORITA_GAMMA({7,0,3,4}) => 7 | 0 | 2399 | 4
  ```

- **Method:** Multiply the integers below `n` that `p` does not divide, with a sign, and extend by continuity.

### `FORM_DISCRIMINANT`

- **In plain words:** Gives the square class of the product of the numbers on the diagonal of a quadratic form.
- **Call:** `=PADIC.FORM_DISCRIMINANT(diag)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diag` | range of cells | none (dimensionless) | range of 1 to 8 nonzero p-adic rows [p, val, unit, prec] | one prime, prec >= 3 at p=2. |

- **Result:** number, no unit (dimensionless). A small whole number (the class). In the sheet: One number in one cell.
- **Errors:**
  - `#NUM!`: `diag` is empty, too long or mixes primes; an entry is zero or has too few digits; or the product is out of range. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.FORM_DISCRIMINANT({7,0,1,4;7,0,3,4}) => 3
  ```

- **Method:** Multiply the entries and take the square class.

### `HASSE_INVARIANT`

- **In plain words:** Gives a sign that, with the discriminant, tells quadratic forms apart.
- **Call:** `=PADIC.HASSE_INVARIANT(diag)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diag` | range of cells | none (dimensionless) | range of 1 to 8 nonzero p-adic rows [p, val, unit, prec] | one prime, prec >= 3 at p=2. |

- **Result:** number, no unit (dimensionless). `1` or `-1`. In the sheet: One number in one cell.
- **Errors:**
  - `#NUM!`: `diag` is empty, too long or mixes primes, or an entry is zero or has too few digits. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.HASSE_INVARIANT({7,0,1,4;7,0,3,4}) => 1
  ```

- **Method:** Multiply the Hilbert symbols of all pairs of entries.

### `IS_ISOTROPIC`

- **In plain words:** Tells you whether a quadratic form can be zero for some input that is not all zeros.
- **Call:** `=PADIC.IS_ISOTROPIC(diag)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diag` | range of cells | none (dimensionless) | range of 1 to 8 nonzero p-adic rows [p, val, unit, prec] | one prime, prec >= 3 at p=2. |

- **Result:** logical, no unit (dimensionless). `true` or `false`. In the sheet: `TRUE` or `FALSE` in one cell.
- **Errors:**
  - `#NUM!`: `diag` is empty, too long or mixes primes, an entry is zero or has too few digits, or the determinant is out of range. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.IS_ISOTROPIC({7,0,1,4;7,0,3,4}) => TRUE
  ```

- **Method:** Use the size of the form, the discriminant and the Hasse invariant.

### `UNIT_POWER`

- **In plain words:** Raises a number that is close to 1 to a p-adic power, not just a whole power.
- **Call:** `=PADIC.UNIT_POWER(x, a)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | p-adic row (4 cells) | none (dimensionless) | p-adic row [p, val, unit, prec] | prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. Valuation zero; unit 1 mod p, or 1 mod 4 at p=2. |
  | `a` | p-adic row (4 cells) | none (dimensionless) | p-adic row [p, val, unit, prec] | prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. Same prime as x; val >= 0. |

- **Result:** cells, no unit (dimensionless). A p-adic number. In the sheet: One p-adic row `[p, val, unit, prec]` in four cells. A zero is `[p, a, 0, 0]`.
- **Errors:**
  - `#NUM!`: `x` is not close to 1, `a` has a negative valuation, or the primes differ. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.UNIT_POWER({7,0,8,4},{7,0,3,4}) => 7 | 0 | 512 | 4
  ```

- **Method:** Raise `x` to a whole power that agrees with `a` to the needed digits.

### `PRINCIPAL_ROOT`

- **In plain words:** Finds the n-th root of a number that is close to 1.
- **Call:** `=PADIC.PRINCIPAL_ROOT(x, n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | p-adic row (4 cells) | none (dimensionless) | p-adic row [p, val, unit, prec] | prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. Principal unit: val=0, unit 1 mod p or 1 mod 4 at p=2. |
  | `n` | whole number | none (dimensionless) | index | 1 to 2^64-1, coprime to p. |

- **Result:** cells, no unit (dimensionless). The one root that is also close to 1. In the sheet: One p-adic row `[p, val, unit, prec]` in four cells. A zero is `[p, a, 0, 0]`.
- **Errors:**
  - `#NUM!`: `x` is a zero or not close to 1, or `n` is 0 or divisible by `p`. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.PRINCIPAL_ROOT({7,0,8,4},3) => 7 | 0 | 2094 | 4
  ```

- **Method:** Raise `x` to the inverse of `n` modulo `p^precision`.

### `IS_NTH_POWER`

- **In plain words:** Tells you whether a number is an n-th power.
- **Call:** `=PADIC.IS_NTH_POWER(x, n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | p-adic row (4 cells) | none (dimensionless) | p-adic row [p, val, unit, prec] | prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. Nonzero, p <= 2^20. |
  | `n` | whole number | none (dimensionless) | index | 1 to 2^64-1, coprime to p. |

- **Result:** logical, no unit (dimensionless). `true` or `false`. In the sheet: `TRUE` or `FALSE` in one cell.
- **Errors:**
  - `#NUM!`: `x` is a zero, the prime is above 2^20, or `n` is 0 or divisible by the prime. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.IS_NTH_POWER({7,0,8,4},3) => TRUE
  ```

- **Method:** Check that `n` divides the valuation and that the residue is an n-th power.

### `NTH_ROOT`

- **In plain words:** Finds an n-th root of a number, when one exists.
- **Call:** `=PADIC.NTH_ROOT(x, n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | p-adic row (4 cells) | none (dimensionless) | p-adic row [p, val, unit, prec] | prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. Nonzero, p <= 2^20. |
  | `n` | whole number | none (dimensionless) | index | 1 to 2^64-1, coprime to p. |

- **Result:** cells, no unit (dimensionless). A root with the relative precision of `x`. In the sheet: One p-adic row `[p, val, unit, prec]` in four cells. A zero is `[p, a, 0, 0]`.
- **Errors:**
  - `#NUM!`: `x` is a zero or not an n-th power, the prime is above 2^20, or `n` is 0 or divisible by the prime. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.NTH_ROOT({7,0,8,4},3) => 7 | 0 | 2094 | 4
  ```

- **Method:** Take the root of the residue, then lift it with Newton's method.

### `NTH_ROOT_COUNT`

- **In plain words:** Counts how many n-th roots of 1 exist in the p-adic numbers.
- **Call:** `=PADIC.NTH_ROOT_COUNT(p, n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | whole number | none (dimensionless) | prime | 2 to 2^20. |
  | `n` | whole number | none (dimensionless) | index | 1 to 2^64-1, coprime to p. |

- **Result:** number, no unit (dimensionless). A count. It is the greatest common divisor of `n` and `p - 1` (1 for prime 2). In the sheet: One number in one cell.
- **Errors:**
  - `#NUM!`: `p` is not prime or is above 2^20, or `n` is 0 or divisible by `p`. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.NTH_ROOT_COUNT(7,3) => 3
  ```

- **Method:** Compute the greatest common divisor.

### `VALUATION`

- **In plain words:** Tells you how many times your prime divides a whole number. Use it when you want to know how "p-heavy" a number is.
- **Call:** `=PADIC.VALUATION(p, n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | whole number | none (dimensionless) | prime | 2 to 2^64-1. |
  | `n` | whole number | none (dimensionless) | nonzero integer | -2^127 to 2^127-1. |

- **Result:** number, no unit (dimensionless). A count of factors, 0 or more. In the sheet: One number in one cell.
- **Errors:**
  - `#NUM!`: `p` is not prime, or `n` is 0 (a count would never end). Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.VALUATION(5,3125) => 5
  ```

- **Method:** Divide `n` by `p` again and again and count the divisions.
- **Note:** the library also has a method on its p-adic type with this name. It is not an Excel function. Reads the power of `p` that stands in front of the digits. For a zero it gives the power of the error term.

### `RATIONAL_VALUATION`

- **In plain words:** Tells you how many times your prime divides a fraction. A negative answer means the prime divides the bottom part more often.
- **Call:** `=PADIC.RATIONAL_VALUATION(p, num, den)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | whole number | none (dimensionless) | prime | 2 to 2^64-1. |
  | `num` | whole number | none (dimensionless) | integer numerator | -2^127 to 2^127-1. Nonzero. |
  | `den` | whole number | none (dimensionless) | nonzero integer denominator | -2^127 to 2^127-1. |

- **Result:** number, no unit (dimensionless). A whole number, positive, zero or negative. In the sheet: One number in one cell.
- **Errors:**
  - `#NUM!`: `p` is not prime, `den` is 0, or `num` is 0. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.RATIONAL_VALUATION(5,50,3) => 2
  ```

- **Method:** Count the factors of `p` in `num` and subtract the count for `den`.

### `PADIC_ABS`

- **In plain words:** Tells you how "big" a fraction is when you look at it through your prime. A number with many factors of `p` counts as small.
- **Call:** `=PADIC.PADIC_ABS(p, num, den)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | whole number | none (dimensionless) | prime | 2 to 2^64-1. |
  | `num` | whole number | none (dimensionless) | integer numerator | -2^127 to 2^127-1. |
  | `den` | whole number | none (dimensionless) | nonzero integer denominator | -2^127 to 2^127-1. |

- **Result:** cells, no unit (dimensionless). An exact fraction `(top, bottom)`. Zero gives `(0, 1)`. In the sheet: Two cells `[num, den]`: the numerator and the denominator of the exact fraction.
- **Errors:**
  - `#NUM!`: `p` is not prime, `den` is 0, or the answer does not fit in 128 bits. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.PADIC_ABS(5,50,3) => 1 | 25
  ```

- **Method:** Find the valuation `v` and return `p` to the power `-v` as a fraction.

### `FACTORIAL_VALUATION`

- **In plain words:** Tells you how many times your prime divides `n!` (1 x 2 x ... x n). You get the answer without building the huge product.
- **Call:** `=PADIC.FACTORIAL_VALUATION(p, n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | whole number | none (dimensionless) | prime | 2 to 2^64-1. |
  | `n` | whole number, or digit text | none (dimensionless) | whole number, 0 to 2^64-1 | digit text above 2^53. |

- **Result:** number, no unit (dimensionless). A count of factors, 0 or more. In the sheet: One number in one cell.
- **Errors:**
  - `#NUM!`: `p` is not prime. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.FACTORIAL_VALUATION(5,100) => 24
  ```

- **Method:** Add `n/p`, `n/p^2`, `n/p^3` and so on, each rounded down (Legendre's formula).

### `BINOMIAL_VALUATION`

- **In plain words:** Tells you how many times your prime divides "n choose k", the number of ways to pick `k` items from `n`.
- **Call:** `=PADIC.BINOMIAL_VALUATION(p, n, k)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | whole number | none (dimensionless) | prime | 2 to 2^64-1. |
  | `n` | whole number, or digit text | none (dimensionless) | whole number, 0 to 2^64-1 | digit text above 2^53. |
  | `k` | whole number | none (dimensionless) | whole number | 0 <= k <= n. |

- **Result:** number, no unit (dimensionless). A count of factors, 0 or more. In the sheet: One number in one cell.
- **Errors:**
  - `#NUM!`: `p` is not prime, or `k` is larger than `n`. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.BINOMIAL_VALUATION(5,100,50) => 0
  ```

- **Method:** Take the count for `n!` and subtract the counts for `k!` and `(n-k)!`.

### `FACTORIAL_UNIT`

- **In plain words:** Gives `n!` with all factors of `p` removed. Use it when only the part that `p` does not divide matters.
- **Call:** `=PADIC.FACTORIAL_UNIT(p, n, prec)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | whole number | none (dimensionless) | prime | 2 to 2^20. |
  | `n` | whole number, or digit text | none (dimensionless) | whole number, 0 to 2^64-1 | digit text above 2^53. |
  | `prec` | whole number | none (dimensionless) | relative precision | 1 to 20 with p^prec <= 2^20. |

- **Result:** cells, no unit (dimensionless). A p-adic number with valuation 0 and precision `prec`. In the sheet: One p-adic row `[p, val, unit, prec]` in four cells. A zero is `[p, a, 0, 0]`.
- **Errors:**
  - `#NUM!`: `p` is not prime or is above 2^20, or `prec` is out of range. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.FACTORIAL_UNIT(7,10,3) => 7 | 0 | 127 | 3
  ```

- **Method:** Multiply complete blocks of residues modulo `p^prec` and recurse on `n/p`.

### `FACTORIAL_PADIC`

- **In plain words:** Gives `n!` as a p-adic number, with both the power of `p` and the digits.
- **Call:** `=PADIC.FACTORIAL_PADIC(p, n, prec)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | whole number | none (dimensionless) | prime | 2 to 2^20. |
  | `n` | whole number, or digit text | none (dimensionless) | whole number, 0 to 2^64-1 | digit text above 2^53. |
  | `prec` | whole number | none (dimensionless) | relative precision | 1 to 20 with p^prec <= 2^20. |

- **Result:** cells, no unit (dimensionless). A p-adic number with precision `prec`. In the sheet: One p-adic row `[p, val, unit, prec]` in four cells. A zero is `[p, a, 0, 0]`.
- **Errors:**
  - `#NUM!`: `p` or `prec` is out of range, or the power of `p` in `n!` is above 2^30. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.FACTORIAL_PADIC(7,10,3) => 7 | 1 | 127 | 3
  ```

- **Method:** Use Legendre's formula for the power and `factorial_unit` for the digits.

### `BINOMIAL_PADIC`

- **In plain words:** Gives "n choose k" as a p-adic number.
- **Call:** `=PADIC.BINOMIAL_PADIC(p, n, k, prec)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | whole number | none (dimensionless) | prime | 2 to 2^20. |
  | `n` | whole number, or digit text | none (dimensionless) | whole number, 0 to 2^64-1 | digit text above 2^53. |
  | `k` | whole number | none (dimensionless) | whole number | 0 <= k <= n. |
  | `prec` | whole number | none (dimensionless) | relative precision | 1 to 20 with p^prec <= 2^20. |

- **Result:** cells, no unit (dimensionless). A p-adic number with precision `prec`. In the sheet: One p-adic row `[p, val, unit, prec]` in four cells. A zero is `[p, a, 0, 0]`.
- **Errors:**
  - `#NUM!`: `p` or `prec` is out of range, `k` is above `n`, or the power of `p` is above 2^30. Correct it: change the input that the cause names so that it is inside the limits of the table.
- **Example:**

  ```text
  =PADIC.BINOMIAL_PADIC(7,10,3,3) => 7 | 0 | 120 | 3
  ```

- **Method:** Divide the factorial units and use the binomial valuation.

### `NEW`

- **In plain words:** Builds a p-adic number when you already know its valuation, its unit and its precision.
- **Call:** `=PADIC.NEW(p, val, unit, prec)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | whole number | none (dimensionless) | prime | 2 to 2^64-1. |
  | `val` | whole number | none (dimensionless) | valuation | &#124;val&#124; <= 2^30. |
  | `unit` | whole number | none (dimensionless) | unit | 0 to 2^64-1. |
  | `prec` | whole number | none (dimensionless) | precision | 0 to 62. |

- **Result:** cells, no unit (dimensionless). A p-adic number. In the sheet: One p-adic row `[p, val, unit, prec]` in four cells. A zero is `[p, a, 0, 0]`.
- **Errors:**
  - `#VALUE!`: this function is reserved in the add-in, so every call gives this error. Correct it: use `FROM_INTEGER` or `FROM_RATIONAL` to make a p-adic row. Cause in the library: `p` is not prime, `val` is out of range, `prec` does not fit `unit`, or `unit` is not below `p^prec` or is divisible by `p`.
- **Example:**

  ```text
  =PADIC.NEW(7,0,1,4) => #VALUE!: : invalid argument list
  ```

- **Method:** Check the inputs and store them.

### `ZERO`

- **In plain words:** Builds a zero that is known only up to a power of `p`, written `O(p^a)`.
- **Call:** `=PADIC.ZERO(p, abs_prec)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | whole number | none (dimensionless) | prime | 2 to 2^64-1. |
  | `abs_prec` | whole number | none (dimensionless) | absolute precision | &#124;abs_prec&#124; <= 2^30. |

- **Result:** cells, no unit (dimensionless). A zero with that precision. In the sheet: One p-adic row `[p, val, unit, prec]` in four cells. A zero is `[p, a, 0, 0]`.
- **Errors:**
  - `#VALUE!`: this function is reserved in the add-in, so every call gives this error. Correct it: use `FROM_INTEGER` or `FROM_RATIONAL` to make a p-adic row. Cause in the library: `p` is not prime, or the precision is out of range.
- **Example:**

  ```text
  =PADIC.ZERO(7,5) => #VALUE!: : invalid argument list
  ```

- **Method:** Store the zero with no digits.

Not in this language: prime, unit, precision, absolute_precision, is_zero.

## Errors

When a function fails, the cell shows an Excel error. Hover over the cell to read the message. The message names the argument and the cause, for example `p: must be a prime`.

| Cell error | Cause | What you correct |
|---|---|---|
| `#NUM!` | The input is not valid (for example a number that is not a prime, or a number that is not whole), or the library has no value for it (for example an overflow, too little precision, or an argument outside the domain). | Change the input to fit the limits of the function. |
| `#VALUE!` | Another kind of failure. `NEW` and `ZERO` always give it, because they are reserved. | Use another function. For a p-adic row use `FROM_INTEGER` or `FROM_RATIONAL`. |

The add-in can give `#N/A` in principle, but no function gives it today.

```text
=PADIC.VALUATION(5,0) => #NUM!: : the valuation of 0 is infinite
=PADIC.ADD({7,0,2,4},{5,0,3,4}) => #NUM!: b: must have the same prime as a
=PADIC.NEW(7,0,1,4) => #VALUE!: : invalid argument list
```

## Number types

- Excel numeric cells use double precision only. There is no single-precision mode.
- The core of the library computes exact whole-number results.
- A whole number outside the safe double range `-(2^53-1)` to `2^53-1` must be given as digit text, for example `"18446744073709551615"`. Do not let Excel round a big number before the call.
- A big whole-number result is returned as digit text.
- All values are dimensionless: no function has a unit.

## Accuracy

Every result is exact. There is no rounding error in the whole-number results, so the largest error is zero. The tests compare each result with reference values made by separate programs (Python whole numbers and fractions, and the sympy library). The check is equality, not a small tolerance. A second check replays those cases through the add-in code. The examples on this page show up to 12 digits.

## Release notes

Newest first. The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-padic/blob/main/CHANGELOG.md).

- **Unreleased:** no change that you can see after 0.1.1.
- **0.1.1 (2026-12-08):** the Excel add-in is in the repository. It is in no package registry. Build it from a checkout. The functions are the same as in 0.1.0.
- **0.1.0 (2026-12-08):** first release of the library. It has the valuation, make, arithmetic, digit, special, polynomial-root, square, quadratic-form, logarithm and root functions that this page lists.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-padic/issues).

## Technical notes

These notes are for maintainers of the add-in.

### Status

The Office.js add-in is local and unpublished. Nothing has been published to AppSource or npm.
The XLL chain follows this Office.js chain; an XLL is not included here. The private package
has no runtime dependency. Node checks exercise the custom functions without Excel; owner
sideloading is the remaining check in an actual workbook.

### How it works

The shared runtime page `excel/src/functions.html` loads Office.js and `register.js`.
After `Office.onReady`, registration fetches `padic.wasm`, loads the JavaScript wrapper,
calls `setEngine`, installs the Office error factory and associates all 48 function IDs.
The manifest supplies namespace `PADIC` and points Excel at the runtime and metadata.
`excel/generated/functions.json` is generated from the JSDoc in `excel/src/functions.ts`;
check it with `node excel/tools/addin.mjs functions-json --check`.

The functions convert worksheet rows and decimal text to the exact `bigint` interface in
`wasm/js/padic.js`. That wrapper calls the Rust `wasm/` dispatcher, which uses the core crate.
The build emits erasable TypeScript as JavaScript and copies the wrapper, manifest, metadata,
runtime page and built module. See [WebAssembly documentation](wasm.md) for the ABI and Rust build.

### Lint and tests

Host tools are installed by the owner, outside the repository:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

The gate uses that prefix (override with `RICEMATH_JS_TOOLS`); it never runs `npm install`.
Use Node 22 or later with TypeScript stripping. From the repository root run
`nice -n 10 tools/gate.sh`. The Excel steps are:

- Check generated `functions.json` against the JSDoc.
- Run `tsc --strict --noEmit` on the source and test modules.
- Run typescript-eslint strict checks on source and tests, validate exception comments, and
  run `prettier --check excel`, including examples.
- Check the manifest locally.
- Run all `excel/tests/*.test.ts` with Node's `node:test` over the Wasm module. The gate sets
  `RICEMATH_PADIC_WASM` and `RICEMATH_PADIC_RESULTS` to the built module and native replay.
- Build the add-in into `target/excel/dist`.

A lint exception uses only `// eslint-disable-next-line <rule> -- <reason>` on the line before
the affected code. The example and documentation tests have no exceptions. The documentation
test checks the example output line by line, its source block and every metadata ID; a changed
output line reports its document line number. It also checks the required sections.
Fixture replay checks exact integer results; the display example rounds numeric cells to
12 significant digits and preserves decimal text. These are documentation checks, not fixtures.

### Example program

After building the module, run:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/padic.wasm
RICEMATH_PADIC_WASM="$PWD/target/wasm/padic.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

The table shows five formulas from conversion, arithmetic, roots, valuation and gamma,
followed by two error cells and their hover messages. The values separated by `|` occupy
horizontal cells; `;` would separate spilled rows. Numeric cells show up to 12 significant
digits, with trailing zeroes omitted, as in a worksheet's general number display.

<!-- expected output of excel/examples/example.ts -->
```text
Formula => Cells (12 significant digits; | across, ; down)
=PADIC.FROM_RATIONAL(7,1,2,5) => 7 | 0 | 8404 | 5
=PADIC.ADD({7,0,2,4},{7,0,3,4}) => 7 | 0 | 5 | 4
=PADIC.SQRT({7,0,4,4}) => 7 | 0 | 2 | 4
=PADIC.VALUATION(5,3125) => 5
=PADIC.MORITA_GAMMA({7,0,3,4}) => 7 | 0 | 2399 | 4
=PADIC.VALUATION(4,1) => #NUM!: p: must be a prime
=PADIC.NEW(7,0,1,4) => #VALUE!: : invalid argument list
```

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/padic.js";
import { setEngine } from "../src/engine.ts";
import type { Row } from "../src/engine.ts";
import * as fn from "../src/functions.ts";

const wasm = process.argv[2];
if (!wasm) throw new Error("Usage: node excel/examples/example.ts <module.wasm>");
setEngine(await load(await readFile(wasm)));

type Value = number | string | Row;
function cell(value: number | string): string {
  return typeof value === "number" ? String(Number(value.toPrecision(12))) : value;
}
function display(value: Value): string {
  return Array.isArray(value)
    ? value.map((row: (number | string)[]): string => row.map(cell).join(" | ")).join(" ; ")
    : cell(value);
}
function print(formula: string, evaluate: () => Value): void {
  try {
    console.log(`${formula} => ${display(evaluate())}`);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    console.log(`${formula} => ${error.message}`);
  }
}

console.log("Formula => Cells (12 significant digits; | across, ; down)");
print("=PADIC.FROM_RATIONAL(7,1,2,5)", (): Row => fn.from_rational(7, 1, 2, 5));
print("=PADIC.ADD({7,0,2,4},{7,0,3,4})", (): Row => fn.add([[7, 0, 2, 4]], [[7, 0, 3, 4]]));
print("=PADIC.SQRT({7,0,4,4})", (): Row => fn.sqrt([[7, 0, 4, 4]]));
print("=PADIC.VALUATION(5,3125)", (): number => fn.valuation(5, 3125));
print("=PADIC.MORITA_GAMMA({7,0,3,4})", (): Row => fn.morita_gamma([[7, 0, 3, 4]]));
print("=PADIC.VALUATION(4,1)", (): number => fn.valuation(4, 1));
print("=PADIC.NEW(7,0,1,4)", (): Row => fn.new_value(7, 0, 1, 4));
```

**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
