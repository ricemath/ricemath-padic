# ricemath-padic for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-padic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-padic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-padic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-padic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-padic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-padic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-padic/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-padic/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-padic/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-padic/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-padic/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-padic/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-padic/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-padic/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-padic/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-padic/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-padic/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-padic/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-padic/blob/main/blood/README.md)

`ricemath-padic` is a library for a kind of number called a p-adic number. A p-adic number is a way to look at whole numbers and fractions through one prime number `p`. Two numbers are "close" when their difference is divisible by many factors of `p`. The library keeps an exact count of the digits that you know, so the answer never claims more than the data supports. People use it in number theory and computer algebra. Example: you want a square root of 2 that works modulo 7, then modulo 49, then modulo 343. The library finds the root 3 modulo 7 and improves it to as many digits as you ask for. All results are exact.

Use the namespace `RiceMath\Padic`. The class `Padic` has static methods for exact p-adic arithmetic.
They call the C library of this project through the FFI extension of PHP.
It needs PHP 8.2 or later with `ext-ffi`. It runs on PHP 8.2 to 8.5 with `error_reporting(E_ALL)` and prints no message.
There are no other PHP packages.

## Install

This package is not on a package index. Copy the `php/` folder of this repository into your project and build the C library with cargo.
You need the Rust toolchain and PHP 8.2 or later with the `ffi` extension. In the root of a copy of this repository:

```sh
cargo build --release -p ricemath-padic-capi
mkdir -p php/lib
cp target/release/libricemath_padic_capi.so php/lib/
```

The file has another name and extension on macOS (`libricemath_padic_capi.dylib`) and Windows (`ricemath_padic_capi.dll`).

To use the package in your own project, add a Composer path repository to its `composer.json`.
Give the path to the `php/` folder, then run `composer update`:

```json
{
    "repositories": [{"type": "path", "url": "../ricemath-padic/php"}],
    "require": {"ricemath/padic": "*@dev"}
}
```

Without Composer, `require` the file `php/autoload.php`. It loads the classes of the namespace.

The library loader looks in this order: the file named by the environment variable `RICEMATH_PADIC_LIB`, then the folder `php/lib/`
of the package, then the system search of the operating system (for example `LD_LIBRARY_PATH` on Linux).
When no place works, the exception names each place that it tried.

### The ffi.enable setting

The setting `ffi.enable` of `php.ini` has three values. The default is `preload`.
With `preload`, the command line may use FFI, but a web server (PHP-FPM, Apache) may not use FFI in a request.
The package calls `FFI::cdef`, and this call is not allowed in a request with `preload`.
For a web server, set `ffi.enable=1` in `php.ini` (or in the pool file of PHP-FPM) for the site that uses this package.
Do this only for code that you trust: FFI can call any function of a loaded library.
You can also use the value `1` for one command: `php -d ffi.enable=1 program.php`.
The package loads the C library one time for each PHP process. A web server worker keeps it for later requests.
Preloading with `opcache.preload` keeps the PHP classes of the package, but not the loaded C library; the first call in
each worker loads it.

## Quick start

Save this complete program as `Example.php`. It needs `vendor/autoload.php` of Composer
(or use `require` on `php/autoload.php`):

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Padic\Padic;

echo 'valuation: ', Padic::valuation(5, 250), "\n";
$x = Padic::fromRational(5, 1, 3, 4);
echo 'digits: [', implode(', ', Padic::digits($x)), "]\n";
echo 'fraction: ', Padic::toRational($x), "\n";
```

Run it with:

```sh
RICEMATH_PADIC_LIB="$PWD/php/lib/libricemath_padic_capi.so" php -d ffi.enable=1 Example.php
```

Output:

```text
valuation: 3
digits: [2, 3, 1, 3]
fraction: 1/3
```

## Errors

Every failed call throws `PadicException`. No status number is returned.
`$error->kind` is a case of the enum `ErrorKind`: `InvalidInput`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`.
`$error->getCode()` is the code of the C detail. The other fields of the C detail are the public properties
`set`, `expected`, `found`, `index`, `expectedValue`, `foundValue`, `field` and `reason`.
The bits in `set` mark which optional values are present: 1 for `expected`, 2 for `found`, 4 for `index`,
8 for `expectedValue` and 16 for `foundValue`. The constants `PadicException::SET_EXPECTED` and the like give these numbers.
`expected`, `found` and `index` are 64-bit values; PHP shows them as signed integers.
The message of the exception shows the kind, the code, the field and the reason.
An argument that PHP finds wrong before the C call (for example a negative `capacity`) also throws `PadicException`, with the kind `InvalidInput`.

Save this complete program as `ErrorExample.php`:

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Padic\Padic;
use RiceMath\Padic\PadicException;

