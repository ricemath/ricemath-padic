# ricemath-padic for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-padic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-padic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-padic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-padic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-padic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-padic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-padic/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-padic/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-padic/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-padic/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-padic/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-padic/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-padic/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-padic/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-padic/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-padic/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-padic/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-padic/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-padic/blob/main/blood/README.md)

This library does exact arithmetic with p-adic numbers. You pick a prime `p`, turn whole numbers or fractions into p-adic numbers, and then add, multiply, take roots, logarithms and more. Each answer states how many digits of it are correct.

You call the C library of the same project with `CALL`. You need GnuCOBOL 3 or later (`cobc`).

The source is in the folder [cobol/](https://github.com/ricemath/ricemath-padic/tree/main/cobol).

## Install

1. Build the C library: `cargo build --release -p ricemath-padic-capi`. This makes `target/release/libricemath_padic_capi.a`.
2. Put the folder `cobol/copy` on your copybook path. It holds the copybooks `RMCODES`, `RMDETAIL`, `RMINT128`, `RMVALUE` and `RMVERTEX`.
3. Compile with static calls and link the library:

```
cobc -x -fixed -fstatic-call -I cobol/copy -o example example.cob \
  target/release/libricemath_padic_capi.a -lm -ldl -lpthread
```

## Example

This program divides 7 by 3 in the 5-adic numbers, and then divides by zero.

```cobol
      * Divides 7 by 3 in the 5-adic numbers, then divides by zero.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMVALUE REPLACING LEADING ==RMV-== BY ==X-==.
       COPY RMVALUE REPLACING LEADING ==RMV-== BY ==Y-==.
       COPY RMVALUE REPLACING LEADING ==RMV-== BY ==Z-==.
       COPY RMINT128.
       COPY RMDETAIL.
       01 RC           USAGE BINARY-LONG SIGNED.
       01 PRIME        USAGE UNSIGNED-LONG VALUE 5.
       01 PREC         USAGE BINARY-LONG UNSIGNED VALUE 6.
       01 SHOW-VAL     PIC -(9)9.
       01 SHOW-UNIT    PIC 9(20).
       01 SHOW-PREC    PIC 9(10).
       PROCEDURE DIVISION.
           MOVE 7 TO RMI-LO
           MOVE 0 TO RMI-HI
           CALL "rm_padic_from_integer" USING BY VALUE PRIME
               BY REFERENCE RMI-INT128 BY VALUE PREC
               BY REFERENCE X-VALUE RMD-DETAIL RETURNING RC
           MOVE 3 TO RMI-LO
           CALL "rm_padic_from_integer" USING BY VALUE PRIME
               BY REFERENCE RMI-INT128 BY VALUE PREC
               BY REFERENCE Y-VALUE RMD-DETAIL RETURNING RC
           CALL "rm_padic_div" USING BY REFERENCE X-VALUE Y-VALUE
               Z-VALUE RMD-DETAIL RETURNING RC
           DISPLAY "status " RC
           MOVE Z-VAL TO SHOW-VAL
           MOVE Z-UNIT TO SHOW-UNIT
           MOVE Z-PREC TO SHOW-PREC
           DISPLAY "7/3 in the 5-adic numbers: valuation " SHOW-VAL
               " unit " SHOW-UNIT " precision " SHOW-PREC
           MOVE 0 TO Y-UNIT
           MOVE 0 TO Y-PREC
           CALL "rm_padic_div" USING BY REFERENCE X-VALUE Y-VALUE
               Z-VALUE RMD-DETAIL RETURNING RC
           DISPLAY "dividing by zero: status " RC
           DISPLAY "reason: " RMD-REASON(1:40)
           STOP RUN.
```

Output:

```
status +0000000000
7/3 in the 5-adic numbers: valuation          0 unit 00000000000000010419 precision 0000000006
dividing by zero: status +0000000002
reason: division by zero
```

## How to read an error

Each call returns a number, the status, in `RETURNING`. The status 0 (`RM-PADIC-OK`) means success. Any other status means that the call gave no answer. Your output items stay as they were, and your program goes on.

- 1 (`RM-PADIC-INVALID-INPUT`): an input is wrong.
- 2 (`RM-PADIC-NO-VALUE`): the question has no answer.
- 3 (`RM-PADIC-NULL-POINTER`): a needed address was missing.
- 4 (`RM-PADIC-PANIC`) and 5 (`RM-PADIC-UNKNOWN-ERROR`): an internal fault.
- The last argument of a call is the detail record `RMD-DETAIL` from the copybook `RMDETAIL`. `RMD-FIELD` names the bad input and `RMD-REASON` says what is wrong.

## Values and types

- A p-adic number is `RMV-VALUE` (copybook `RMVALUE`) with the parts `P`, `UNIT`, `VAL` and `PREC`. It means `p^val * unit`, correct up to a multiple of `p^(val + prec)`.
- A 128-bit whole number is `RMI-INT128` (copybook `RMINT128`), in two halves `RMI-LO` and `RMI-HI`.
- Pass each integer with the width of the C type. Pass `double` as `COMP-2` and `float` as `COMP-1`.
- Pass a scalar `BY VALUE` where the C function takes it by value. Pass records and lists `BY REFERENCE`.
- The header has no function that takes a callback. Every function can be called with `CALL`.

# Functions

Each function is called as `CALL "rm_padic_<name>"`, with the inputs in the order of the C header.

### new

**In plain words:** Builds a checked normal-form value from its fields.

**Inputs:** `K-P` and `K-UNIT`: `UNSIGNED-LONG` (64 bits).
`K-VAL`: `BINARY-LONG SIGNED` (32 bits), from -2^30 to 2^30.
`K-PREC`: `BINARY-LONG UNSIGNED` (32 bits).
For a nonzero value, `K-PREC` is at least 1, `p^prec <= 2^62`,
and `0 < unit < p^prec` with unit not divisible by p.
For zero, unit and precision must both be 0; valuation is its absolute precision.

**Result:** `O-VALUE`, from `COPY RMVALUE REPLACING LEADING ==RMV-== BY ==O-==`.
`RMD-DETAIL` comes from `COPY RMDETAIL`; `RC` is `BINARY-LONG SIGNED`.

```cobol
           CALL "rm_padic_new" USING BY VALUE K-P K-VAL K-UNIT K-PREC
               BY REFERENCE O-VALUE RMD-DETAIL RETURNING RC
```

**It fails when:** The prime or any normal-form field is invalid.
The result record stays unchanged on failure.

**Method:** Validate the fields without changing their normal form.
The existing direct tests in `cobol/test/replay.cob` check valid input,
a composite prime, and an optional null detail pointer.

### version

**In plain words:** Gives the version of the linked C library.

**Inputs:** None. This call has no status or error detail argument.

**Result:** A pointer to a static, null-terminated C string. Declare
`VERSION-PTR USAGE POINTER` in working storage; use a linkage item based
at this address to read the text up to its first `X"00"`. Do not free it.

```cobol
           CALL "rm_padic_version" RETURNING VERSION-PTR
```

**It fails when:** It never fails.

**Method:** Return the library's static version text. The existing direct
test in `cobol/test/replay.cob` checks that the returned pointer is not null.

### add

**In plain words:** Adds two p-adic numbers. The answer is only as exact as the less exact input.

**Inputs:** `a` and `b`: p-adic numbers with the same prime.

**Result:** The sum. It keeps the smaller absolute precision.

**It fails when:** The primes differ, or the result power is out of range (beyond 2^30).

**Method:** Add the aligned digits and cut to the smaller precision.

### div

**In plain words:** Divides one p-adic number by another.

**Inputs:** `a` and `b`: p-adic numbers with the same prime. `b` may not be a zero.

**Result:** The quotient. It keeps the smaller relative precision.

**It fails when:** The primes differ, `b` is a zero, or the result power is out of range.

**Method:** Multiply `a` by the inverse of the unit of `b`.

### inverse

**In plain words:** Gives `1 / x`. Use it when you need to divide by `x` later.

**Inputs:** `x`: a p-adic number that is not zero.

**Result:** The inverse, with the same relative precision.

**It fails when:** `x` is a zero.

**Method:** Invert the unit modulo `p^precision` and negate the valuation.

### mul

**In plain words:** Multiplies two p-adic numbers.

**Inputs:** `a` and `b`: p-adic numbers with the same prime.

**Result:** The product. It keeps the smaller relative precision (number of good digits).

**It fails when:** The primes differ, or the result power is out of range.

**Method:** Multiply the units, add the valuations and cut to the smaller precision.

### neg

**In plain words:** Flips the sign of a p-adic number.

**Inputs:** `x`: a p-adic number.

**Result:** The negative of `x`, with the same precision.

**It fails when:** It never fails.

**Method:** Subtract the unit from `p^precision` and keep the valuation.

### pow

**In plain words:** Raises a p-adic number to a whole power. A negative power divides.

**Inputs:** `x`: a p-adic number. `e`: a whole number (64 bits), positive, zero or negative.

**Result:** `x` to the power `e`, with the same relative precision.

**It fails when:** `x` is a zero and `e` is 0 or less, or the result power is out of range.

**Method:** Repeated squaring modulo `p^precision`.

### sub

**In plain words:** Subtracts one p-adic number from another. A zero answer means only that the two agree to their precision.

**Inputs:** `a` and `b`: p-adic numbers with the same prime.

**Result:** The difference. It keeps the smaller absolute precision.

**It fails when:** The primes differ, or the result power is out of range.

**Method:** Add `a` and the negation of `b`.

### from_integer

**In plain words:** Turns a whole number into a p-adic number. Use it to enter your data.

**Inputs:** `p`: a prime. `n`: a whole number (128 bits). `prec`: how many base-`p` digits to keep, at least 1, and `p^prec` at most 2^62.

**Result:** A p-adic number. The number 0 gives a zero with the stated precision.

**It fails when:** `p` is not prime, `prec` is 0, or `p^prec` is more than 2^62.

**Method:** Reduce `n` modulo `p^prec` and store the digits.

### from_rational

**In plain words:** Turns a fraction into a p-adic number. Use it when your data is a fraction such as 3/7.

**Inputs:** `p`: a prime. `num` and `den`: whole numbers, the top and bottom. `den` may not be 0. `prec`: digits to keep, at least 1, `p^prec` at most 2^62.

**Result:** A p-adic number.

**It fails when:** `p` is not prime, `den` is 0, `prec` is 0, or `p^prec` is more than 2^62.

**Method:** Divide `num` by `den` using exact modular arithmetic.

### digits

**In plain words:** Writes the digits of a p-adic number into your list, lowest digit first.

**Inputs:** `x`: a p-adic number. `out`: a list with room for at least `x.precision()` digits (at most 62).

**Result:** The count of digits written. A zero writes none.

**It fails when:** `out` is too short.

**Method:** Read the unit in base `p`.

### from_digits

**In plain words:** Builds a p-adic number from its digits, lowest digit first.

**Inputs:** `p`: a prime. `val`: the power of `p` of the first digit, from -2^30 to 2^30. `digits`: a list of 1 or more digits, each below `p`, with `p^length` at most 2^62.

**Result:** A p-adic number.

**It fails when:** `p` is not prime, `val` is out of range, `digits` is empty, a digit is `p` or more, or there are too many digits. It also fails when the final power is out of range.

**Method:** Sum `digit[i] x p^i`, multiply by `p^val` and store the result in normal form.

### mahler_coefficients

**In plain words:** Turns a list of sample values `f(0), f(1), ...` into the Mahler coefficients, which describe a function on whole numbers.

**Inputs:** `values`: 1 to 64 p-adic numbers with one prime. `out`: a list at least as long.

**Result:** The count written (same as the input length).

**It fails when:** `values` is empty, longer than 64, or mixes primes; `out` is too short; or a step overflows the power range.

**Method:** Take repeated forward differences.

### mahler_values

**In plain words:** Does the reverse of `mahler_coefficients`: it turns the coefficients back into the sample values.

**Inputs:** `coeffs`: 1 to 64 p-adic numbers with one prime. `out`: a list at least as long.

**Result:** The count written.

**It fails when:** `coeffs` is empty, longer than 64, or mixes primes; `out` is too short; or a step overflows.

**Method:** Sum with binomial weights, in place.

### to_rational

**In plain words:** Finds the small fraction that a p-adic number stands for. Use it to get a readable answer back.

**Inputs:** `x`: a p-adic number with enough digits to hold the fraction.

**Result:** A pair `(top, bottom)` with the bottom above 0.

**It fails when:** No small enough fraction fits the digits, or the numbers do not fit 128 bits.

**Method:** Rational reconstruction: find the fraction whose parts are at most the square root of half the modulus.

### binomial_padic

**In plain words:** Gives "n choose k" as a p-adic number.

**Inputs:** `p`: a prime up to 2^20. `n` and `k`: whole numbers with `k` not above `n`. `prec`: digits, at least 1, with `p^prec` at most 2^20.

**Result:** A p-adic number with precision `prec`.

**It fails when:** `p` or `prec` is out of range, `k` is above `n`, or the power of `p` is above 2^30.

**Method:** Divide the factorial units and use the binomial valuation.

### factorial_padic

**In plain words:** Gives `n!` as a p-adic number, with both the power of `p` and the digits.

**Inputs:** `p`: a prime up to 2^20. `n`: a whole number. `prec`: digits, at least 1, with `p^prec` at most 2^20.

**Result:** A p-adic number with precision `prec`.

**It fails when:** `p` or `prec` is out of range, or the power of `p` in `n!` is above 2^30.

**Method:** Use Legendre's formula for the power and `factorial_unit` for the digits.

### factorial_unit

**In plain words:** Gives `n!` with all factors of `p` removed. Use it when only the part that `p` does not divide matters.

**Inputs:** `p`: a prime up to 2^20. `n`: a whole number up to 2^64 - 1. `prec`: digits, at least 1, with `p^prec` at most 2^20.

**Result:** A p-adic number with valuation 0 and precision `prec`.

**It fails when:** `p` is not prime or is above 2^20, or `prec` is out of range.

**Method:** Multiply complete blocks of residues modulo `p^prec` and recurse on `n/p`.

### morita_gamma

**In plain words:** Gives Morita's p-adic gamma function, a smooth stand-in for the factorial on p-adic numbers. It is not the usual gamma function.

**Inputs:** `x`: a p-adic number with a prime up to 2^20, a valuation of 0 or more, and an absolute precision of at least 1.

**Result:** A unit (valuation 0). Its precision is capped near 2^20 residues.

**It fails when:** The prime is above 2^20, the valuation is negative, or the absolute precision is below 1.

**Method:** Multiply the integers below `n` that `p` does not divide, with a sign, and extend by continuity.

### hensel_lift

**In plain words:** Improves one known root modulo `p` to many digits. Use it when the root is simple (the polynomial is not flat there).

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers. `a0`: the known root, below `p`. `prec`: digits, at least 1, `p^prec` at most 2^62.

**Result:** A p-adic number with absolute precision `prec`.

**It fails when:** `p` is not prime, `coeffs` has a bad length, `a0` is `p` or more, `prec` is out of range, or `a0` is not a simple root.

**Method:** Newton's method modulo `p^prec`.

### hensel_lift_general

**In plain words:** Improves a root even when the polynomial is flat at the starting point, if the start is close enough.

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers. `a0`: a start below `p^k`. `k`: the digits of `a0`, with `p^k` at most 2^62. `prec`: digits, at least 1.

**Result:** A p-adic number with absolute precision `prec`.

**It fails when:** An input is out of range, the derivative is 0, the start is not close enough to a root, or the work modulus is above 2^62.

**Method:** Newton's method after dividing out the power of `p` of the derivative.

### newton_polygon

**In plain words:** Draws the "Newton polygon" of a polynomial: a lower outline that shows how big the roots are.

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers, not all 0. `out`: room for `coeffs.len()` corner points.

**Result:** The count of corner points written. Each is a pair (index, valuation).

**It fails when:** `p` is not prime, `coeffs` is empty, too long or all zero, or `out` is too short.

**Method:** Take the lower convex hull of the points (index, valuation of the coefficient).

### root_valuations

**In plain words:** Tells you the sizes of the roots of a polynomial without finding them.

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers, not all 0. `out`: room for `coeffs.len()` triples.

**Result:** The count of triples (top, bottom, count): a size as a fraction and how many roots have it.

**It fails when:** `p` is not prime, `coeffs` is empty, too long or all zero, or `out` is too short.

**Method:** Read the slopes of the Newton polygon.

### roots_in_zp

**In plain words:** Finds every root in the p-adic whole numbers, even double roots.

**Inputs:** `p`: a prime up to 2^20. `coeffs`: 1 to 33 whole numbers, degree at most 32. `prec`: digits, at least 1. `out`: room for the degree many roots.

**Result:** The count of roots found.

**It fails when:** An input is out of range, every coefficient is divisible by `p`, a repeated root cannot be resolved, or the work modulus is above 2^62.

**Method:** Search digit by digit and lift each branch.

### roots_mod_p

**In plain words:** Finds every whole number from 0 to `p - 1` that makes the polynomial divisible by `p`. These are the starting points for exact roots.

**Inputs:** `p`: a prime up to 2^20. `coeffs`: 1 to 33 whole numbers (64 bits). `out`: room for at least `coeffs.len() - 1` roots.

**Result:** The count of roots, listed once each in rising order.

**It fails when:** `p` is out of range, `coeffs` is empty or too long, `out` is too short, or every coefficient is divisible by `p`.

**Method:** Test every residue.

### simple_roots

**In plain words:** Finds every simple root in the p-adic whole numbers, with many digits.

**Inputs:** `p`: a prime up to 2^20. `coeffs`: 1 to 33 whole numbers. `prec`: digits, at least 1, `p^prec` at most 2^62. `out`: room for `coeffs.len() - 1` roots.

**Result:** The count of roots, in order modulo `p`. Double roots are skipped.

**It fails when:** An input is out of range, or every coefficient is divisible by `p`.

**Method:** Find roots modulo `p` and lift each with Newton's method.

### exp

**In plain words:** Gives the p-adic exponential of a number that is small enough to converge.

**Inputs:** `x`: a p-adic number with valuation at least 1 (at least 2 for prime 2). A zero needs the same bound.

**Result:** A unit. Its precision is the smaller of the input precision and the most that fits in 2^62.

**It fails when:** `x` is outside the range where the series converges.

**Method:** Sum the series `x^k / k!`.

### is_nth_power

**In plain words:** Tells you whether a number is an n-th power.

**Inputs:** `x`: a p-adic number that is not zero. The prime is at most 2^20. `n`: a whole number from 1 up, not divisible by the prime.

**Result:** `true` or `false`.

**It fails when:** `x` is a zero, the prime is above 2^20, or `n` is 0 or divisible by the prime.

**Method:** Check that `n` divides the valuation and that the residue is an n-th power.

### log

**In plain words:** Gives the p-adic logarithm of a number. Use it to turn products into sums.

**Inputs:** `x`: a p-adic number that is not zero.

**Result:** A p-adic number known to the relative precision of `x`.

**It fails when:** `x` is a zero.

**Method:** Use the series on the unit part. The factors `p` and `-1` give 0.

### nth_root

**In plain words:** Finds an n-th root of a number, when one exists.

**Inputs:** `x`: a p-adic number that is not zero, with a valuation that `n` divides. The prime is at most 2^20. `n`: a whole number from 1 up, not divisible by the prime.

**Result:** A root with the relative precision of `x`.

**It fails when:** `x` is a zero or not an n-th power, the prime is above 2^20, or `n` is 0 or divisible by the prime.

**Method:** Take the root of the residue, then lift it with Newton's method.

### nth_root_count

**In plain words:** Counts how many n-th roots of 1 exist in the p-adic numbers.

**Inputs:** `p`: a prime up to 2^20. `n`: a whole number from 1 up, not divisible by `p`.

**Result:** A count. It is the greatest common divisor of `n` and `p - 1` (1 for prime 2).

**It fails when:** `p` is not prime or is above 2^20, or `n` is 0 or divisible by `p`.

**Method:** Compute the greatest common divisor.

### principal_root

**In plain words:** Finds the n-th root of a number that is close to 1.

**Inputs:** `x`: a unit that is 1 modulo `p` (modulo 4 for prime 2). `n`: a whole number from 1 up, not divisible by `p`.

**Result:** The one root that is also close to 1.

**It fails when:** `x` is a zero or not close to 1, or `n` is 0 or divisible by `p`.

**Method:** Raise `x` to the inverse of `n` modulo `p^precision`.

### principal_unit

**In plain words:** Strips the power of `p` and the root-of-1 factor from a number, and leaves the part that is close to 1.

**Inputs:** `x`: a p-adic number that is not zero.

**Result:** A number that is 1 modulo `p` (modulo 4 for prime 2).

**It fails when:** `x` is a zero.

**Method:** Divide by the Teichmuller factor of the unit.

### unit_power

**In plain words:** Raises a number that is close to 1 to a p-adic power, not just a whole power.

**Inputs:** `x`: a unit that is 1 modulo `p` (modulo 4 for prime 2). `a`: a p-adic number with the same prime and valuation 0 or more.

**Result:** A p-adic number.

**It fails when:** `x` is not close to 1, `a` has a negative valuation, or the primes differ.

**Method:** Raise `x` to a whole power that agrees with `a` to the needed digits.

### form_discriminant

**In plain words:** Gives the square class of the product of the numbers on the diagonal of a quadratic form.

**Inputs:** `diag`: 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits.

**Result:** A small whole number (the class).

**It fails when:** `diag` is empty, too long or mixes primes; an entry is zero or has too few digits; or the product is out of range.

**Method:** Multiply the entries and take the square class.

### hasse_invariant

**In plain words:** Gives a sign that, with the discriminant, tells quadratic forms apart.

**Inputs:** `diag`: 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits.

**Result:** `1` or `-1`.

**It fails when:** `diag` is empty, too long or mixes primes, or an entry is zero or has too few digits.

**Method:** Multiply the Hilbert symbols of all pairs of entries.

### hilbert_symbol

**In plain words:** Gives the Hilbert symbol of two numbers: `1` if `a x^2 + b y^2 = 1` can be solved, `-1` if not.

**Inputs:** `a` and `b`: nonzero p-adic numbers with the same prime. For prime 2, each needs at least 3 good digits.

**Result:** `1` or `-1`.

**It fails when:** The primes differ, a number is zero, or prime 2 has too few digits.

**Method:** Use the standard formula with Legendre symbols.

### is_isotropic

**In plain words:** Tells you whether a quadratic form can be zero for some input that is not all zeros.

**Inputs:** `diag`: 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits.

**Result:** `true` or `false`.

**It fails when:** `diag` is empty, too long or mixes primes, an entry is zero or has too few digits, or the determinant is out of range.

**Method:** Use the size of the form, the discriminant and the Hasse invariant.

### is_square

**In plain words:** Tells you whether a p-adic number has a square root. Use it when you do not need the root itself.

**Inputs:** `x`: a p-adic number. For prime 2, it needs at least 3 good digits.

**Result:** `true` or `false`. A zero gives `true`.

**It fails when:** Prime 2 with an even valuation and fewer than 3 good digits.

**Method:** Check that the valuation is even and the unit is a square.

### sqrt

**In plain words:** Finds a square root of a p-adic number, if one exists.

**Inputs:** `x`: a p-adic number. For prime 2, it needs at least 3 good digits.

**Result:** A root. For odd primes it keeps the precision. For prime 2 it loses one digit.

**It fails when:** `x` has an odd valuation, its unit is not a square, or (prime 2) it has fewer than 3 good digits.

**Method:** Newton's method on the unit, then halve the valuation.

### square_class

**In plain words:** Sorts a number into its "square class": two numbers share a class when one is the other times a square.

**Inputs:** `x`: a nonzero p-adic number. For prime 2, it needs at least 3 good digits.

**Result:** A small whole number that stands for the class.

**It fails when:** `x` is a zero, or prime 2 has too few digits.

**Method:** Look at the valuation and the unit modulo 8 (prime 2) or the residue (odd prime).

### teichmuller

**In plain words:** Gives the "cleanest" p-adic number that has the same last digit as `a`. Use it when you need a root of 1 that matches a residue.

**Inputs:** `p`: a prime. `a`: a whole number from 0 to `p - 1`. `prec`: digits to keep, at least 1, `p^prec` at most 2^62.

**Result:** A p-adic number. Input 0 gives a zero.

**It fails when:** `p` is not prime, `a` is `p` or more, `prec` is 0, or `p^prec` is more than 2^62.

**Method:** Raise `a` to the power `p` again and again until the digits stop changing.

### binomial_valuation

**In plain words:** Tells you how many times your prime divides "n choose k", the number of ways to pick `k` items from `n`.

**Inputs:** `p`: a prime. `n` and `k`: whole numbers with `k` not larger than `n`.

**Result:** A count of factors, 0 or more.

**It fails when:** `p` is not prime, or `k` is larger than `n`.

**Method:** Take the count for `n!` and subtract the counts for `k!` and `(n-k)!`.

### factorial_valuation

**In plain words:** Tells you how many times your prime divides `n!` (1 x 2 x ... x n). You get the answer without building the huge product.

**Inputs:** `p`: a prime. `n`: a whole number from 0 up to 2^64 - 1.

**Result:** A count of factors, 0 or more.

**It fails when:** `p` is not prime.

**Method:** Add `n/p`, `n/p^2`, `n/p^3` and so on, each rounded down (Legendre's formula).

### padic_abs

**In plain words:** Tells you how "big" a fraction is when you look at it through your prime. A number with many factors of `p` counts as small.

**Inputs:** `p`: a prime. `num` and `den`: whole numbers, the top and bottom of the fraction. `den` may not be 0.

**Result:** An exact fraction `(top, bottom)`. Zero gives `(0, 1)`.

**It fails when:** `p` is not prime, `den` is 0, or the answer does not fit in 128 bits.

**Method:** Find the valuation `v` and return `p` to the power `-v` as a fraction.

### rational_valuation

**In plain words:** Tells you how many times your prime divides a fraction. A negative answer means the prime divides the bottom part more often.

**Inputs:** `p`: a prime. `num` and `den`: whole numbers, the top and the bottom of the fraction. Neither may be 0.

**Result:** A whole number, positive, zero or negative.

**It fails when:** `p` is not prime, `den` is 0, or `num` is 0.

**Method:** Count the factors of `p` in `num` and subtract the count for `den`.

### valuation

**In plain words:** Reads the power of `p` that stands in front of the digits. For a zero it gives the power of the error term.

**Inputs:** None (called on a value).

**Result:** A whole number.

**It fails when:** It never fails.

**Method:** Return the stored valuation.

## Release notes

- 0.1.1: first COBOL binding.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
