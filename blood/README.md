# ricemath-padic for Blood

**Languages:** [Rust](https://github.com/ricemath/ricemath-padic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-padic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-padic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-padic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-padic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-padic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-padic/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-padic/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-padic/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-padic/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-padic/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-padic/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-padic/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-padic/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-padic/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-padic/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-padic/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-padic/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-padic/blob/main/blood/README.md)

**Blood itself is pre-alpha, changes often and is not for production use. This package is tested with Blood 0.0.25 only.**

The p-adic numbers are an exact kind of number: each one is a prime power times a unit, known to a stated number of digits.
This library does p-adic arithmetic, logarithms, roots, Hensel lifting, Newton polygons and quadratic forms.
The Blood package `ricemath_padic` is written in Blood only. It calls no C library and no Rust library, and it needs no capability of the host (`caps: []`).

## Install

Blood has no package registry. Add the package from the Git address of this repository with `blood pkg add`. Name a tag or a full commit, and give the folder of the package with `--path`:

```sh
blood pkg add github:ricemath/ricemath-padic@<full commit id> --path blood/padic
```

Use the full 40-digit commit id of a version that you have checked. No release tag of the Blood package exists yet. Run `blood guide packages` to read how Blood handles packages, tags and `package.lock`.

## Quick start

This complete program is `blood/example/main.blood`. Its package has the dependency `ricemath_padic` and the capability `.Stdio`:

```blood
namespace example

priv fn show(text: str) needs { std.sys.Stdio } fails { std.sys.IoError } {
    std.sys.Stdio.write_out(std.bytes.of_str("$text\n"))?
}
priv fn run() -> u8 needs { std.sys.Stdio } fails { std.sys.IoError, ricemath_padic.Error } {
    let n = ricemath_padic.i128 { hi: 0, lo: 250 }
    let v = ricemath_padic.valuation(5, n)?
    show("valuation: $v")?
    let x = ricemath_padic.from_rational(5, ricemath_padic.i128 { hi: 0, lo: 1 }, ricemath_padic.i128 { hi: 0, lo: 3 }, 4)?
    let out = [0u64; 4]
    let count = ricemath_padic.digits(x, mut out)?
    let first = out[0]
    let last = out[3]
    show("digits: $count, first $first, last $last")?
    let r = ricemath_padic.to_rational(x)?
    let num = r.0.lo
    let den = r.1.lo
    show("fraction: $num/$den")?
    let zero = ricemath_padic.i128 { hi: 0, lo: 0 }
    match try ricemath_padic.valuation(5, zero) {
        .Ok(_) => show("no error")?,
        .Err(e) => {
            let text = e.display()
            show("error: $text")?
        }
    }
    0
}
pub fn main() -> u8 {
    provide { std.sys.Host } {
        let r: Option<u8> = try run()
        match r {
            .Some(code) => code,
            .None => 1
        }
    }
}
```

Output:

```text
valuation: 3
digits: 4, first 2, last 3
fraction: 1/3
error: no value: the valuation of 0 is infinite
```

## Errors

A function that can fail has `fails { Error }`. `Error` has two forms. `InvalidInput { name, reason }` says which input was refused (`name`) and why (`reason`). `NoValue(reason)` says that no value exists, for example the valuation of 0.
Call `display()` on the error to get a text such as `no value: the valuation of 0 is infinite`. Use `try` to get a `Result` and match on `.Ok` and `.Err`, as the example does, or `?` to pass the error on.

## Number types

All inputs and results are dimensionless. `prec` is a count of base-p digits.
`Padic` is `p^val * unit + O(p^(val + prec))`. A zero has `unit` and `prec` 0, and `val` gives its absolute precision.
Blood 0.0.25 has no native 128-bit integer. The package has the types `i128` and `u128`, each a struct of two `u64` words `hi` and `lo`: write `i128 { hi: 0, lo: 250 }` for 250. A negative number is the two's complement of the two words.
Lists are slices: a function that gives a list takes `mut out: [T]` and gives back the count of entries written.
The package has no floating point form, no measured number with a standard deviation, and no callback.

## Functions

Each function is public in the namespace `ricemath_padic`. The methods of `Padic` are `Padic.new`, `Padic.zero`, `Padic.prime`, `Padic.valuation`, `Padic.unit`, `Padic.precision`, `Padic.absolute_precision` and `Padic.is_zero`.

### add

`fn add(a: Padic, b: Padic) -> Padic fails { Error }`

**In plain words:** Adds two p-adic numbers. The answer is only as exact as the less exact input.

**Inputs:** `a` and `b`: p-adic numbers with the same prime.

**Result:** The sum. It keeps the smaller absolute precision.

**It fails when:** The primes differ, or the result power is out of range (beyond 2^30).

### div

`fn div(a: Padic, b: Padic) -> Padic fails { Error }`

**In plain words:** Divides one p-adic number by another.

**Inputs:** `a` and `b`: p-adic numbers with the same prime. `b` may not be a zero.

**Result:** The quotient. It keeps the smaller relative precision.

**It fails when:** The primes differ, `b` is a zero, or the result power is out of range.

### inverse

`fn inverse(x: Padic) -> Padic fails { Error }`

**In plain words:** Gives `1 / x`. Use it when you need to divide by `x` later.

**Inputs:** `x`: a p-adic number that is not zero.

**Result:** The inverse, with the same relative precision.

**It fails when:** `x` is a zero.

### mul

`fn mul(a: Padic, b: Padic) -> Padic fails { Error }`

**In plain words:** Multiplies two p-adic numbers.

**Inputs:** `a` and `b`: p-adic numbers with the same prime.

**Result:** The product. It keeps the smaller relative precision (number of good digits).

**It fails when:** The primes differ, or the result power is out of range.

### neg

`fn neg(x: Padic) -> Padic`

**In plain words:** Flips the sign of a p-adic number.

**Inputs:** `x`: a p-adic number.

**Result:** The negative of `x`, with the same precision.

**It fails when:** It never fails.

### pow

`fn pow(x: Padic, e: i64) -> Padic fails { Error }`

**In plain words:** Raises a p-adic number to a whole power. A negative power divides.

**Inputs:** `x`: a p-adic number. `e`: a whole number (64 bits), positive, zero or negative.

**Result:** `x` to the power `e`, with the same relative precision.

**It fails when:** `x` is a zero and `e` is 0 or less, or the result power is out of range.

### sub

`fn sub(a: Padic, b: Padic) -> Padic fails { Error }`

**In plain words:** Subtracts one p-adic number from another. A zero answer means only that the two agree to their precision.

**Inputs:** `a` and `b`: p-adic numbers with the same prime.

**Result:** The difference. It keeps the smaller absolute precision.

**It fails when:** The primes differ, or the result power is out of range.

### from_integer

`fn from_integer(p: u64, n: i128, prec: u32) -> Padic fails { Error }`

**In plain words:** Turns a whole number into a p-adic number. Use it to enter your data.

**Inputs:** `p`: a prime. `n`: a whole number (128 bits). `prec`: how many base-`p` digits to keep, at least 1, and `p^prec` at most 2^62.

**Result:** A p-adic number. The number 0 gives a zero with the stated precision.

**It fails when:** `p` is not prime, `prec` is 0, or `p^prec` is more than 2^62.

### from_rational

`fn from_rational(p: u64, num: i128, den: i128, prec: u32) -> Padic fails { Error }`

**In plain words:** Turns a fraction into a p-adic number. Use it when your data is a fraction such as 3/7.

**Inputs:** `p`: a prime. `num` and `den`: whole numbers, the top and bottom. `den` may not be 0. `prec`: digits to keep, at least 1, `p^prec` at most 2^62.

**Result:** A p-adic number.

**It fails when:** `p` is not prime, `den` is 0, `prec` is 0, or `p^prec` is more than 2^62.

### digits

`fn digits(x: Padic, mut out: [u64]) -> u64 fails { Error }`

**In plain words:** Writes the digits of a p-adic number into your list, lowest digit first.

**Inputs:** `x`: a p-adic number. `out`: a list with room for at least `x.precision()` digits (at most 62).

**Result:** The count of digits written. A zero writes none.

**It fails when:** `out` is too short.

### from_digits

`fn from_digits(p: u64, val: i32, digits: [u64]) -> Padic fails { Error }`

**In plain words:** Builds a p-adic number from its digits, lowest digit first.

**Inputs:** `p`: a prime. `val`: the power of `p` of the first digit, from -2^30 to 2^30. `digits`: a list of 1 or more digits, each below `p`, with `p^length` at most 2^62.

**Result:** A p-adic number.

**It fails when:** `p` is not prime, `val` is out of range, `digits` is empty, a digit is `p` or more, or there are too many digits. It also fails when the final power is out of range.

### mahler_coefficients

`fn mahler_coefficients(values: [Padic], mut out: [Padic]) -> u64 fails { Error }`

**In plain words:** Turns a list of sample values `f(0), f(1), ...` into the Mahler coefficients, which describe a function on whole numbers.

**Inputs:** `values`: 1 to 64 p-adic numbers with one prime. `out`: a list at least as long.

**Result:** The count written (same as the input length).

**It fails when:** `values` is empty, longer than 64, or mixes primes; `out` is too short; or a step overflows the power range.

### mahler_values

`fn mahler_values(coeffs: [Padic], mut out: [Padic]) -> u64 fails { Error }`

**In plain words:** Does the reverse of `mahler_coefficients`: it turns the coefficients back into the sample values.

**Inputs:** `coeffs`: 1 to 64 p-adic numbers with one prime. `out`: a list at least as long.

**Result:** The count written.

**It fails when:** `coeffs` is empty, longer than 64, or mixes primes; `out` is too short; or a step overflows.

### to_rational

`fn to_rational(x: Padic) -> (i128, i128) fails { Error }`

**In plain words:** Finds the small fraction that a p-adic number stands for. Use it to get a readable answer back.

**Inputs:** `x`: a p-adic number with enough digits to hold the fraction.

**Result:** A pair `(top, bottom)` with the bottom above 0.

**It fails when:** No small enough fraction fits the digits, or the numbers do not fit 128 bits.

### binomial_padic

`fn binomial_padic(p: u64, n: u64, k: u64, prec: u32) -> Padic fails { Error }`

**In plain words:** Gives "n choose k" as a p-adic number.

**Inputs:** `p`: a prime up to 2^20. `n` and `k`: whole numbers with `k` not above `n`. `prec`: digits, at least 1, with `p^prec` at most 2^20.

**Result:** A p-adic number with precision `prec`.

**It fails when:** `p` or `prec` is out of range, `k` is above `n`, or the power of `p` is above 2^30.

### factorial_padic

`fn factorial_padic(p: u64, n: u64, prec: u32) -> Padic fails { Error }`

**In plain words:** Gives `n!` as a p-adic number, with both the power of `p` and the digits.

**Inputs:** `p`: a prime up to 2^20. `n`: a whole number. `prec`: digits, at least 1, with `p^prec` at most 2^20.

**Result:** A p-adic number with precision `prec`.

**It fails when:** `p` or `prec` is out of range, or the power of `p` in `n!` is above 2^30.

### factorial_unit

`fn factorial_unit(p: u64, n: u64, prec: u32) -> Padic fails { Error }`

**In plain words:** Gives `n!` with all factors of `p` removed. Use it when only the part that `p` does not divide matters.

**Inputs:** `p`: a prime up to 2^20. `n`: a whole number up to 2^64 - 1. `prec`: digits, at least 1, with `p^prec` at most 2^20.

**Result:** A p-adic number with valuation 0 and precision `prec`.

**It fails when:** `p` is not prime or is above 2^20, or `prec` is out of range.

### morita_gamma

`fn morita_gamma(x: Padic) -> Padic fails { Error }`

**In plain words:** Gives Morita's p-adic gamma function, a smooth stand-in for the factorial on p-adic numbers. It is not the usual gamma function.

**Inputs:** `x`: a p-adic number with a prime up to 2^20, a valuation of 0 or more, and an absolute precision of at least 1.

**Result:** A unit (valuation 0). Its precision is capped near 2^20 residues.

**It fails when:** The prime is above 2^20, the valuation is negative, or the absolute precision is below 1.

### hensel_lift

`fn hensel_lift(p: u64, coeffs: [i64], a0: u64, prec: u32) -> Padic fails { Error }`

**In plain words:** Improves one known root modulo `p` to many digits. Use it when the root is simple (the polynomial is not flat there).

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers. `a0`: the known root, below `p`. `prec`: digits, at least 1, `p^prec` at most 2^62.

**Result:** A p-adic number with absolute precision `prec`.

**It fails when:** `p` is not prime, `coeffs` has a bad length, `a0` is `p` or more, `prec` is out of range, or `a0` is not a simple root.

### hensel_lift_general

`fn hensel_lift_general(p: u64, coeffs: [i64], a0: u64, k: u32, prec: u32) -> Padic fails { Error }`

**In plain words:** Improves a root even when the polynomial is flat at the starting point, if the start is close enough.

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers. `a0`: a start below `p^k`. `k`: the digits of `a0`, with `p^k` at most 2^62. `prec`: digits, at least 1.

**Result:** A p-adic number with absolute precision `prec`.

**It fails when:** An input is out of range, the derivative is 0, the start is not close enough to a root, or the work modulus is above 2^62.

### newton_polygon

`fn newton_polygon(p: u64, coeffs: [i64], mut out: [(u32, u32)]) -> u64 fails { Error }`

**In plain words:** Draws the "Newton polygon" of a polynomial: a lower outline that shows how big the roots are.

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers, not all 0. `out`: room for `coeffs.len()` corner points.

**Result:** The count of corner points written. Each is a pair (index, valuation).

**It fails when:** `p` is not prime, `coeffs` is empty, too long or all zero, or `out` is too short.

### root_valuations

`fn root_valuations(p: u64, coeffs: [i64], mut out: [(i64, u64, u32)]) -> u64 fails { Error }`

**In plain words:** Tells you the sizes of the roots of a polynomial without finding them.

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers, not all 0. `out`: room for `coeffs.len()` triples.

**Result:** The count of triples (top, bottom, count): a size as a fraction and how many roots have it.

**It fails when:** `p` is not prime, `coeffs` is empty, too long or all zero, or `out` is too short.

### roots_in_zp

`fn roots_in_zp(p: u64, coeffs: [i64], prec: u32, mut out: [Padic]) -> u64 fails { Error }`

**In plain words:** Finds every root in the p-adic whole numbers, even double roots.

**Inputs:** `p`: a prime up to 2^20. `coeffs`: 1 to 33 whole numbers, degree at most 32. `prec`: digits, at least 1. `out`: room for the degree many roots.

**Result:** The count of roots found.

**It fails when:** An input is out of range, every coefficient is divisible by `p`, a repeated root cannot be resolved, or the work modulus is above 2^62.

### roots_mod_p

`fn roots_mod_p(p: u64, coeffs: [i64], mut out: [u64]) -> u64 fails { Error }`

**In plain words:** Finds every whole number from 0 to `p - 1` that makes the polynomial divisible by `p`. These are the starting points for exact roots.

**Inputs:** `p`: a prime up to 2^20. `coeffs`: 1 to 33 whole numbers (64 bits). `out`: room for at least `coeffs.len() - 1` roots.

**Result:** The count of roots, listed once each in rising order.

**It fails when:** `p` is out of range, `coeffs` is empty or too long, `out` is too short, or every coefficient is divisible by `p`.

### simple_roots

`fn simple_roots(p: u64, coeffs: [i64], prec: u32, mut out: [Padic]) -> u64 fails { Error }`

**In plain words:** Finds every simple root in the p-adic whole numbers, with many digits.

**Inputs:** `p`: a prime up to 2^20. `coeffs`: 1 to 33 whole numbers. `prec`: digits, at least 1, `p^prec` at most 2^62. `out`: room for `coeffs.len() - 1` roots.

**Result:** The count of roots, in order modulo `p`. Double roots are skipped.

**It fails when:** An input is out of range, or every coefficient is divisible by `p`.

### exp

`fn exp(x: Padic) -> Padic fails { Error }`

**In plain words:** Gives the p-adic exponential of a number that is small enough to converge.

**Inputs:** `x`: a p-adic number with valuation at least 1 (at least 2 for prime 2). A zero needs the same bound.

**Result:** A unit. Its precision is the smaller of the input precision and the most that fits in 2^62.

**It fails when:** `x` is outside the range where the series converges.

### is_nth_power

`fn is_nth_power(x: Padic, n: u64) -> bool fails { Error }`

**In plain words:** Tells you whether a number is an n-th power.

**Inputs:** `x`: a p-adic number that is not zero. The prime is at most 2^20. `n`: a whole number from 1 up, not divisible by the prime.

**Result:** `true` or `false`.

**It fails when:** `x` is a zero, the prime is above 2^20, or `n` is 0 or divisible by the prime.

### log

`fn log(x: Padic) -> Padic fails { Error }`

**In plain words:** Gives the p-adic logarithm of a number. Use it to turn products into sums.

**Inputs:** `x`: a p-adic number that is not zero.

**Result:** A p-adic number known to the relative precision of `x`.

**It fails when:** `x` is a zero.

### nth_root

`fn nth_root(x: Padic, n: u64) -> Padic fails { Error }`

**In plain words:** Finds an n-th root of a number, when one exists.

**Inputs:** `x`: a p-adic number that is not zero, with a valuation that `n` divides. The prime is at most 2^20. `n`: a whole number from 1 up, not divisible by the prime.

**Result:** A root with the relative precision of `x`.

**It fails when:** `x` is a zero or not an n-th power, the prime is above 2^20, or `n` is 0 or divisible by the prime.

### nth_root_count

`fn nth_root_count(p: u64, n: u64) -> u64 fails { Error }`

**In plain words:** Counts how many n-th roots of 1 exist in the p-adic numbers.

**Inputs:** `p`: a prime up to 2^20. `n`: a whole number from 1 up, not divisible by `p`.

**Result:** A count. It is the greatest common divisor of `n` and `p - 1` (1 for prime 2).

**It fails when:** `p` is not prime or is above 2^20, or `n` is 0 or divisible by `p`.

### principal_root

`fn principal_root(x: Padic, n: u64) -> Padic fails { Error }`

**In plain words:** Finds the n-th root of a number that is close to 1.

**Inputs:** `x`: a unit that is 1 modulo `p` (modulo 4 for prime 2). `n`: a whole number from 1 up, not divisible by `p`.

**Result:** The one root that is also close to 1.

**It fails when:** `x` is a zero or not close to 1, or `n` is 0 or divisible by `p`.

### principal_unit

`fn principal_unit(x: Padic) -> Padic fails { Error }`

**In plain words:** Strips the power of `p` and the root-of-1 factor from a number, and leaves the part that is close to 1.

**Inputs:** `x`: a p-adic number that is not zero.

**Result:** A number that is 1 modulo `p` (modulo 4 for prime 2).

**It fails when:** `x` is a zero.

### unit_power

`fn unit_power(x: Padic, a: Padic) -> Padic fails { Error }`

**In plain words:** Raises a number that is close to 1 to a p-adic power, not just a whole power.

**Inputs:** `x`: a unit that is 1 modulo `p` (modulo 4 for prime 2). `a`: a p-adic number with the same prime and valuation 0 or more.

**Result:** A p-adic number.

**It fails when:** `x` is not close to 1, `a` has a negative valuation, or the primes differ.

### form_discriminant

`fn form_discriminant(diag: [Padic]) -> i128 fails { Error }`

**In plain words:** Gives the square class of the product of the numbers on the diagonal of a quadratic form.

**Inputs:** `diag`: 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits.

**Result:** A small whole number (the class).

**It fails when:** `diag` is empty, too long or mixes primes; an entry is zero or has too few digits; or the product is out of range.

### hasse_invariant

`fn hasse_invariant(diag: [Padic]) -> i8 fails { Error }`

**In plain words:** Gives a sign that, with the discriminant, tells quadratic forms apart.

**Inputs:** `diag`: 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits.

**Result:** `1` or `-1`.

**It fails when:** `diag` is empty, too long or mixes primes, or an entry is zero or has too few digits.

### hilbert_symbol

`fn hilbert_symbol(a: Padic, b: Padic) -> i8 fails { Error }`

**In plain words:** Gives the Hilbert symbol of two numbers: `1` if `a x^2 + b y^2 = 1` can be solved, `-1` if not.

**Inputs:** `a` and `b`: nonzero p-adic numbers with the same prime. For prime 2, each needs at least 3 good digits.

**Result:** `1` or `-1`.

**It fails when:** The primes differ, a number is zero, or prime 2 has too few digits.

### is_isotropic

`fn is_isotropic(diag: [Padic]) -> bool fails { Error }`

**In plain words:** Tells you whether a quadratic form can be zero for some input that is not all zeros.

**Inputs:** `diag`: 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits.

**Result:** `true` or `false`.

**It fails when:** `diag` is empty, too long or mixes primes, an entry is zero or has too few digits, or the determinant is out of range.

### is_square

`fn is_square(x: Padic) -> bool fails { Error }`

**In plain words:** Tells you whether a p-adic number has a square root. Use it when you do not need the root itself.

**Inputs:** `x`: a p-adic number. For prime 2, it needs at least 3 good digits.

**Result:** `true` or `false`. A zero gives `true`.

**It fails when:** Prime 2 with an even valuation and fewer than 3 good digits.

### sqrt

`fn sqrt(x: Padic) -> Padic fails { Error }`

**In plain words:** Finds a square root of a p-adic number, if one exists.

**Inputs:** `x`: a p-adic number. For prime 2, it needs at least 3 good digits.

**Result:** A root. For odd primes it keeps the precision. For prime 2 it loses one digit.

**It fails when:** `x` has an odd valuation, its unit is not a square, or (prime 2) it has fewer than 3 good digits.

### square_class

`fn square_class(x: Padic) -> i128 fails { Error }`

**In plain words:** Sorts a number into its "square class": two numbers share a class when one is the other times a square.

**Inputs:** `x`: a nonzero p-adic number. For prime 2, it needs at least 3 good digits.

**Result:** A small whole number that stands for the class.

**It fails when:** `x` is a zero, or prime 2 has too few digits.

### teichmuller

`fn teichmuller(p: u64, a: u64, prec: u32) -> Padic fails { Error }`

**In plain words:** Gives the "cleanest" p-adic number that has the same last digit as `a`. Use it when you need a root of 1 that matches a residue.

**Inputs:** `p`: a prime. `a`: a whole number from 0 to `p - 1`. `prec`: digits to keep, at least 1, `p^prec` at most 2^62.

**Result:** A p-adic number. Input 0 gives a zero.

**It fails when:** `p` is not prime, `a` is `p` or more, `prec` is 0, or `p^prec` is more than 2^62.

### binomial_valuation

`fn binomial_valuation(p: u64, n: u64, k: u64) -> u64 fails { Error }`

**In plain words:** Tells you how many times your prime divides "n choose k", the number of ways to pick `k` items from `n`.

**Inputs:** `p`: a prime. `n` and `k`: whole numbers with `k` not larger than `n`.

**Result:** A count of factors, 0 or more.

**It fails when:** `p` is not prime, or `k` is larger than `n`.

### factorial_valuation

`fn factorial_valuation(p: u64, n: u64) -> u64 fails { Error }`

**In plain words:** Tells you how many times your prime divides `n!` (1 x 2 x ... x n). You get the answer without building the huge product.

**Inputs:** `p`: a prime. `n`: a whole number from 0 up to 2^64 - 1.

**Result:** A count of factors, 0 or more.

**It fails when:** `p` is not prime.

### padic_abs

`fn padic_abs(p: u64, num: i128, den: i128) -> (u128, u128) fails { Error }`

**In plain words:** Tells you how "big" a fraction is when you look at it through your prime. A number with many factors of `p` counts as small.

**Inputs:** `p`: a prime. `num` and `den`: whole numbers, the top and bottom of the fraction. `den` may not be 0.

**Result:** An exact fraction `(top, bottom)`. Zero gives `(0, 1)`.

**It fails when:** `p` is not prime, `den` is 0, or the answer does not fit in 128 bits.

### rational_valuation

`fn rational_valuation(p: u64, num: i128, den: i128) -> i32 fails { Error }`

**In plain words:** Tells you how many times your prime divides a fraction. A negative answer means the prime divides the bottom part more often.

**Inputs:** `p`: a prime. `num` and `den`: whole numbers, the top and the bottom of the fraction. Neither may be 0.

**Result:** A whole number, positive, zero or negative.

**It fails when:** `p` is not prime, `den` is 0, or `num` is 0.

### valuation

`fn valuation(p: u64, n: i128) -> u32 fails { Error }`

**In plain words:** Tells you how many times your prime divides a whole number. Use it when you want to know how "p-heavy" a number is.

**Inputs:** `p`: a prime number, up to 2^64. `n`: a whole number, not zero (up to 128 bits).

**Result:** A count of factors, 0 or more.

**It fails when:** `p` is not prime, or `n` is 0 (a count would never end).

## Methods of Padic

### Padic.new

`fn Padic.new(p: u64, val: i32, unit: u64, prec: u32) -> Padic fails { Error }`

**In plain words:** Builds a p-adic number when you already know its valuation, its unit and its precision.

**Inputs:** `p`: a prime. `val`: the power of `p`, from -2^30 to 2^30. `unit`: a whole number below `p^prec` that `p` does not divide (or 0 for a zero). `prec`: the digit count, `p^prec` at most 2^62.

**Result:** A p-adic number.

**It fails when:** `p` is not prime, `val` is out of range, `prec` does not fit `unit`, or `unit` is not below `p^prec` or is divisible by `p`.

### Padic.zero

`fn Padic.zero(p: u64, absolute_precision: i32) -> Padic fails { Error }`

**In plain words:** Builds a zero that is known only up to a power of `p`, written `O(p^a)`.

**Inputs:** `p`: a prime. `absolute_precision`: a whole number from -2^30 to 2^30.

**Result:** A zero with that precision.

**It fails when:** `p` is not prime, or the precision is out of range.

### Padic.prime

`fn Padic.prime(s: Padic) -> u64`

**In plain words:** Reads the prime of a p-adic number.

**Inputs:** None (called on a value).

**Result:** The prime `p`.

**It fails when:** It never fails.

### Padic.valuation

`fn Padic.valuation(s: Padic) -> i32`

**In plain words:** Reads the power of `p` that stands in front of the digits. For a zero it gives the power of the error term.

**Inputs:** None (called on a value).

**Result:** A whole number.

**It fails when:** It never fails.

### Padic.unit

`fn Padic.unit(s: Padic) -> u64`

**In plain words:** Reads the digits of the number as one whole number, with no factor of `p`.

**Inputs:** None (called on a value).

**Result:** A whole number, or 0 for a zero.

**It fails when:** It never fails.

### Padic.precision

`fn Padic.precision(s: Padic) -> u32`

**In plain words:** Tells you how many digits are known. It is 0 for a zero.

**Inputs:** None (called on a value).

**Result:** A count of digits.

**It fails when:** It never fails.

### Padic.absolute_precision

`fn Padic.absolute_precision(s: Padic) -> i64`

**In plain words:** Tells you the power of `p` at which the number stops being known.

**Inputs:** None (called on a value).

**Result:** A whole number: the valuation plus the precision.

**It fails when:** It never fails.

### Padic.is_zero

`fn Padic.is_zero(s: Padic) -> bool`

**In plain words:** Tells you whether the number is a zero (only known to be small).

**Inputs:** None (called on a value).

**Result:** `true` or `false`.

**It fails when:** It never fails.

Not in this language: the number forms with the endings _ratio, _i64, _u and _propagate (they need the shared number types as a Blood package).

The faults of the Blood compiler that this package works around are in [blood/COMPILER-BUGS.md](https://github.com/ricemath/ricemath-padic/blob/main/blood/COMPILER-BUGS.md).
The source is in the folder [blood/](https://github.com/ricemath/ricemath-padic/tree/main/blood).

## Release notes

No release yet. The package has version 0.1.2 in its manifest and is not published.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