try {
    Padic::valuation(5, 0);
} catch (PadicException $error) {
    echo $error->kind->name, ': ', $error->reason, "\n";
}
```

Output:

```text
NoValue: the valuation of 0 is infinite
```

## Results and standard deviations

All inputs and results are dimensionless. This library has no standard deviation, no uncertain form and no `float` form:
every result is exact, and a result has no note about a deviation. The precision of a result is in the property `prec`,
a count of base-p digits. The library has no `bulk` or `batch` call.

## Number types

- `Value($p, $unit, $val, $prec)` is `p^val * unit + O(p^(val + prec))`. It is a `readonly` class. A zero has `unit = prec = 0`, and `val` gives its absolute precision. The constructor does not check the number; every operation does.
- `Int128($lo, $hi)` holds the raw 64-bit halves of a 128-bit integer. `toSignedString()` and `toUnsignedString()` give the decimal text.
- `Rational($numerator, $denominator)` holds two `Int128` objects.
- `Vertex($degree, $valuation)` and `RootValuation($numerator, $denominator, $multiplicity)` hold the parts of a Newton polygon and of root valuations.
- Unsigned 64-bit C integers are PHP integers with the raw bits: a value above `PHP_INT_MAX` shows as a negative number.
- A signed 128-bit input is a PHP integer or an `Int128`.
- Polynomial coefficients are a list of integers that runs from the constant term upwards.
- `capacity` is the largest number of entries in a result list. The result list has only the entries that were returned.
  For polynomial roots allow at least the degree, for Newton polygons the number of coefficients, and for Mahler calls the number of input values. `digits` needs at most 62 entries.
- `prec` is an unsigned 32-bit integer.

Each call uses its own memory. The package keeps no pointer after a call.

## Table of functions

Each function is a static method of `Padic`, except the two `Int128` lines. The inputs have no unit: all of them are dimensionless numbers.

| Function | Inputs | Result |
| --- | --- | --- |
| `add` | Value $a, Value $b | Value, dimensionless |
| `sub` | Value $a, Value $b | Value, dimensionless |
| `mul` | Value $a, Value $b | Value, dimensionless |
| `div` | Value $a, Value $b | Value, dimensionless |
| `neg` | Value $x | Value, dimensionless |
| `inverse` | Value $x | Value, dimensionless |
| `log` | Value $x | Value, dimensionless |
| `exp` | Value $x | Value, dimensionless |
| `moritaGamma` | Value $x | Value, dimensionless |
| `sqrt` | Value $x | Value, dimensionless |
| `pow` | Value $x, int $e | Value, dimensionless |
| `isSquare` | Value $x | bool, dimensionless |
| `teichmuller` | int $p, int $a, int $prec | Value, dimensionless |
| `fromInteger` | int $p, int|Int128 $n, int $prec | Value, dimensionless |
| `fromRational` | int $p, int|Int128 $num, int|Int128 $den, int $prec | Value, dimensionless |
| `zero` | int $p, int $absolutePrecision | Value, dimensionless |
| `valuation` | int $p, int|Int128 $n | int, dimensionless |
| `rationalValuation` | int $p, int|Int128 $num, int|Int128 $den | int, dimensionless |
| `factorialValuation` | int $p, int $n | int, dimensionless |
| `binomialValuation` | int $p, int $n, int $k | int, dimensionless |
| `padicAbs` | int $p, int|Int128 $num, int|Int128 $den | Rational, dimensionless |
| `digits` | Value $x, int $capacity = 62 | list<int>, dimensionless |
| `fromDigits` | int $p, int $val, array $digits | Value, dimensionless |
| `toRational` | Value $x | Rational, dimensionless |
| `rootsModP` | int $p, array $coeffs, int $capacity | list<int>, dimensionless |
| `henselLift` | int $p, array $coeffs, int $a0, int $prec | Value, dimensionless |
| `simpleRoots` | int $p, array $coeffs, int $prec, int $capacity | list<Value>, dimensionless |
| `mahlerCoefficients` | array $values, int $capacity | list<Value>, dimensionless |
| `mahlerValues` | array $values, int $capacity | list<Value>, dimensionless |
| `henselLiftGeneral` | int $p, array $coeffs, int $a0, int $k, int $prec | Value, dimensionless |
| `newtonPolygon` | int $p, array $coeffs, int $capacity | list<Vertex>, dimensionless |
| `rootValuations` | int $p, array $coeffs, int $capacity | list<RootValuation>, dimensionless |
| `rootsInZp` | int $p, array $coeffs, int $prec, int $capacity | list<Value>, dimensionless |
| `factorialUnit` | int $p, int $n, int $prec | Value, dimensionless |
| `factorialPadic` | int $p, int $n, int $prec | Value, dimensionless |
| `binomialPadic` | int $p, int $n, int $k, int $prec | Value, dimensionless |
| `principalUnit` | Value $x | Value, dimensionless |
| `unitPower` | Value $x, Value $a | Value, dimensionless |
| `principalRoot` | Value $x, int $n | Value, dimensionless |
| `nthRootCount` | int $p, int $n | int, dimensionless |
| `isNthPower` | Value $x, int $n | bool, dimensionless |
| `nthRoot` | Value $x, int $n | Value, dimensionless |
| `hilbertSymbol` | Value $a, Value $b | int, dimensionless |
| `squareClass` | Value $x | Int128, dimensionless |
| `formDiscriminant` | array $diag | Int128, dimensionless |
| `hasseInvariant` | array $diag | int, dimensionless |
| `isIsotropic` | array $diag | bool, dimensionless |
| `newPadic` | int $p, int $val, int $unit, int $prec | Value, dimensionless |
| `errorKind` | int $code | int, dimensionless |
| `errorKindName` | int $code | string, dimensionless |
| `version` | none | string, dimensionless |
| `Int128::fromInt` | int $value | Int128, dimensionless |
| `Int128::fromU64` | int $bits | Int128, dimensionless |

## Functions


### valuation

**Call:** `Padic::valuation(int $p, int|Int128 $n): int`

**In plain words:** Tells you how many times your prime divides a whole number. Use it when you want to know how "p-heavy" a number is.

**Inputs:** `p`: a prime number, up to 2^64. `n`: a whole number, not zero (up to 128 bits).

**Result:** A count of factors, 0 or more.

**It fails when:** `p` is not prime, or `n` is 0 (a count would never end).

**Method:** Divide `n` by `p` again and again and count the divisions.

### rationalValuation

**Call:** `Padic::rationalValuation(int $p, int|Int128 $num, int|Int128 $den): int`

**In plain words:** Tells you how many times your prime divides a fraction. A negative answer means the prime divides the bottom part more often.

**Inputs:** `p`: a prime. `num` and `den`: whole numbers, the top and the bottom of the fraction. Neither may be 0.

**Result:** A whole number, positive, zero or negative.

**It fails when:** `p` is not prime, `den` is 0, or `num` is 0.

**Method:** Count the factors of `p` in `num` and subtract the count for `den`.

### factorialValuation

**Call:** `Padic::factorialValuation(int $p, int $n): int`

**In plain words:** Tells you how many times your prime divides `n!` (1 x 2 x ... x n). You get the answer without building the huge product.

**Inputs:** `p`: a prime. `n`: a whole number from 0 up to 2^64 - 1.

**Result:** A count of factors, 0 or more.

**It fails when:** `p` is not prime.

**Method:** Add `n/p`, `n/p^2`, `n/p^3` and so on, each rounded down (Legendre's formula).

### binomialValuation

**Call:** `Padic::binomialValuation(int $p, int $n, int $k): int`

**In plain words:** Tells you how many times your prime divides "n choose k", the number of ways to pick `k` items from `n`.

**Inputs:** `p`: a prime. `n` and `k`: whole numbers with `k` not larger than `n`.

**Result:** A count of factors, 0 or more.

**It fails when:** `p` is not prime, or `k` is larger than `n`.

**Method:** Take the count for `n!` and subtract the counts for `k!` and `(n-k)!`.

### padicAbs

**Call:** `Padic::padicAbs(int $p, int|Int128 $num, int|Int128 $den): Rational`

**In plain words:** Tells you how "big" a fraction is when you look at it through your prime. A number with many factors of `p` counts as small.

**Inputs:** `p`: a prime. `num` and `den`: whole numbers, the top and bottom of the fraction. `den` may not be 0.

**Result:** An exact fraction `(top, bottom)`. Zero gives `(0, 1)`.

**It fails when:** `p` is not prime, `den` is 0, or the answer does not fit in 128 bits.

**Method:** Find the valuation `v` and return `p` to the power `-v` as a fraction.

### fromInteger

**Call:** `Padic::fromInteger(int $p, int|Int128 $n, int $prec): Value`

**In plain words:** Turns a whole number into a p-adic number. Use it to enter your data.

**Inputs:** `p`: a prime. `n`: a whole number (128 bits). `prec`: how many base-`p` digits to keep, at least 1, and `p^prec` at most 2^62.

**Result:** A p-adic number. The number 0 gives a zero with the stated precision.

**It fails when:** `p` is not prime, `prec` is 0, or `p^prec` is more than 2^62.

**Method:** Reduce `n` modulo `p^prec` and store the digits.

### fromRational

**Call:** `Padic::fromRational(int $p, int|Int128 $num, int|Int128 $den, int $prec): Value`

**In plain words:** Turns a fraction into a p-adic number. Use it when your data is a fraction such as 3/7.

**Inputs:** `p`: a prime. `num` and `den`: whole numbers, the top and bottom. `den` may not be 0. `prec`: digits to keep, at least 1, `p^prec` at most 2^62.

**Result:** A p-adic number.

**It fails when:** `p` is not prime, `den` is 0, `prec` is 0, or `p^prec` is more than 2^62.

**Method:** Divide `num` by `den` using exact modular arithmetic.

### teichmuller

**Call:** `Padic::teichmuller(int $p, int $a, int $prec): Value`

**In plain words:** Gives the "cleanest" p-adic number that has the same last digit as `a`. Use it when you need a root of 1 that matches a residue.

**Inputs:** `p`: a prime. `a`: a whole number from 0 to `p - 1`. `prec`: digits to keep, at least 1, `p^prec` at most 2^62.

**Result:** A p-adic number. Input 0 gives a zero.

**It fails when:** `p` is not prime, `a` is `p` or more, `prec` is 0, or `p^prec` is more than 2^62.

**Method:** Raise `a` to the power `p` again and again until the digits stop changing.

### fromDigits

**Call:** `Padic::fromDigits(int $p, int $val, array $digits): Value`

**In plain words:** Builds a p-adic number from its digits, lowest digit first.

**Inputs:** `p`: a prime. `val`: the power of `p` of the first digit, from -2^30 to 2^30. `digits`: a list of 1 or more digits, each below `p`, with `p^length` at most 2^62.

**Result:** A p-adic number.

**It fails when:** `p` is not prime, `val` is out of range, `digits` is empty, a digit is `p` or more, or there are too many digits. It also fails when the final power is out of range.

**Method:** Sum `digit[i] x p^i`, multiply by `p^val` and store the result in normal form.

### add

**Call:** `Padic::add(Value $a, Value $b): Value`

**In plain words:** Adds two p-adic numbers. The answer is only as exact as the less exact input.

**Inputs:** `a` and `b`: p-adic numbers with the same prime.

**Result:** The sum. It keeps the smaller absolute precision.

**It fails when:** The primes differ, or the result power is out of range (beyond 2^30).

**Method:** Add the aligned digits and cut to the smaller precision.

### sub

**Call:** `Padic::sub(Value $a, Value $b): Value`

**In plain words:** Subtracts one p-adic number from another. A zero answer means only that the two agree to their precision.

**Inputs:** `a` and `b`: p-adic numbers with the same prime.

**Result:** The difference. It keeps the smaller absolute precision.

**It fails when:** The primes differ, or the result power is out of range.

**Method:** Add `a` and the negation of `b`.

### neg

**Call:** `Padic::neg(Value $x): Value`

**In plain words:** Flips the sign of a p-adic number.

**Inputs:** `x`: a p-adic number.

**Result:** The negative of `x`, with the same precision.

**It fails when:** It never fails.

**Method:** Subtract the unit from `p^precision` and keep the valuation.

### mul

**Call:** `Padic::mul(Value $a, Value $b): Value`

**In plain words:** Multiplies two p-adic numbers.

**Inputs:** `a` and `b`: p-adic numbers with the same prime.

**Result:** The product. It keeps the smaller relative precision (number of good digits).

**It fails when:** The primes differ, or the result power is out of range.

**Method:** Multiply the units, add the valuations and cut to the smaller precision.

### div

**Call:** `Padic::div(Value $a, Value $b): Value`

**In plain words:** Divides one p-adic number by another.

**Inputs:** `a` and `b`: p-adic numbers with the same prime. `b` may not be a zero.

**Result:** The quotient. It keeps the smaller relative precision.

**It fails when:** The primes differ, `b` is a zero, or the result power is out of range.

**Method:** Multiply `a` by the inverse of the unit of `b`.

### inverse

**Call:** `Padic::inverse(Value $x): Value`

**In plain words:** Gives `1 / x`. Use it when you need to divide by `x` later.

**Inputs:** `x`: a p-adic number that is not zero.

**Result:** The inverse, with the same relative precision.

**It fails when:** `x` is a zero.

**Method:** Invert the unit modulo `p^precision` and negate the valuation.

### pow

**Call:** `Padic::pow(Value $x, int $e): Value`

**In plain words:** Raises a p-adic number to a whole power. A negative power divides.

**Inputs:** `x`: a p-adic number. `e`: a whole number (64 bits), positive, zero or negative.

**Result:** `x` to the power `e`, with the same relative precision.

**It fails when:** `x` is a zero and `e` is 0 or less, or the result power is out of range.

**Method:** Repeated squaring modulo `p^precision`.

### digits

**Call:** `Padic::digits(Value $x, int $capacity = 62): list<int>`

**In plain words:** Writes the digits of a p-adic number into your list, lowest digit first.

**Inputs:** `x`: a p-adic number. `capacity`: the largest number of digits to return (at most 62).

**Result:** The count of digits written. A zero writes none.

**It fails when:** `capacity` is too small.

**Method:** Read the unit in base `p`.

### toRational

**Call:** `Padic::toRational(Value $x): Rational`

**In plain words:** Finds the small fraction that a p-adic number stands for. Use it to get a readable answer back.

**Inputs:** `x`: a p-adic number with enough digits to hold the fraction.

**Result:** A pair `(top, bottom)` with the bottom above 0.

**It fails when:** No small enough fraction fits the digits, or the numbers do not fit 128 bits.

**Method:** Rational reconstruction: find the fraction whose parts are at most the square root of half the modulus.

### mahlerCoefficients

**Call:** `Padic::mahlerCoefficients(array $values, int $capacity): list<Value>`

**In plain words:** Turns a list of sample values `f(0), f(1), ...` into the Mahler coefficients, which describe a function on whole numbers.

**Inputs:** `values`: 1 to 64 p-adic numbers with one prime. `capacity`: at least the number of entries in the result.

**Result:** The count written (same as the input length).

**It fails when:** `values` is empty, longer than 64, or mixes primes; `capacity` is too small; or a step overflows the power range.

**Method:** Take repeated forward differences.

### mahlerValues

**Call:** `Padic::mahlerValues(array $values, int $capacity): list<Value>`

**In plain words:** Does the reverse of `mahler_coefficients`: it turns the coefficients back into the sample values.

**Inputs:** `coeffs`: 1 to 64 p-adic numbers with one prime. `capacity`: at least the number of entries in the result.

**Result:** The count written.

**It fails when:** `coeffs` is empty, longer than 64, or mixes primes; `capacity` is too small; or a step overflows.

**Method:** Sum with binomial weights, in place.

### moritaGamma

**Call:** `Padic::moritaGamma(Value $x): Value`

**In plain words:** Gives Morita's p-adic gamma function, a smooth stand-in for the factorial on p-adic numbers. It is not the usual gamma function.

**Inputs:** `x`: a p-adic number with a prime up to 2^20, a valuation of 0 or more, and an absolute precision of at least 1.

**Result:** A unit (valuation 0). Its precision is capped near 2^20 residues.

**It fails when:** The prime is above 2^20, the valuation is negative, or the absolute precision is below 1.

**Method:** Multiply the integers below `n` that `p` does not divide, with a sign, and extend by continuity.

### factorialUnit

**Call:** `Padic::factorialUnit(int $p, int $n, int $prec): Value`

**In plain words:** Gives `n!` with all factors of `p` removed. Use it when only the part that `p` does not divide matters.

**Inputs:** `p`: a prime up to 2^20. `n`: a whole number up to 2^64 - 1. `prec`: digits, at least 1, with `p^prec` at most 2^20.

**Result:** A p-adic number with valuation 0 and precision `prec`.

**It fails when:** `p` is not prime or is above 2^20, or `prec` is out of range.

**Method:** Multiply complete blocks of residues modulo `p^prec` and recurse on `n/p`.

### factorialPadic

**Call:** `Padic::factorialPadic(int $p, int $n, int $prec): Value`

**In plain words:** Gives `n!` as a p-adic number, with both the power of `p` and the digits.

**Inputs:** `p`: a prime up to 2^20. `n`: a whole number. `prec`: digits, at least 1, with `p^prec` at most 2^20.

**Result:** A p-adic number with precision `prec`.

**It fails when:** `p` or `prec` is out of range, or the power of `p` in `n!` is above 2^30.

**Method:** Use Legendre's formula for the power and `factorial_unit` for the digits.

### binomialPadic

**Call:** `Padic::binomialPadic(int $p, int $n, int $k, int $prec): Value`

**In plain words:** Gives "n choose k" as a p-adic number.

**Inputs:** `p`: a prime up to 2^20. `n` and `k`: whole numbers with `k` not above `n`. `prec`: digits, at least 1, with `p^prec` at most 2^20.

**Result:** A p-adic number with precision `prec`.

**It fails when:** `p` or `prec` is out of range, `k` is above `n`, or the power of `p` is above 2^30.

**Method:** Divide the factorial units and use the binomial valuation.

### rootsModP

**Call:** `Padic::rootsModP(int $p, array $coeffs, int $capacity): list<int>`

**In plain words:** Finds every whole number from 0 to `p - 1` that makes the polynomial divisible by `p`. These are the starting points for exact roots.

**Inputs:** `p`: a prime up to 2^20. `coeffs`: 1 to 33 whole numbers (64 bits). `capacity`: the largest number of entries in the result (at least the number that the function returns).len() - 1` roots.

