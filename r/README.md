# ricemathpadic

**Languages:** [Rust](https://github.com/ricemath/ricemath-padic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-padic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-padic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-padic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-padic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-padic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-padic/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-padic/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-padic/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-padic/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-padic/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-padic/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-padic/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-padic/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#vb)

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


### mahler_coefficients

**R call:** `padic_mahler_coefficients(...)`, for example `padic_mahler_coefficients(list(c("2","0","4093","12"), c("2","0","4095","12")))`

**In plain words:** Turns a list of sample values `f(0), f(1), ...` into the Mahler coefficients, which describe a function on whole numbers.

**Inputs:** `values`: 1 to 64 p-adic numbers with one prime.

**Result:** A list of p-adic values, as long as the input.

**It fails when:** `values` is empty, longer than 64, or mixes primes or a step overflows the power range.

**Units:** None. Precisions and valuations count p-adic digits; a value is a character vector `c(p, val, unit, prec)`; a list of values is a list of such vectors; a number above 2^53 is decimal text.

**Errors:** an invalid input stops with an R error that starts with `invalid_input` or `no_value`, as the C library says; it never ends the R session.

Example:

```r
padic_mahler_coefficients(list(c("2","0","4093","12"), c("2","0","4095","12")))
```

Output:

```
[[1]]
[1] "2"    "0"    "4093" "12"  

[[2]]
[1] "2"  "1"  "1"  "11"
```

### mahler_values

**R call:** `padic_mahler_values(...)`, for example `padic_mahler_values(list(c("2","3","1","12"), c("2","0","7","12")))`

**In plain words:** Does the reverse of `mahler_coefficients`: it turns the coefficients back into the sample values.

**Inputs:** `coefficients`: 1 to 64 p-adic numbers with one prime.

**Result:** A list of p-adic values, as long as the input.

**It fails when:** `coefficients` is empty, longer than 64, or mixes primes or a step overflows.

**Units:** None. Precisions and valuations count p-adic digits; a value is a character vector `c(p, val, unit, prec)`; a list of values is a list of such vectors; a number above 2^53 is decimal text.

**Errors:** an invalid input stops with an R error that starts with `invalid_input` or `no_value`, as the C library says; it never ends the R session.

Example:

```r
padic_mahler_values(list(c("2","3","1","12"), c("2","0","7","12")))
```

Output:

```
[[1]]
[1] "2"  "3"  "1"  "12"

[[2]]
[1] "2"  "0"  "15" "12"
```

### factorial_unit

**R call:** `padic_factorial_unit(...)`, for example `padic_factorial_unit(7, 20, 4)`

**In plain words:** Gives `n!` with all factors of `p` removed. Use it when only the part that `p` does not divide matters.

**Inputs:** `p`: a prime up to 2^20. `n`: a whole number up to 2^64 - 1. `prec`: digits, at least 1, with `p^prec` at most 2^20.

**Result:** A p-adic number with valuation 0 and precision `prec`.

**It fails when:** `p` is not prime or is above 2^20, or `prec` is out of range.

**Units:** None. Precisions and valuations count p-adic digits; a value is a character vector `c(p, val, unit, prec)`; a list of values is a list of such vectors; a number above 2^53 is decimal text.

**Errors:** an invalid input stops with an R error that starts with `invalid_input` or `no_value`, as the C library says; it never ends the R session.

Example:

```r
padic_factorial_unit(7, 20, 4)
```

Output:

```
[1] "7"    "0"    "1776" "4"   
```

### factorial_padic

**R call:** `padic_factorial_padic(...)`, for example `padic_factorial_padic(7, 20, 4)`

**In plain words:** Gives `n!` as a p-adic number, with both the power of `p` and the digits.

**Inputs:** `p`: a prime up to 2^20. `n`: a whole number. `prec`: digits, at least 1, with `p^prec` at most 2^20.

**Result:** A p-adic number with precision `prec`.

**It fails when:** `p` or `prec` is out of range, or the power of `p` in `n!` is above 2^30.

**Units:** None. Precisions and valuations count p-adic digits; a value is a character vector `c(p, val, unit, prec)`; a list of values is a list of such vectors; a number above 2^53 is decimal text.

**Errors:** an invalid input stops with an R error that starts with `invalid_input` or `no_value`, as the C library says; it never ends the R session.

Example:

```r
padic_factorial_padic(7, 20, 4)
```

Output:

```
[1] "7"    "2"    "1776" "4"   
```

### binomial_padic

**R call:** `padic_binomial_padic(...)`, for example `padic_binomial_padic(5, 30, 7, 4)`

**In plain words:** Gives "n choose k" as a p-adic number.

**Inputs:** `p`: a prime up to 2^20. `n` and `k`: whole numbers with `k` not above `n`. `prec`: digits, at least 1, with `p^prec` at most 2^20.

**Result:** A p-adic number with precision `prec`.

**It fails when:** `p` or `prec` is out of range, `k` is above `n`, or the power of `p` is above 2^30.

**Units:** None. Precisions and valuations count p-adic digits; a value is a character vector `c(p, val, unit, prec)`; a list of values is a list of such vectors; a number above 2^53 is decimal text.

**Errors:** an invalid input stops with an R error that starts with `invalid_input` or `no_value`, as the C library says; it never ends the R session.

Example:

```r
padic_binomial_padic(5, 30, 7, 4)
```

Output:

```
[1] "5"   "2"   "182" "4"  
```

### hensel_lift_general

**R call:** `padic_hensel_lift_general(...)`, for example `padic_hensel_lift_general(2, c(45, -41, -5, 1), 1, 1, 1)`

**In plain words:** Improves a root even when the polynomial is flat at the starting point, if the start is close enough.

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers. `a0`: a start below `p^k`. `k`: the digits of `a0`, with `p^k` at most 2^62. `prec`: digits, at least 1.

**Result:** A p-adic number with absolute precision `prec`.

**It fails when:** An input is out of range, the derivative is 0, the start is not close enough to a root, or the work modulus is above 2^62.

**Units:** None. Precisions and valuations count p-adic digits; a value is a character vector `c(p, val, unit, prec)`; a list of values is a list of such vectors; a number above 2^53 is decimal text.

**Errors:** an invalid input stops with an R error that starts with `invalid_input` or `no_value`, as the C library says; it never ends the R session.

Example:

```r
padic_hensel_lift_general(2, c(45, -41, -5, 1), 1, 1, 1)
```

Output:

```
[1] "2" "0" "1" "1"
```

### newton_polygon

**R call:** `padic_newton_polygon(...)`, for example `padic_newton_polygon(2, c(102, -820, -426))`

**In plain words:** Draws the "Newton polygon" of a polynomial: a lower outline that shows how big the roots are.

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers, not all 0.

**Result:** A list with two number vectors, `degree` and `valuation`: one pair for each corner point.

**It fails when:** `p` is not prime, or `coeffs` is empty, too long or all zero.

**Units:** None. Precisions and valuations count p-adic digits; a value is a character vector `c(p, val, unit, prec)`; a list of values is a list of such vectors; a number above 2^53 is decimal text.

**Errors:** an invalid input stops with an R error that starts with `invalid_input` or `no_value`, as the C library says; it never ends the R session.

Example:

```r
padic_newton_polygon(2, c(102, -820, -426))
```

Output:

```
$degree
[1] 0 2

$valuation
[1] 1 1
```

### root_valuations

**R call:** `padic_root_valuations(...)`, for example `padic_root_valuations(2, c(102, -820, -426))`

**In plain words:** Tells you the sizes of the roots of a polynomial without finding them.

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers, not all 0.

**Result:** A list with three number vectors, `numerator`, `denominator` and `multiplicity`: a size as a fraction and how many roots have it.

**It fails when:** `p` is not prime, or `coeffs` is empty, too long or all zero.

**Units:** None. Precisions and valuations count p-adic digits; a value is a character vector `c(p, val, unit, prec)`; a list of values is a list of such vectors; a number above 2^53 is decimal text.

**Errors:** an invalid input stops with an R error that starts with `invalid_input` or `no_value`, as the C library says; it never ends the R session.

Example:

```r
padic_root_valuations(2, c(102, -820, -426))
```

Output:

```
$numerator
[1] 0

$denominator
[1] 1

$multiplicity
[1] 2
```

### roots_in_zp

**R call:** `padic_roots_in_zp(...)`, for example `padic_roots_in_zp(2, c(0, -1, 1), 2)`

**In plain words:** Finds every root in the p-adic whole numbers, even double roots.

**Inputs:** `p`: a prime up to 2^20. `coeffs`: 1 to 33 whole numbers, degree at most 32. `prec`: digits, at least 1.

**Result:** A list of p-adic values, one for each root.

**It fails when:** An input is out of range, every coefficient is divisible by `p`, a repeated root cannot be resolved, or the work modulus is above 2^62.

**Units:** None. Precisions and valuations count p-adic digits; a value is a character vector `c(p, val, unit, prec)`; a list of values is a list of such vectors; a number above 2^53 is decimal text.

**Errors:** an invalid input stops with an R error that starts with `invalid_input` or `no_value`, as the C library says; it never ends the R session.

Example:

```r
padic_roots_in_zp(2, c(0, -1, 1), 2)
```

Output:

```
[[1]]
[1] "2" "2" "0" "0"

[[2]]
[1] "2" "0" "1" "2"
```

### hilbert_symbol

**R call:** `padic_hilbert_symbol(...)`, for example `padic_hilbert_symbol(c("2","0","5","4"), c("2","1","1","4"))`

**In plain words:** Gives the Hilbert symbol of two numbers: `1` if `a x^2 + b y^2 = 1` can be solved, `-1` if not.

**Inputs:** `a` and `b`: nonzero p-adic numbers with the same prime. For prime 2, each needs at least 3 good digits.

**Result:** `1` or `-1`.

**It fails when:** The primes differ, a number is zero, or prime 2 has too few digits.

**Units:** None. Precisions and valuations count p-adic digits; a value is a character vector `c(p, val, unit, prec)`; a list of values is a list of such vectors; a number above 2^53 is decimal text.

**Errors:** an invalid input stops with an R error that starts with `invalid_input` or `no_value`, as the C library says; it never ends the R session.

Example:

```r
padic_hilbert_symbol(c("2","0","5","4"), c("2","1","1","4"))
```

Output:

```
[1] -1
```

### square_class

**R call:** `padic_square_class(...)`, for example `padic_square_class(c("2","0","5","3"))`

**In plain words:** Sorts a number into its "square class": two numbers share a class when one is the other times a square.

**Inputs:** `x`: a nonzero p-adic number. For prime 2, it needs at least 3 good digits.

**Result:** A small whole number that stands for the class, as decimal text.

**It fails when:** `x` is a zero, or prime 2 has too few digits.

**Units:** None. Precisions and valuations count p-adic digits; a value is a character vector `c(p, val, unit, prec)`; a list of values is a list of such vectors; a number above 2^53 is decimal text.

**Errors:** an invalid input stops with an R error that starts with `invalid_input` or `no_value`, as the C library says; it never ends the R session.

Example:

```r
padic_square_class(c("2","0","5","3"))
```

Output:

```
[1] "5"
```

### form_discriminant

**R call:** `padic_form_discriminant(...)`, for example `padic_form_discriminant(list(c("2","0","1","8"), c("2","1","255","8")))`

**In plain words:** Gives the square class of the product of the numbers on the diagonal of a quadratic form.

**Inputs:** `diag`: 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits.

**Result:** A small whole number (the class), as decimal text.

**It fails when:** `diag` is empty, too long or mixes primes; an entry is zero or has too few digits; or the product is out of range.

**Units:** None. Precisions and valuations count p-adic digits; a value is a character vector `c(p, val, unit, prec)`; a list of values is a list of such vectors; a number above 2^53 is decimal text.

**Errors:** an invalid input stops with an R error that starts with `invalid_input` or `no_value`, as the C library says; it never ends the R session.

Example:

```r
padic_form_discriminant(list(c("2","0","1","8"), c("2","1","255","8")))
```

Output:

```
[1] "-2"
```

### hasse_invariant

**R call:** `padic_hasse_invariant(...)`, for example `padic_hasse_invariant(list(c("2","0","1","8"), c("2","1","255","8")))`

**In plain words:** Gives a sign that, with the discriminant, tells quadratic forms apart.

**Inputs:** `diag`: 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits.

**Result:** `1` or `-1`.

**It fails when:** `diag` is empty, too long or mixes primes, or an entry is zero or has too few digits.

**Units:** None. Precisions and valuations count p-adic digits; a value is a character vector `c(p, val, unit, prec)`; a list of values is a list of such vectors; a number above 2^53 is decimal text.

**Errors:** an invalid input stops with an R error that starts with `invalid_input` or `no_value`, as the C library says; it never ends the R session.

Example:

```r
padic_hasse_invariant(list(c("2","0","1","8"), c("2","1","255","8")))
```

Output:

```
[1] 1
```

### is_isotropic

**R call:** `padic_is_isotropic(...)`, for example `padic_is_isotropic(list(c("2","0","1","8"), c("2","1","255","8")))`

**In plain words:** Tells you whether a quadratic form can be zero for some input that is not all zeros.

**Inputs:** `diag`: 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits.

**Result:** `TRUE` or `FALSE`.

**It fails when:** `diag` is empty, too long or mixes primes, an entry is zero or has too few digits, or the determinant is out of range.

**Units:** None. Precisions and valuations count p-adic digits; a value is a character vector `c(p, val, unit, prec)`; a list of values is a list of such vectors; a number above 2^53 is decimal text.

**Errors:** an invalid input stops with an R error that starts with `invalid_input` or `no_value`, as the C library says; it never ends the R session.

Example:

```r
padic_is_isotropic(list(c("2","0","1","8"), c("2","1","255","8")))
```

Output:

```
[1] FALSE
```

### principal_unit

**R call:** `padic_principal_unit(...)`, for example `padic_principal_unit(c("2","-3","3","12"))`

**In plain words:** Strips the power of `p` and the root-of-1 factor from a number, and leaves the part that is close to 1.

**Inputs:** `x`: a p-adic number that is not zero.

**Result:** A number that is 1 modulo `p` (modulo 4 for prime 2).

**It fails when:** `x` is a zero.

**Units:** None. Precisions and valuations count p-adic digits; a value is a character vector `c(p, val, unit, prec)`; a list of values is a list of such vectors; a number above 2^53 is decimal text.

**Errors:** an invalid input stops with an R error that starts with `invalid_input` or `no_value`, as the C library says; it never ends the R session.

Example:

```r
padic_principal_unit(c("2","-3","3","12"))
```

Output:

```
[1] "2"    "0"    "4093" "12"  
```

### unit_power

**R call:** `padic_unit_power(...)`, for example `padic_unit_power(c("2","0","5","12"), c("2","0","3","2"))`

**In plain words:** Raises a number that is close to 1 to a p-adic power, not just a whole power.

**Inputs:** `x`: a unit that is 1 modulo `p` (modulo 4 for prime 2). `a`: a p-adic number with the same prime and valuation 0 or more.

**Result:** A p-adic number.

**It fails when:** `x` is not close to 1, `a` has a negative valuation, or the primes differ.

**Units:** None. Precisions and valuations count p-adic digits; a value is a character vector `c(p, val, unit, prec)`; a list of values is a list of such vectors; a number above 2^53 is decimal text.

**Errors:** an invalid input stops with an R error that starts with `invalid_input` or `no_value`, as the C library says; it never ends the R session.

Example:

```r
padic_unit_power(c("2","0","5","12"), c("2","0","3","2"))
```

Output:

```
[1] "2"  "0"  "13" "4" 
```

### principal_root

**R call:** `padic_principal_root(...)`, for example `padic_principal_root(c("2","0","5","12"), 3)`

**In plain words:** Finds the n-th root of a number that is close to 1.

**Inputs:** `x`: a unit that is 1 modulo `p` (modulo 4 for prime 2). `n`: a whole number from 1 up, not divisible by `p`.

**Result:** The one root that is also close to 1.

**It fails when:** `x` is a zero or not close to 1, or `n` is 0 or divisible by `p`.

**Units:** None. Precisions and valuations count p-adic digits; a value is a character vector `c(p, val, unit, prec)`; a list of values is a list of such vectors; a number above 2^53 is decimal text.

**Errors:** an invalid input stops with an R error that starts with `invalid_input` or `no_value`, as the C library says; it never ends the R session.

Example:

```r
padic_principal_root(c("2","0","5","12"), 3)
```

Output:

```
[1] "2"    "0"    "3677" "12"  
```

### nth_root_count

**R call:** `padic_nth_root_count(...)`, for example `padic_nth_root_count(3, 1)`

**In plain words:** Counts how many n-th roots of 1 exist in the p-adic numbers.

**Inputs:** `p`: a prime up to 2^20. `n`: a whole number from 1 up, not divisible by `p`.

**Result:** A count, as decimal text. It is the greatest common divisor of `n` and `p - 1` (1 for prime 2).

**It fails when:** `p` is not prime or is above 2^20, or `n` is 0 or divisible by `p`.

**Units:** None. Precisions and valuations count p-adic digits; a value is a character vector `c(p, val, unit, prec)`; a list of values is a list of such vectors; a number above 2^53 is decimal text.

**Errors:** an invalid input stops with an R error that starts with `invalid_input` or `no_value`, as the C library says; it never ends the R session.

Example:

```r
padic_nth_root_count(3, 1)
```

Output:

```
[1] "1"
```

### is_nth_power

**R call:** `padic_is_nth_power(...)`, for example `padic_is_nth_power(c("3","0","2","4"), 2)`

**In plain words:** Tells you whether a number is an n-th power.

**Inputs:** `x`: a p-adic number that is not zero. The prime is at most 2^20. `n`: a whole number from 1 up, not divisible by the prime.

**Result:** `TRUE` or `FALSE`.

**It fails when:** `x` is a zero, the prime is above 2^20, or `n` is 0 or divisible by the prime.

**Units:** None. Precisions and valuations count p-adic digits; a value is a character vector `c(p, val, unit, prec)`; a list of values is a list of such vectors; a number above 2^53 is decimal text.

**Errors:** an invalid input stops with an R error that starts with `invalid_input` or `no_value`, as the C library says; it never ends the R session.

Example:

```r
padic_is_nth_power(c("3","0","2","4"), 2)
```

Output:

```
[1] FALSE
```

### nth_root

**R call:** `padic_nth_root(...)`, for example `padic_nth_root(c("2","-3","1","4"), 3)`

**In plain words:** Finds an n-th root of a number, when one exists.

**Inputs:** `x`: a p-adic number that is not zero, with a valuation that `n` divides. The prime is at most 2^20. `n`: a whole number from 1 up, not divisible by the prime.

**Result:** A root with the relative precision of `x`.

**It fails when:** `x` is a zero or not an n-th power, the prime is above 2^20, or `n` is 0 or divisible by the prime.

**Units:** None. Precisions and valuations count p-adic digits; a value is a character vector `c(p, val, unit, prec)`; a list of values is a list of such vectors; a number above 2^53 is decimal text.

**Errors:** an invalid input stops with an R error that starts with `invalid_input` or `no_value`, as the C library says; it never ends the R session.

Example:

```r
padic_nth_root(c("2","-3","1","4"), 3)
```

Output:

```
[1] "2"  "-1" "1"  "4" 
```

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
