# ricemathpadic

**Languages:** [Rust](https://github.com/ricemath/ricemath-padic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-padic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-padic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-padic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-padic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-padic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-padic/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-padic/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-padic/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-padic/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-padic/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-padic/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#vb)

`ricemath-padic` is a library for a kind of number called a p-adic number. A p-adic number is a way to look at whole numbers and fractions through one prime number `p`. `ricemathpadic` brings this library to R. Every result is exact, at a stated precision.

## Install

You need R 4.0 or later, a C compiler and the C library of ricemath-padic. Build the C library once, then install the package from the `r` folder:

```sh
cargo build --release -p ricemath-padic-capi
R CMD INSTALL r
```

Then load the package in R:

```r
library(ricemathpadic)
```

## Quick start

A p-adic value is a text vector of four items: `p`, the valuation, the unit and the precision. This program finds a valuation, builds the fraction 1/3 in base 5 and rebuilds the fraction.

```r
library(ricemathpadic)
padic_valuation(5, 50)
x <- padic_from_rational(5, 1, 3, 6)
x
padic_to_rational(x)
```

Output:

```
[1] 2
[1] "5" "0" "10417" "6"
[1] "1" "3"
```

## Numbers and errors

- A whole number above 2^53 goes in and out as decimal text, so no digit is lost.
- A p-adic value is a character vector `c(p, val, unit, prec)`: the value is p^val * unit, known up to p^(val + prec).
- A bad input does not stop R. The call stops with an R error. Its text has the kind of the error (`invalid_input`, `no_value`, `null_pointer`, `panic` or `unknown_error`), the code, the name of the input and a reason. Catch it with `tryCatch`.

```r
tryCatch(padic_valuation(4, 8), error = function(e) conditionMessage(e))
```

## Functions

Each function name starts with `padic_`. The sections below give the inputs, the units and the result.

### add

**R call:** `padic_add(a, b)`

**In plain words:** Adds two p-adic numbers. The answer is only as exact as the less exact input.

**Inputs:** `a` and `b`: p-adic numbers with the same prime.

**Result:** The sum. It keeps the smaller absolute precision.

**It fails when:** The primes differ, or the result power is out of range (beyond 2^30).

### div

**R call:** `padic_div(a, b)`

**In plain words:** Divides one p-adic number by another.

**Inputs:** `a` and `b`: p-adic numbers with the same prime. `b` may not be a zero.

**Result:** The quotient. It keeps the smaller relative precision.

**It fails when:** The primes differ, `b` is a zero, or the result power is out of range.

### inverse

**R call:** `padic_inverse(x)`

**In plain words:** Gives `1 / x`. Use it when you need to divide by `x` later.

**Inputs:** `x`: a p-adic number that is not zero.

**Result:** The inverse, with the same relative precision.

**It fails when:** `x` is a zero.

### mul

**R call:** `padic_mul(a, b)`

**In plain words:** Multiplies two p-adic numbers.

**Inputs:** `a` and `b`: p-adic numbers with the same prime.

**Result:** The product. It keeps the smaller relative precision (number of good digits).

**It fails when:** The primes differ, or the result power is out of range.

### neg

**R call:** `padic_neg(x)`

**In plain words:** Flips the sign of a p-adic number.

**Inputs:** `x`: a p-adic number.

**Result:** The negative of `x`, with the same precision.

**It fails when:** It never fails.

### pow

**R call:** `padic_pow(x, e)`

**In plain words:** Raises a p-adic number to a whole power. A negative power divides.

**Inputs:** `x`: a p-adic number. `e`: a whole number (64 bits), positive, zero or negative.

**Result:** `x` to the power `e`, with the same relative precision.

**It fails when:** `x` is a zero and `e` is 0 or less, or the result power is out of range.

### sub

**R call:** `padic_sub(a, b)`

**In plain words:** Subtracts one p-adic number from another. A zero answer means only that the two agree to their precision.

**Inputs:** `a` and `b`: p-adic numbers with the same prime.

**Result:** The difference. It keeps the smaller absolute precision.

**It fails when:** The primes differ, or the result power is out of range.

### from_integer

**R call:** `padic_from_integer(p, n, prec)`

**In plain words:** Turns a whole number into a p-adic number. Use it to enter your data.

**Inputs:** `p`: a prime. `n`: a whole number (128 bits). `prec`: how many base-`p` digits to keep, at least 1, and `p^prec` at most 2^62.

**Result:** A p-adic number. The number 0 gives a zero with the stated precision.

**It fails when:** `p` is not prime, `prec` is 0, or `p^prec` is more than 2^62.

### from_rational

**R call:** `padic_from_rational(p, num, den, prec)`

**In plain words:** Turns a fraction into a p-adic number. Use it when your data is a fraction such as 3/7.

**Inputs:** `p`: a prime. `num` and `den`: whole numbers, the top and bottom. `den` may not be 0. `prec`: digits to keep, at least 1, `p^prec` at most 2^62.

**Result:** A p-adic number.

**It fails when:** `p` is not prime, `den` is 0, `prec` is 0, or `p^prec` is more than 2^62.

### digits

**R call:** `padic_digits(x)`

**In plain words:** Writes the digits of a p-adic number into your list, lowest digit first.

**Inputs:** `x`: a p-adic number. `out`: a list with room for at least `x.precision()` digits (at most 62).

**Result:** The count of digits written. A zero writes none.

**It fails when:** `out` is too short.

### from_digits

**R call:** `padic_from_digits(p, val, digits)`

**In plain words:** Builds a p-adic number from its digits, lowest digit first.

**Inputs:** `p`: a prime. `val`: the power of `p` of the first digit, from -2^30 to 2^30. `digits`: a list of 1 or more digits, each below `p`, with `p^length` at most 2^62.

**Result:** A p-adic number.

**It fails when:** `p` is not prime, `val` is out of range, `digits` is empty, a digit is `p` or more, or there are too many digits. It also fails when the final power is out of range.

### to_rational

**R call:** `padic_to_rational(x)`

**In plain words:** Finds the small fraction that a p-adic number stands for. Use it to get a readable answer back.

**Inputs:** `x`: a p-adic number with enough digits to hold the fraction.

**Result:** A pair `(top, bottom)` with the bottom above 0.

**It fails when:** No small enough fraction fits the digits, or the numbers do not fit 128 bits.

### morita_gamma

**R call:** `padic_morita_gamma(x)`

**In plain words:** Gives Morita's p-adic gamma function, a smooth stand-in for the factorial on p-adic numbers. It is not the usual gamma function.

**Inputs:** `x`: a p-adic number with a prime up to 2^20, a valuation of 0 or more, and an absolute precision of at least 1.

**Result:** A unit (valuation 0). Its precision is capped near 2^20 residues.

**It fails when:** The prime is above 2^20, the valuation is negative, or the absolute precision is below 1.

### hensel_lift

**R call:** `padic_hensel_lift(p, coeffs, a0, prec)`

**In plain words:** Improves one known root modulo `p` to many digits. Use it when the root is simple (the polynomial is not flat there).

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers. `a0`: the known root, below `p`. `prec`: digits, at least 1, `p^prec` at most 2^62.

**Result:** A p-adic number with absolute precision `prec`.

**It fails when:** `p` is not prime, `coeffs` has a bad length, `a0` is `p` or more, `prec` is out of range, or `a0` is not a simple root.

### roots_mod_p

**R call:** `padic_roots_mod_p(p, coeffs)`

**In plain words:** Finds every whole number from 0 to `p - 1` that makes the polynomial divisible by `p`. These are the starting points for exact roots.

**Inputs:** `p`: a prime up to 2^20. `coeffs`: 1 to 33 whole numbers (64 bits). `out`: room for at least `coeffs.len() - 1` roots.

**Result:** The count of roots, listed once each in rising order.

**It fails when:** `p` is out of range, `coeffs` is empty or too long, `out` is too short, or every coefficient is divisible by `p`.

### simple_roots

**R call:** `padic_simple_roots(p, coeffs, prec)`

**In plain words:** Finds every simple root in the p-adic whole numbers, with many digits.

**Inputs:** `p`: a prime up to 2^20. `coeffs`: 1 to 33 whole numbers. `prec`: digits, at least 1, `p^prec` at most 2^62. `out`: room for `coeffs.len() - 1` roots.

**Result:** The count of roots, in order modulo `p`. Double roots are skipped.

**It fails when:** An input is out of range, or every coefficient is divisible by `p`.

### exp

**R call:** `padic_exp(x)`

**In plain words:** Gives the p-adic exponential of a number that is small enough to converge.

**Inputs:** `x`: a p-adic number with valuation at least 1 (at least 2 for prime 2). A zero needs the same bound.

**Result:** A unit. Its precision is the smaller of the input precision and the most that fits in 2^62.

**It fails when:** `x` is outside the range where the series converges.

### log

**R call:** `padic_log(x)`

**In plain words:** Gives the p-adic logarithm of a number. Use it to turn products into sums.

**Inputs:** `x`: a p-adic number that is not zero.

**Result:** A p-adic number known to the relative precision of `x`.

**It fails when:** `x` is a zero.

### is_square

**R call:** `padic_is_square(x)`

**In plain words:** Tells you whether a p-adic number has a square root. Use it when you do not need the root itself.

**Inputs:** `x`: a p-adic number. For prime 2, it needs at least 3 good digits.

**Result:** `true` or `false`. A zero gives `true`.

**It fails when:** Prime 2 with an even valuation and fewer than 3 good digits.

### sqrt

**R call:** `padic_sqrt(x)`

**In plain words:** Finds a square root of a p-adic number, if one exists.

**Inputs:** `x`: a p-adic number. For prime 2, it needs at least 3 good digits.

**Result:** A root. For odd primes it keeps the precision. For prime 2 it loses one digit.

**It fails when:** `x` has an odd valuation, its unit is not a square, or (prime 2) it has fewer than 3 good digits.

### teichmuller

**R call:** `padic_teichmuller(p, a, prec)`

**In plain words:** Gives the "cleanest" p-adic number that has the same last digit as `a`. Use it when you need a root of 1 that matches a residue.

**Inputs:** `p`: a prime. `a`: a whole number from 0 to `p - 1`. `prec`: digits to keep, at least 1, `p^prec` at most 2^62.

**Result:** A p-adic number. Input 0 gives a zero.

**It fails when:** `p` is not prime, `a` is `p` or more, `prec` is 0, or `p^prec` is more than 2^62.

### binomial_valuation

**R call:** `padic_binomial_valuation(p, n, k)`

**In plain words:** Tells you how many times your prime divides "n choose k", the number of ways to pick `k` items from `n`.

**Inputs:** `p`: a prime. `n` and `k`: whole numbers with `k` not larger than `n`.

**Result:** A count of factors, 0 or more.

**It fails when:** `p` is not prime, or `k` is larger than `n`.

### factorial_valuation

**R call:** `padic_factorial_valuation(p, n)`

**In plain words:** Tells you how many times your prime divides `n!` (1 x 2 x ... x n). You get the answer without building the huge product.

**Inputs:** `p`: a prime. `n`: a whole number from 0 up to 2^64 - 1.

**Result:** A count of factors, 0 or more.

**It fails when:** `p` is not prime.

### padic_abs

**R call:** `padic_abs(p, num, den)`

**In plain words:** Tells you how "big" a fraction is when you look at it through your prime. A number with many factors of `p` counts as small.

**Inputs:** `p`: a prime. `num` and `den`: whole numbers, the top and bottom of the fraction. `den` may not be 0.

**Result:** An exact fraction `(top, bottom)`. Zero gives `(0, 1)`.

**It fails when:** `p` is not prime, `den` is 0, or the answer does not fit in 128 bits.

### rational_valuation

**R call:** `padic_rational_valuation(p, num, den)`

**In plain words:** Tells you how many times your prime divides a fraction. A negative answer means the prime divides the bottom part more often.

**Inputs:** `p`: a prime. `num` and `den`: whole numbers, the top and the bottom of the fraction. Neither may be 0.

**Result:** A whole number, positive, zero or negative.

**It fails when:** `p` is not prime, `den` is 0, or `num` is 0.

### valuation

**R call:** `padic_valuation(p, n)`

**In plain words:** Reads the power of `p` that stands in front of the digits. For a zero it gives the power of the error term.

**Inputs:** None (called on a value).

**Result:** A whole number.

**It fails when:** It never fails.

Not in this language: mahler_coefficients, mahler_values, binomial_padic, factorial_padic, factorial_unit, hensel_lift_general, newton_polygon, root_valuations, roots_in_zp, is_nth_power, nth_root, nth_root_count, principal_root, principal_unit, unit_power, form_discriminant, hasse_invariant, hilbert_symbol, is_isotropic, square_class

Also in the package: `padic_version()` gives the version of the C library. `padic_error_kind(code)` and `padic_error_kind_name(code)` read an error code.

## Release notes

Newest first.

### 0.1.1

- The first release of the R package.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-padic/issues). The source is in the [r folder](https://github.com/ricemath/ricemath-padic/tree/main/r).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