**Result:** The count of roots, listed once each in rising order.

**It fails when:** `p` is out of range, `coeffs` is empty or too long, `capacity` is too small, or every coefficient is divisible by `p`.

**Method:** Test every residue.

### henselLift

**Call:** `Padic::henselLift(int $p, array $coeffs, int $a0, int $prec): Value`

**In plain words:** Improves one known root modulo `p` to many digits. Use it when the root is simple (the polynomial is not flat there).

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers. `a0`: the known root, below `p`. `prec`: digits, at least 1, `p^prec` at most 2^62.

**Result:** A p-adic number with absolute precision `prec`.

**It fails when:** `p` is not prime, `coeffs` has a bad length, `a0` is `p` or more, `prec` is out of range, or `a0` is not a simple root.

**Method:** Newton's method modulo `p^prec`.

### henselLiftGeneral

**Call:** `Padic::henselLiftGeneral(int $p, array $coeffs, int $a0, int $k, int $prec): Value`

**In plain words:** Improves a root even when the polynomial is flat at the starting point, if the start is close enough.

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers. `a0`: a start below `p^k`. `k`: the digits of `a0`, with `p^k` at most 2^62. `prec`: digits, at least 1.

**Result:** A p-adic number with absolute precision `prec`.

**It fails when:** An input is out of range, the derivative is 0, the start is not close enough to a root, or the work modulus is above 2^62.

