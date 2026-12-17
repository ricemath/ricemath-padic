# ricemath-padic for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-padic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-padic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-padic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-padic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-padic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-padic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-padic/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-padic/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-padic/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-padic/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-padic/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-padic/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#vb)

This library does exact arithmetic with p-adic numbers. You pick a prime `p`, turn whole numbers or
fractions into p-adic numbers, and then add, multiply, take roots, logarithms and more. Each answer
states how many digits of it are correct.

The Fortran module `ricemath_padic` calls the C library of the same project.

The source is in the folder [fortran/](https://github.com/ricemath/ricemath-padic/tree/main/fortran).

## Install

You need `gfortran`, the Fortran package manager `fpm`, and Rust with `cargo` to build the C library.

1. Get the source and build the C library:

```sh
git clone https://github.com/ricemath/ricemath-padic
cd ricemath-padic
cargo build --release -p ricemath-padic-capi
```

2. Run the example:

```sh
cd fortran
export LD_LIBRARY_PATH="$PWD/../target/release"
fpm run --example demo --link-flag "-L$PWD/../target/release"
```

To use the module in your own `fpm` project, add this to your `fpm.toml`, with the path of your copy.
Then give `fpm` the same `--link-flag` and set `LD_LIBRARY_PATH` as above.

```toml
[dependencies]
ricemath_padic = { path = "../ricemath-padic/fortran" }
```

## Example

```fortran
program demo
  use, intrinsic :: iso_c_binding
  use ricemath_padic
  implicit none
  type(rm_padic_value) :: third, sixth, total, zero, out
  type(rm_padic_int128) :: top, bottom
  type(rm_padic_error_detail) :: detail
  integer(c_int32_t) :: code

  ! 1/3 and 1/6 as 7-adic numbers with 8 digits.
  code = rm_padic_from_rational(7_c_int64_t, rm_padic_int128_from_i64(1_c_int64_t), &
                                rm_padic_int128_from_i64(3_c_int64_t), 8, third)
  if (code /= RM_PADIC_OK) error stop 'from_rational failed'
  code = rm_padic_from_rational(7_c_int64_t, rm_padic_int128_from_i64(1_c_int64_t), &
                                rm_padic_int128_from_i64(6_c_int64_t), 8, sixth)
  if (code /= RM_PADIC_OK) error stop 'from_rational failed'

  code = rm_padic_add(third, sixth, total)
  if (code /= RM_PADIC_OK) error stop 'add failed'
  print '(a,i0,a,i0,a,i0)', 'sum: valuation ', total%val, ', unit ', total%unit, ', digits ', total%prec

  code = rm_padic_to_rational(total, top, bottom)
  if (code /= RM_PADIC_OK) error stop 'to_rational failed'
  ! These two numbers are small, so the low half holds all of each one.
  print '(a,i0,a,i0)', 'as a fraction: ', top%lo, '/', bottom%lo

  ! Division by zero: the call returns a code and the program goes on.
  code = rm_padic_zero(7_c_int64_t, 8, zero)
  if (code /= RM_PADIC_OK) error stop 'zero failed'
  code = rm_padic_div(third, zero, out, detail)
  print '(3a)', 'divide by zero: ', rm_padic_string(rm_padic_error_kind_name(code)), &
    ' (' // rm_padic_text(detail%reason) // ')'
end program demo
```

Output:

```text
sum: valuation 0, unit 2882401, digits 8
as a fraction: 1/2
divide by zero: no_value (division by zero)
```

## How to read an error

Each call returns a number, the code. The code 0 (`RM_PADIC_OK`) means success. Any other code means
that the call gave no answer. Your output variables stay as they were, and your program goes on.

- `rm_padic_error_kind(code)` gives the kind: `RM_PADIC_INVALID_INPUT` (1), `RM_PADIC_NO_VALUE` (2),
  `RM_PADIC_NULL_POINTER` (3), `RM_PADIC_PANIC` (4) or `RM_PADIC_UNKNOWN_ERROR` (5).
- `rm_padic_string(rm_padic_error_kind_name(code))` gives the name of the kind.
- The last argument, `detail`, is optional. If you give it, `rm_padic_text(detail%field)` names the bad
  input and `rm_padic_text(detail%reason)` says what is wrong.

## Values and types

- A p-adic number is `type(rm_padic_value)` with the parts `p`, `unit`, `val` and `prec`. It means
  `p^val * unit`, correct up to a multiple of `p^(val + prec)`.
- A 128-bit whole number is `type(rm_padic_int128)`, in two halves `lo` and `hi`. Make one with
  `rm_padic_int128_from_i64(v)` or `rm_padic_int128_from_u64(v)`.
- Fortran has no unsigned integers. Where the C library has an unsigned number, you pass or get a
  signed integer of kind `c_int64_t` with the same bits. A value of 2^63 or more prints as negative.
- For a list, give the array and its length of kind `c_size_t`. For a list result, give an array, its
  room, and a `count` variable that gets the number of items written.

## Helpers

- `text = rm_padic_string(rm_padic_version())` gives the version of the library.

# Functions

Each function has the prefix `rm_padic_` in Fortran.

## Size of a number (valuation)

### valuation

`code = rm_padic_valuation(p, n, out, detail)`

**In plain words:** Tells you how many times your prime divides a whole number. Use it when you want to know how "p-heavy" a number is.

**Inputs:** `p`: a prime number, up to 2^64. `n`: a whole number, not zero (up to 128 bits).

**Result:** A count of factors, 0 or more.

### rational_valuation

`code = rm_padic_rational_valuation(p, num, den, out, detail)`

**In plain words:** Tells you how many times your prime divides a fraction. A negative answer means the prime divides the bottom part more often.

**Inputs:** `p`: a prime. `num` and `den`: whole numbers, the top and the bottom of the fraction. Neither may be 0.

**Result:** A whole number, positive, zero or negative.

### factorial_valuation

`code = rm_padic_factorial_valuation(p, n, out, detail)`

**In plain words:** Tells you how many times your prime divides `n!` (1 x 2 x ... x n). You get the answer without building the huge product.

**Inputs:** `p`: a prime. `n`: a whole number from 0 up to 2^64 - 1.

**Result:** A count of factors, 0 or more.

### binomial_valuation

`code = rm_padic_binomial_valuation(p, n, k, out, detail)`

**In plain words:** Tells you how many times your prime divides "n choose k", the number of ways to pick `k` items from `n`.

**Inputs:** `p`: a prime. `n` and `k`: whole numbers with `k` not larger than `n`.

**Result:** A count of factors, 0 or more.

### padic_abs

`code = rm_padic_padic_abs(p, num, den, out_num, out_den, detail)`

**In plain words:** Tells you how "big" a fraction is when you look at it through your prime. A number with many factors of `p` counts as small.

**Inputs:** `p`: a prime. `num` and `den`: whole numbers, the top and bottom of the fraction. `den` may not be 0.

**Result:** An exact fraction `(top, bottom)`. Zero gives `(0, 1)`.

## Making p-adic numbers

### from_integer

`code = rm_padic_from_integer(p, n, prec, out, detail)`

**In plain words:** Turns a whole number into a p-adic number. Use it to enter your data.

**Inputs:** `p`: a prime. `n`: a whole number (128 bits). `prec`: how many base-`p` digits to keep, at least 1, and `p^prec` at most 2^62.

**Result:** A p-adic number. The number 0 gives a zero with the stated precision.

### from_rational

`code = rm_padic_from_rational(p, num, den, prec, out, detail)`

**In plain words:** Turns a fraction into a p-adic number. Use it when your data is a fraction such as 3/7.

**Inputs:** `p`: a prime. `num` and `den`: whole numbers, the top and bottom. `den` may not be 0. `prec`: digits to keep, at least 1, `p^prec` at most 2^62.

**Result:** A p-adic number.

### teichmuller

`code = rm_padic_teichmuller(p, a, prec, out, detail)`

**In plain words:** Gives the "cleanest" p-adic number that has the same last digit as `a`. Use it when you need a root of 1 that matches a residue.

**Inputs:** `p`: a prime. `a`: a whole number from 0 to `p - 1`. `prec`: digits to keep, at least 1, `p^prec` at most 2^62.

**Result:** A p-adic number. Input 0 gives a zero.

### from_digits

`code = rm_padic_from_digits(p, val, digits, digits_len, out, detail)`

**In plain words:** Builds a p-adic number from its digits, lowest digit first.

**Inputs:** `p`: a prime. `val`: the power of `p` of the first digit, from -2^30 to 2^30. `digits`: a list of 1 or more digits, each below `p`, with `p^length` at most 2^62.

**Result:** A p-adic number.

## Doing arithmetic

### add

`code = rm_padic_add(a, b, out, detail)`

**In plain words:** Adds two p-adic numbers. The answer is only as exact as the less exact input.

**Inputs:** `a` and `b`: p-adic numbers with the same prime.

**Result:** The sum. It keeps the smaller absolute precision.

### sub

`code = rm_padic_sub(a, b, out, detail)`

**In plain words:** Subtracts one p-adic number from another. A zero answer means only that the two agree to their precision.

**Inputs:** `a` and `b`: p-adic numbers with the same prime.

**Result:** The difference. It keeps the smaller absolute precision.

### neg

`code = rm_padic_neg(x, out, detail)`

**In plain words:** Flips the sign of a p-adic number.

**Inputs:** `x`: a p-adic number.

**Result:** The negative of `x`, with the same precision.

### mul

`code = rm_padic_mul(a, b, out, detail)`

**In plain words:** Multiplies two p-adic numbers.

**Inputs:** `a` and `b`: p-adic numbers with the same prime.

**Result:** The product. It keeps the smaller relative precision (number of good digits).

### div

`code = rm_padic_div(a, b, out, detail)`

**In plain words:** Divides one p-adic number by another.

**Inputs:** `a` and `b`: p-adic numbers with the same prime. `b` may not be a zero.

**Result:** The quotient. It keeps the smaller relative precision.

### inverse

`code = rm_padic_inverse(x, out, detail)`

**In plain words:** Gives `1 / x`. Use it when you need to divide by `x` later.

**Inputs:** `x`: a p-adic number that is not zero.

**Result:** The inverse, with the same relative precision.

### pow

`code = rm_padic_pow(x, e, out, detail)`

**In plain words:** Raises a p-adic number to a whole power. A negative power divides.

**Inputs:** `x`: a p-adic number. `e`: a whole number (64 bits), positive, zero or negative.

**Result:** `x` to the power `e`, with the same relative precision.

## Digits and fractions

### digits

`code = rm_padic_digits(x, out, out_len, count, detail)`

**In plain words:** Writes the digits of a p-adic number into your list, lowest digit first.

**Inputs:** `x`: a p-adic number. `out`: a list with room for at least `x.precision()` digits (at most 62).

**Result:** The count of digits written. A zero writes none.

### to_rational

`code = rm_padic_to_rational(x, out_num, out_den, detail)`

**In plain words:** Finds the small fraction that a p-adic number stands for. Use it to get a readable answer back.

**Inputs:** `x`: a p-adic number with enough digits to hold the fraction.

**Result:** A pair `(top, bottom)` with the bottom above 0.

### mahler_coefficients

`code = rm_padic_mahler_coefficients(values, len, out, out_len, count, detail)`

**In plain words:** Turns a list of sample values `f(0), f(1), ...` into the Mahler coefficients, which describe a function on whole numbers.

**Inputs:** `values`: 1 to 64 p-adic numbers with one prime. `out`: a list at least as long.

**Result:** The count written (same as the input length).

### mahler_values

`code = rm_padic_mahler_values(values, len, out, out_len, count, detail)`

**In plain words:** Does the reverse of `mahler_coefficients`: it turns the coefficients back into the sample values.

**Inputs:** `coeffs`: 1 to 64 p-adic numbers with one prime. `out`: a list at least as long.

**Result:** The count written.

## Special functions

### morita_gamma

`code = rm_padic_morita_gamma(x, out, detail)`

**In plain words:** Gives Morita's p-adic gamma function, a smooth stand-in for the factorial on p-adic numbers. It is not the usual gamma function.

**Inputs:** `x`: a p-adic number with a prime up to 2^20, a valuation of 0 or more, and an absolute precision of at least 1.

**Result:** A unit (valuation 0). Its precision is capped near 2^20 residues.

### factorial_unit

`code = rm_padic_factorial_unit(p, n, prec, out, detail)`

**In plain words:** Gives `n!` with all factors of `p` removed. Use it when only the part that `p` does not divide matters.

**Inputs:** `p`: a prime up to 2^20. `n`: a whole number up to 2^64 - 1. `prec`: digits, at least 1, with `p^prec` at most 2^20.

**Result:** A p-adic number with valuation 0 and precision `prec`.

### factorial_padic

`code = rm_padic_factorial_padic(p, n, prec, out, detail)`

**In plain words:** Gives `n!` as a p-adic number, with both the power of `p` and the digits.

**Inputs:** `p`: a prime up to 2^20. `n`: a whole number. `prec`: digits, at least 1, with `p^prec` at most 2^20.

**Result:** A p-adic number with precision `prec`.

### binomial_padic

`code = rm_padic_binomial_padic(p, n, k, prec, out, detail)`

**In plain words:** Gives "n choose k" as a p-adic number.

**Inputs:** `p`: a prime up to 2^20. `n` and `k`: whole numbers with `k` not above `n`. `prec`: digits, at least 1, with `p^prec` at most 2^20.

**Result:** A p-adic number with precision `prec`.

## Polynomial roots

### roots_mod_p

`code = rm_padic_roots_mod_p(p, coeffs, coeffs_len, out, out_len, count, detail)`

**In plain words:** Finds every whole number from 0 to `p - 1` that makes the polynomial divisible by `p`. These are the starting points for exact roots.

**Inputs:** `p`: a prime up to 2^20. `coeffs`: 1 to 33 whole numbers (64 bits). `out`: room for at least `coeffs.len() - 1` roots.

**Result:** The count of roots, listed once each in rising order.

### hensel_lift

`code = rm_padic_hensel_lift(p, coeffs, coeffs_len, a0, prec, out, detail)`

**In plain words:** Improves one known root modulo `p` to many digits. Use it when the root is simple (the polynomial is not flat there).

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers. `a0`: the known root, below `p`. `prec`: digits, at least 1, `p^prec` at most 2^62.

**Result:** A p-adic number with absolute precision `prec`.

### hensel_lift_general

`code = rm_padic_hensel_lift_general(p, coeffs, coeffs_len, a0, k, prec, out, detail)`

**In plain words:** Improves a root even when the polynomial is flat at the starting point, if the start is close enough.

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers. `a0`: a start below `p^k`. `k`: the digits of `a0`, with `p^k` at most 2^62. `prec`: digits, at least 1.

**Result:** A p-adic number with absolute precision `prec`.

### simple_roots

`code = rm_padic_simple_roots(p, coeffs, coeffs_len, prec, out, out_len, count, detail)`

**In plain words:** Finds every simple root in the p-adic whole numbers, with many digits.

**Inputs:** `p`: a prime up to 2^20. `coeffs`: 1 to 33 whole numbers. `prec`: digits, at least 1, `p^prec` at most 2^62. `out`: room for `coeffs.len() - 1` roots.

**Result:** The count of roots, in order modulo `p`. Double roots are skipped.

### newton_polygon

`code = rm_padic_newton_polygon(p, coeffs, coeffs_len, out, out_len, count, detail)`

**In plain words:** Draws the "Newton polygon" of a polynomial: a lower outline that shows how big the roots are.

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers, not all 0. `out`: room for `coeffs.len()` corner points.

**Result:** The count of corner points written. Each is a pair (index, valuation).

### root_valuations

`code = rm_padic_root_valuations(p, coeffs, coeffs_len, out, out_len, count, detail)`

**In plain words:** Tells you the sizes of the roots of a polynomial without finding them.

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers, not all 0. `out`: room for `coeffs.len()` triples.

**Result:** The count of triples (top, bottom, count): a size as a fraction and how many roots have it.

### roots_in_zp

`code = rm_padic_roots_in_zp(p, coeffs, coeffs_len, prec, out, out_len, count, detail)`

**In plain words:** Finds every root in the p-adic whole numbers, even double roots.

**Inputs:** `p`: a prime up to 2^20. `coeffs`: 1 to 33 whole numbers, degree at most 32. `prec`: digits, at least 1. `out`: room for the degree many roots.

**Result:** The count of roots found.

## Square roots and quadratic forms

### sqrt

`code = rm_padic_sqrt(x, out, detail)`

**In plain words:** Finds a square root of a p-adic number, if one exists.

**Inputs:** `x`: a p-adic number. For prime 2, it needs at least 3 good digits.

**Result:** A root. For odd primes it keeps the precision. For prime 2 it loses one digit.

### is_square

`code = rm_padic_is_square(x, out, detail)`

**In plain words:** Tells you whether a p-adic number has a square root. Use it when you do not need the root itself.

**Inputs:** `x`: a p-adic number. For prime 2, it needs at least 3 good digits.

**Result:** `true` or `false`. A zero gives `true`.

### hilbert_symbol

`code = rm_padic_hilbert_symbol(a, b, out, detail)`

**In plain words:** Gives the Hilbert symbol of two numbers: `1` if `a x^2 + b y^2 = 1` can be solved, `-1` if not.

**Inputs:** `a` and `b`: nonzero p-adic numbers with the same prime. For prime 2, each needs at least 3 good digits.

**Result:** `1` or `-1`.

### square_class

`code = rm_padic_square_class(x, out, detail)`

**In plain words:** Sorts a number into its "square class": two numbers share a class when one is the other times a square.

**Inputs:** `x`: a nonzero p-adic number. For prime 2, it needs at least 3 good digits.

**Result:** A small whole number that stands for the class.

### form_discriminant

`code = rm_padic_form_discriminant(diag, diag_len, out, detail)`

**In plain words:** Gives the square class of the product of the numbers on the diagonal of a quadratic form.

**Inputs:** `diag`: 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits.

**Result:** A small whole number (the class).

### hasse_invariant

`code = rm_padic_hasse_invariant(diag, diag_len, out, detail)`

**In plain words:** Gives a sign that, with the discriminant, tells quadratic forms apart.

**Inputs:** `diag`: 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits.

**Result:** `1` or `-1`.

### is_isotropic

`code = rm_padic_is_isotropic(diag, diag_len, out, detail)`

**In plain words:** Tells you whether a quadratic form can be zero for some input that is not all zeros.

**Inputs:** `diag`: 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits.

**Result:** `true` or `false`.

## Logarithm, exponential and roots of order n

### log

`code = rm_padic_log(x, out, detail)`

**In plain words:** Gives the p-adic logarithm of a number. Use it to turn products into sums.

**Inputs:** `x`: a p-adic number that is not zero.

**Result:** A p-adic number known to the relative precision of `x`.

### exp

`code = rm_padic_exp(x, out, detail)`

**In plain words:** Gives the p-adic exponential of a number that is small enough to converge.

**Inputs:** `x`: a p-adic number with valuation at least 1 (at least 2 for prime 2). A zero needs the same bound.

**Result:** A unit. Its precision is the smaller of the input precision and the most that fits in 2^62.

### principal_unit

`code = rm_padic_principal_unit(x, out, detail)`

**In plain words:** Strips the power of `p` and the root-of-1 factor from a number, and leaves the part that is close to 1.

**Inputs:** `x`: a p-adic number that is not zero.

**Result:** A number that is 1 modulo `p` (modulo 4 for prime 2).

### unit_power

`code = rm_padic_unit_power(x, a, out, detail)`

**In plain words:** Raises a number that is close to 1 to a p-adic power, not just a whole power.

**Inputs:** `x`: a unit that is 1 modulo `p` (modulo 4 for prime 2). `a`: a p-adic number with the same prime and valuation 0 or more.

**Result:** A p-adic number.

### principal_root

`code = rm_padic_principal_root(x, n, out, detail)`

**In plain words:** Finds the n-th root of a number that is close to 1.

**Inputs:** `x`: a unit that is 1 modulo `p` (modulo 4 for prime 2). `n`: a whole number from 1 up, not divisible by `p`.

**Result:** The one root that is also close to 1.

### nth_root_count

`code = rm_padic_nth_root_count(p, n, out, detail)`

**In plain words:** Counts how many n-th roots of 1 exist in the p-adic numbers.

**Inputs:** `p`: a prime up to 2^20. `n`: a whole number from 1 up, not divisible by `p`.

**Result:** A count. It is the greatest common divisor of `n` and `p - 1` (1 for prime 2).

### is_nth_power

`code = rm_padic_is_nth_power(x, n, out, detail)`

**In plain words:** Tells you whether a number is an n-th power.

**Inputs:** `x`: a p-adic number that is not zero. The prime is at most 2^20. `n`: a whole number from 1 up, not divisible by the prime.

**Result:** `true` or `false`.

### nth_root

`code = rm_padic_nth_root(x, n, out, detail)`

**In plain words:** Finds an n-th root of a number, when one exists.

**Inputs:** `x`: a p-adic number that is not zero, with a valuation that `n` divides. The prime is at most 2^20. `n`: a whole number from 1 up, not divisible by the prime.

**Result:** A root with the relative precision of `x`.

## Methods of the `Padic` type

### new

`code = rm_padic_new(p, val, unit, prec, out, detail)`

**In plain words:** Builds a p-adic number when you already know its valuation, its unit and its precision.

**Inputs:** `p`: a prime. `val`: the power of `p`, from -2^30 to 2^30. `unit`: a whole number below `p^prec` that `p` does not divide (or 0 for a zero). `prec`: the digit count, `p^prec` at most 2^62.

**Result:** A p-adic number.

### zero

`code = rm_padic_zero(p, absolute_precision, out, detail)`

**In plain words:** Builds a zero that is known only up to a power of `p`, written `O(p^a)`.

**Inputs:** `p`: a prime. `absolute_precision`: a whole number from -2^30 to 2^30.

**Result:** A zero with that precision.

### prime

In Fortran this is not a call. Read `x%p`.

**In plain words:** Reads the prime of a p-adic number.

**Inputs:** None (called on a value).

**Result:** The prime `p`.

### valuation

`code = rm_padic_valuation(p, n, out, detail)`

**In plain words:** Reads the power of `p` that stands in front of the digits. For a zero it gives the power of the error term.

**Inputs:** None (called on a value).

**Result:** A whole number.

### unit

In Fortran this is not a call. Read `x%unit`.

**In plain words:** Reads the digits of the number as one whole number, with no factor of `p`.

**Inputs:** None (called on a value).

**Result:** A whole number, or 0 for a zero.

### precision

In Fortran this is not a call. Read `x%prec`.

**In plain words:** Tells you how many digits are known. It is 0 for a zero.

**Inputs:** None (called on a value).

**Result:** A count of digits.

### absolute_precision

In Fortran this is not a call. Read `x%val + x%prec`.

**In plain words:** Tells you the power of `p` at which the number stops being known.

**Inputs:** None (called on a value).

**Result:** A whole number: the valuation plus the precision.

### is_zero

In Fortran this is not a call. Read `x%unit == 0`.

**In plain words:** Tells you whether the number is a zero (only known to be small).

**Inputs:** None (called on a value).

**Result:** `true` or `false`.

## Status and helpers

### error_kind

`kind = rm_padic_error_kind(code)`

**Inputs:** `code`: a code from any call.

**Result:** The kind of the code, a number from 0 to 5.

### error_kind_name

`address = rm_padic_error_kind_name(code)`

**Inputs:** `code`: a code from any call.

**Result:** The address of the name of the kind. Read it with `rm_padic_string(address)`.

### version

`address = rm_padic_version()`

**Inputs:** none.

**Result:** The address of the version text. Read it with `rm_padic_string(address)`.

### int128_from_i64 and int128_from_u64

`n = rm_padic_int128_from_i64(v)`

**Inputs:** `v`: a whole number of kind `c_int64_t`. The `u64` form reads its bits as unsigned.

**Result:** The same number as a `type(rm_padic_int128)`.

### string and text

`s = rm_padic_string(address)` and `s = rm_padic_text(chars)`

**Inputs:** an address of C text, or a character array such as `detail%field`.

**Result:** A Fortran string.

## Release notes

- 0.1.1: first Fortran module.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