**Method:** Newton's method after dividing out the power of `p` of the derivative.

### simpleRoots

**Call:** `Padic::simpleRoots(int $p, array $coeffs, int $prec, int $capacity): list<Value>`

**In plain words:** Finds every simple root in the p-adic whole numbers, with many digits.

**Inputs:** `p`: a prime up to 2^20. `coeffs`: 1 to 33 whole numbers. `prec`: digits, at least 1, `p^prec` at most 2^62. `capacity`: the largest number of entries in the result (at least the number that the function returns).len() - 1` roots.

**Result:** The count of roots, in order modulo `p`. Double roots are skipped.

**It fails when:** An input is out of range, or every coefficient is divisible by `p`.

**Method:** Find roots modulo `p` and lift each with Newton's method.

### newtonPolygon

**Call:** `Padic::newtonPolygon(int $p, array $coeffs, int $capacity): list<Vertex>`

**In plain words:** Draws the "Newton polygon" of a polynomial: a lower outline that shows how big the roots are.

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers, not all 0. `capacity`: the largest number of entries in the result (at least the number that the function returns).len()` corner points.

**Result:** The count of corner points written. Each is a pair (index, valuation).

**It fails when:** `p` is not prime, `coeffs` is empty, too long or all zero, or `capacity` is too small.

**Method:** Take the lower convex hull of the points (index, valuation of the coefficient).

### rootValuations

**Call:** `Padic::rootValuations(int $p, array $coeffs, int $capacity): list<RootValuation>`

**In plain words:** Tells you the sizes of the roots of a polynomial without finding them.

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers, not all 0. `capacity`: the largest number of entries in the result (at least the number that the function returns).len()` triples.

**Result:** The count of triples (top, bottom, count): a size as a fraction and how many roots have it.

**It fails when:** `p` is not prime, `coeffs` is empty, too long or all zero, or `capacity` is too small.

**Method:** Read the slopes of the Newton polygon.

### rootsInZp

**Call:** `Padic::rootsInZp(int $p, array $coeffs, int $prec, int $capacity): list<Value>`

**In plain words:** Finds every root in the p-adic whole numbers, even double roots.

**Inputs:** `p`: a prime up to 2^20. `coeffs`: 1 to 33 whole numbers, degree at most 32. `prec`: digits, at least 1. `capacity`: the largest number of entries in the result (at least the number that the function returns).

**Result:** The count of roots found.

**It fails when:** An input is out of range, every coefficient is divisible by `p`, a repeated root cannot be resolved, or the work modulus is above 2^62.

**Method:** Search digit by digit and lift each branch.

### sqrt

**Call:** `Padic::sqrt(Value $x): Value`

**In plain words:** Finds a square root of a p-adic number, if one exists.

**Inputs:** `x`: a p-adic number. For prime 2, it needs at least 3 good digits.

**Result:** A root. For odd primes it keeps the precision. For prime 2 it loses one digit.

**It fails when:** `x` has an odd valuation, its unit is not a square, or (prime 2) it has fewer than 3 good digits.

**Method:** Newton's method on the unit, then halve the valuation.

### isSquare

**Call:** `Padic::isSquare(Value $x): bool`

**In plain words:** Tells you whether a p-adic number has a square root. Use it when you do not need the root itself.

**Inputs:** `x`: a p-adic number. For prime 2, it needs at least 3 good digits.

**Result:** `true` or `false`. A zero gives `true`.

**It fails when:** Prime 2 with an even valuation and fewer than 3 good digits.

**Method:** Check that the valuation is even and the unit is a square.

### hilbertSymbol

**Call:** `Padic::hilbertSymbol(Value $a, Value $b): int`

**In plain words:** Gives the Hilbert symbol of two numbers: `1` if `a x^2 + b y^2 = 1` can be solved, `-1` if not.

**Inputs:** `a` and `b`: nonzero p-adic numbers with the same prime. For prime 2, each needs at least 3 good digits.

**Result:** `1` or `-1`.

**It fails when:** The primes differ, a number is zero, or prime 2 has too few digits.

**Method:** Use the standard formula with Legendre symbols.

### squareClass

**Call:** `Padic::squareClass(Value $x): Int128`

**In plain words:** Sorts a number into its "square class": two numbers share a class when one is the other times a square.

**Inputs:** `x`: a nonzero p-adic number. For prime 2, it needs at least 3 good digits.

**Result:** A small whole number that stands for the class.

**It fails when:** `x` is a zero, or prime 2 has too few digits.

**Method:** Look at the valuation and the unit modulo 8 (prime 2) or the residue (odd prime).

### formDiscriminant

**Call:** `Padic::formDiscriminant(array $diag): Int128`

**In plain words:** Gives the square class of the product of the numbers on the diagonal of a quadratic form.

**Inputs:** `diag`: 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits.

**Result:** A small whole number (the class).

**It fails when:** `diag` is empty, too long or mixes primes; an entry is zero or has too few digits; or the product is out of range.

**Method:** Multiply the entries and take the square class.

### hasseInvariant

**Call:** `Padic::hasseInvariant(array $diag): int`

**In plain words:** Gives a sign that, with the discriminant, tells quadratic forms apart.

**Inputs:** `diag`: 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits.

**Result:** `1` or `-1`.

**It fails when:** `diag` is empty, too long or mixes primes, or an entry is zero or has too few digits.

**Method:** Multiply the Hilbert symbols of all pairs of entries.

### isIsotropic

**Call:** `Padic::isIsotropic(array $diag): bool`

**In plain words:** Tells you whether a quadratic form can be zero for some input that is not all zeros.

**Inputs:** `diag`: 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits.

**Result:** `true` or `false`.

**It fails when:** `diag` is empty, too long or mixes primes, an entry is zero or has too few digits, or the determinant is out of range.

**Method:** Use the size of the form, the discriminant and the Hasse invariant.

### log

**Call:** `Padic::log(Value $x): Value`

**In plain words:** Gives the p-adic logarithm of a number. Use it to turn products into sums.

**Inputs:** `x`: a p-adic number that is not zero.

**Result:** A p-adic number known to the relative precision of `x`.

**It fails when:** `x` is a zero.

**Method:** Use the series on the unit part. The factors `p` and `-1` give 0.

### exp

**Call:** `Padic::exp(Value $x): Value`

**In plain words:** Gives the p-adic exponential of a number that is small enough to converge.

**Inputs:** `x`: a p-adic number with valuation at least 1 (at least 2 for prime 2). A zero needs the same bound.

**Result:** A unit. Its precision is the smaller of the input precision and the most that fits in 2^62.

**It fails when:** `x` is outside the range where the series converges.

**Method:** Sum the series `x^k / k!`.

### principalUnit

**Call:** `Padic::principalUnit(Value $x): Value`

**In plain words:** Strips the power of `p` and the root-of-1 factor from a number, and leaves the part that is close to 1.

**Inputs:** `x`: a p-adic number that is not zero.

**Result:** A number that is 1 modulo `p` (modulo 4 for prime 2).

**It fails when:** `x` is a zero.

**Method:** Divide by the Teichmuller factor of the unit.

### unitPower

**Call:** `Padic::unitPower(Value $x, Value $a): Value`

**In plain words:** Raises a number that is close to 1 to a p-adic power, not just a whole power.

**Inputs:** `x`: a unit that is 1 modulo `p` (modulo 4 for prime 2). `a`: a p-adic number with the same prime and valuation 0 or more.

**Result:** A p-adic number.

**It fails when:** `x` is not close to 1, `a` has a negative valuation, or the primes differ.

**Method:** Raise `x` to a whole power that agrees with `a` to the needed digits.

### principalRoot

**Call:** `Padic::principalRoot(Value $x, int $n): Value`

**In plain words:** Finds the n-th root of a number that is close to 1.

**Inputs:** `x`: a unit that is 1 modulo `p` (modulo 4 for prime 2). `n`: a whole number from 1 up, not divisible by `p`.

**Result:** The one root that is also close to 1.

**It fails when:** `x` is a zero or not close to 1, or `n` is 0 or divisible by `p`.

**Method:** Raise `x` to the inverse of `n` modulo `p^precision`.

### nthRootCount

**Call:** `Padic::nthRootCount(int $p, int $n): int`

**In plain words:** Counts how many n-th roots of 1 exist in the p-adic numbers.

**Inputs:** `p`: a prime up to 2^20. `n`: a whole number from 1 up, not divisible by `p`.

**Result:** A count. It is the greatest common divisor of `n` and `p - 1` (1 for prime 2).

**It fails when:** `p` is not prime or is above 2^20, or `n` is 0 or divisible by `p`.

**Method:** Compute the greatest common divisor.

### isNthPower

**Call:** `Padic::isNthPower(Value $x, int $n): bool`

**In plain words:** Tells you whether a number is an n-th power.

**Inputs:** `x`: a p-adic number that is not zero. The prime is at most 2^20. `n`: a whole number from 1 up, not divisible by the prime.

**Result:** `true` or `false`.

**It fails when:** `x` is a zero, the prime is above 2^20, or `n` is 0 or divisible by the prime.

**Method:** Check that `n` divides the valuation and that the residue is an n-th power.

### nthRoot

**Call:** `Padic::nthRoot(Value $x, int $n): Value`

**In plain words:** Finds an n-th root of a number, when one exists.

**Inputs:** `x`: a p-adic number that is not zero, with a valuation that `n` divides. The prime is at most 2^20. `n`: a whole number from 1 up, not divisible by the prime.

**Result:** A root with the relative precision of `x`.

**It fails when:** `x` is a zero or not an n-th power, the prime is above 2^20, or `n` is 0 or divisible by the prime.

**Method:** Take the root of the residue, then lift it with Newton's method.

### zero

**Call:** `Padic::zero(int $p, int $absolutePrecision): Value`

**In plain words:** Builds a zero that is known only up to a power of `p`, written `O(p^a)`.

**Inputs:** `p`: a prime. `absolute_precision`: a whole number from -2^30 to 2^30.

**Result:** A zero with that precision.

**It fails when:** `p` is not prime, or the precision is out of range.

**Method:** Store the zero with no digits.

### valuation

**Call:** `Padic::valuation(int $p, int|Int128 $n): int`

**In plain words:** Reads the power of `p` that stands in front of the digits. For a zero it gives the power of the error term.

**Inputs:** None (called on a value).

**Result:** A whole number.

**It fails when:** It never fails.

**Method:** Return the stored valuation.

### zero

**Call:** `Padic::zero(int $p, int $absolutePrecision): Value`.
Return zero known modulo `p^absolutePrecision`. The precision is a base-p exponent.

### errorKind

**Call:** `Padic::errorKind(int $code): int`. Map an encoded C failure code to its kind number (1 to 5).
Use `PadicException::$kind` for failures from PHP calls. Code 0 is not a failure;
this method gives 5 (`UnknownError`) for it.

### errorKindName

**Call:** `Padic::errorKindName(int $code): string`. Copy the C error category name.

### version

**Call:** `Padic::version(): string`. Return the C library version string.

### newPadic

**Call:** `Padic::newPadic(int $p, int $val, int $unit, int $prec): Value`.
Check a p-adic record with the C library and return it. Inputs are dimensionless; `prec` counts base-p digits.
An invalid normal form throws `PadicException`.

### Int128::fromInt

**Call:** `Int128::fromInt(int $value): Int128`. Sign-extend a PHP integer to 128 bits.

### Int128::fromU64

**Call:** `Int128::fromU64(int $bits): Int128`. Zero-extend raw unsigned 64-bit bits to 128 bits.

## C name exceptions

- `rm_padic_new`: the PHP method is `newPadic`, because `new` is a PHP keyword.
- `rm_padic_int128_from_i64` and `rm_padic_int128_from_u64` are C inline helpers. The PHP methods are `Int128::fromInt` and `Int128::fromU64`.

Every other C function has a PHP method with the lowerCamelCase name, after the removal of `rm_padic_`.
The list `php/not-in-this-package.tsv` holds only the two inline helpers: no other C function is missing.

## Release notes

No release yet. The package is not on a package index.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
