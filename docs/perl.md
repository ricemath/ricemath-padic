# Math::RiceMath::Padic, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-padic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-padic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-padic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-padic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-padic/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-padic/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-padic/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-padic/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#vb)

`ricemath-padic` is a library for a kind of number called a p-adic number. A p-adic number is a way to look at whole numbers and fractions through one prime number `p`. Two numbers are "close" when their difference is divisible by many factors of `p`. The library keeps an exact count of the digits that you know, so the answer never claims more than the data supports. People use it in number theory and computer algebra. Example: you want a square root of 2 that works modulo 7, then modulo 49, then modulo 343. The library finds the root 3 modulo 7 and improves it to as many digits as you ask for. All results are exact.

## Install

Install the Perl module `Math::RiceMath::Padic` from CPAN with `cpanm`:

```sh
cpanm Math::RiceMath::Padic
```

The module page is at <https://metacpan.org/pod/Math::RiceMath::Padic>.

To build version 0.1.2 from a checkout instead, read the steps below.

- **Perl:** version 5.20 or newer.
- **Platforms:** any platform where Perl runs. The module is plain Perl. It needs no compiler and no other library, only the Perl core modules.
- **Test tools (optional):** `make` and the core test module `Test2::V0`.

To run a program without installing, point Perl at the `perl/lib` folder of the checkout:

```sh
perl -Iperl/lib perl/examples/example.pl
```

To install into your home folder:

```sh
cd perl
perl Makefile.PL
make
make test
make install INSTALL_BASE="$HOME/perl5"
```

Then set `PERL5LIB` to the folder `$HOME/perl5/lib/perl5`.

Import line: `use Math::RiceMath::Padic ();` loads all modules. Or load only the module that you need, for example `use Math::RiceMath::Padic::Valuation qw(valuation);`.

## Quick start

This program makes the p-adic number 1/3 for the prime 5, shows its digits, and catches an error. It prints the text below it.

```perl
package main;
use strict;
use warnings;
use Carp                             qw(croak);
use Math::RiceMath::Padic::Convert   qw(from_rational);
use Math::RiceMath::Padic::Expansion qw(digits to_rational);
use Math::RiceMath::Padic::Valuation qw(valuation);
use Math::RiceMath::Padic::Hensel    qw(hensel_lift);

my $x = from_rational( 5, 1, 3, 4 );
printf "1/3 in Q_5: valuation=%d unit=%d precision=%d\n", $x->valuation, $x->unit, $x->precision;
my @digits = (0) x $x->precision;
digits( $x, \@digits );
printf "digits (lowest first): %s\n", join q{ }, @digits;
my ( $num, $den ) = to_rational($x);
printf "reconstructed: %s/%s\n", $num, $den;
printf "v_5(250): %d\n", valuation( 5, 250 );
my $root = hensel_lift( 5, [ -1, 0, 1 ], 1, 4 );
printf "lift of x^2 - 1: unit=%d precision=%d\n", $root->unit, $root->precision;

my $succeeded = eval { valuation( 5, 0 ); 1 };
my $error     = $@;
if ( !$succeeded && ref $error && $error->isa('Math::RiceMath::Padic::Error::NoValue') ) {
    printf "caught: %s\n", $error->kind;
}
else {
    croak 'expected a NoValue error';
}

1;
```

<!-- expected output of perl/examples/example.pl -->

```text
1/3 in Q_5: valuation=0 unit=417 precision=4
digits (lowest first): 2 3 1 3
reconstructed: 1/3
v_5(250): 3
lift of x^2 - 1: unit=1 precision=4
caught: NoValue
```

This program shows an error. The number 4 is not a prime number, so the call throws an error object. The program catches it with `eval`.

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Convert qw(from_integer);

my $ok    = eval { from_integer( 4, 10, 3 ); 1 };    # 4 is not a prime number
my $error = $@;
if ( !$ok && ref $error ) {
    printf "%s: %s\n", $error->kind, $error->reason;
}
```

Output:

```text
InvalidInput: must be a prime
```

## Functions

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

Some Perl names are also Perl built-ins. Call `sqrt`, `log` and `exp` with the full module name. The subtraction function is named `sub_`. A function that fills a buffer gives you a count. Entries after that count are not results.

| Function | Module | In one line |
|---|---|---|
| [`valuation`](#valuation) | `Valuation` | Tells you how many times your prime divides a whole number. |
| [`rational_valuation`](#rational_valuation) | `Valuation` | Tells you how many times your prime divides a fraction. |
| [`factorial_valuation`](#factorial_valuation) | `Valuation` | Tells you how many times your prime divides `n!` (1 x 2 x . |
| [`binomial_valuation`](#binomial_valuation) | `Valuation` | Tells you how many times your prime divides "n choose k", the number of ways to pick `k` items from `n`. |
| [`padic_abs`](#padic_abs) | `Valuation` | Tells you how "big" a fraction is when you look at it through your prime. |
| [`from_integer`](#from_integer) | `Convert` | Turns a whole number into a p-adic number. |
| [`from_rational`](#from_rational) | `Convert` | Turns a fraction into a p-adic number. |
| [`teichmuller`](#teichmuller) | `Roots` | Gives the "cleanest" p-adic number that has the same last digit as `a`. |
| [`from_digits`](#from_digits) | `Expansion` | Builds a p-adic number from its digits, lowest digit first. |
| [`add`](#add) | `Arith` | Adds two p-adic numbers. |
| [`sub_`](#sub_) | `Arith` | Subtracts one p-adic number from another. |
| [`neg`](#neg) | `Arith` | Flips the sign of a p-adic number. |
| [`mul`](#mul) | `Arith` | Multiplies two p-adic numbers. |
| [`div`](#div) | `Arith` | Divides one p-adic number by another. |
| [`inverse`](#inverse) | `Arith` | Gives `1 / x`. |
| [`pow`](#pow) | `Arith` | Raises a p-adic number to a whole power. |
| [`digits`](#digits) | `Expansion` | Writes the digits of a p-adic number into your list, lowest digit first. |
| [`to_rational`](#to_rational) | `Expansion` | Finds the small fraction that a p-adic number stands for. |
| [`mahler_coefficients`](#mahler_coefficients) | `Expansion` | Turns a list of sample values `f(0), f(1), ...` into the Mahler coefficients, which describe a function on whole numbers. |
| [`mahler_values`](#mahler_values) | `Expansion` | Does the reverse of `mahler_coefficients`: it turns the coefficients back into the sample values. |
| [`morita_gamma`](#morita_gamma) | `Gamma` | Gives Morita's p-adic gamma function, a smooth stand-in for the factorial on p-adic numbers. |
| [`factorial_unit`](#factorial_unit) | `Gamma` | Gives `n!` with all factors of `p` removed. |
| [`factorial_padic`](#factorial_padic) | `Gamma` | Gives `n!` as a p-adic number, with both the power of `p` and the digits. |
| [`binomial_padic`](#binomial_padic) | `Gamma` | Gives "n choose k" as a p-adic number. |
| [`roots_mod_p`](#roots_mod_p) | `Hensel` | Finds every whole number from 0 to `p - 1` that makes the polynomial divisible by `p`. |
| [`hensel_lift`](#hensel_lift) | `Hensel` | Improves one known root modulo `p` to many digits. |
| [`hensel_lift_general`](#hensel_lift_general) | `Hensel` | Improves a root even when the polynomial is flat at the starting point, if the start is close enough. |
| [`simple_roots`](#simple_roots) | `Hensel` | Finds every simple root in the p-adic whole numbers, with many digits. |
| [`newton_polygon`](#newton_polygon) | `Hensel` | Draws the "Newton polygon" of a polynomial: a lower outline that shows how big the roots are. |
| [`root_valuations`](#root_valuations) | `Hensel` | Tells you the sizes of the roots of a polynomial without finding them. |
| [`roots_in_zp`](#roots_in_zp) | `Hensel` | Finds every root in the p-adic whole numbers, even double roots. |
| [`sqrt`](#sqrt) | `Roots` | Finds a square root of a p-adic number, if one exists. |
| [`is_square`](#is_square) | `Roots` | Tells you whether a p-adic number has a square root. |
| [`hilbert_symbol`](#hilbert_symbol) | `Roots` | Gives the Hilbert symbol of two numbers: `1` if `a x^2 + b y^2 = 1` can be solved, `-1` if not. |
| [`square_class`](#square_class) | `Roots` | Sorts a number into its "square class": two numbers share a class when one is the other times a square. |
| [`form_discriminant`](#form_discriminant) | `Roots` | Gives the square class of the product of the numbers on the diagonal of a quadratic form. |
| [`hasse_invariant`](#hasse_invariant) | `Roots` | Gives a sign that, with the discriminant, tells quadratic forms apart. |
| [`is_isotropic`](#is_isotropic) | `Roots` | Tells you whether a quadratic form can be zero for some input that is not all zeros. |
| [`log`](#log) | `Logexp` | Gives the p-adic logarithm of a number. |
| [`exp`](#exp) | `Logexp` | Gives the p-adic exponential of a number that is small enough to converge. |
| [`principal_unit`](#principal_unit) | `Logexp` | Strips the power of `p` and the root-of-1 factor from a number, and leaves the part that is close to 1. |
| [`unit_power`](#unit_power) | `Logexp` | Raises a number that is close to 1 to a p-adic power, not just a whole power. |
| [`principal_root`](#principal_root) | `Logexp` | Finds the n-th root of a number that is close to 1. |
| [`nth_root_count`](#nth_root_count) | `Logexp` | Counts how many n-th roots of 1 exist in the p-adic numbers. |
| [`is_nth_power`](#is_nth_power) | `Logexp` | Tells you whether a number is an n-th power. |
| [`nth_root`](#nth_root) | `Logexp` | Finds an n-th root of a number, when one exists. |
| [`new`](#new) | `Padic (methods)` | Builds a p-adic number when you already know its valuation, its unit and its precision. |
| [`zero`](#zero) | `Padic (methods)` | Builds a zero that is known only up to a power of `p`, written `O(p^a)`. |
| [`prime`](#prime) | `Padic (methods)` | Reads the prime of a p-adic number. |
| [`valuation`](#valuation-1) | `Padic (methods)` | Reads the power of `p` that stands in front of the digits. |
| [`unit`](#unit) | `Padic (methods)` | Reads the digits of the number as one whole number, with no factor of `p`. |
| [`precision`](#precision) | `Padic (methods)` | Tells you how many digits are known. |
| [`absolute_precision`](#absolute_precision) | `Padic (methods)` | Tells you the power of `p` at which the number stops being known. |
| [`is_zero`](#is_zero) | `Padic (methods)` | Tells you whether the number is a zero (only known to be small). |

**Size of a number (valuation)**

### `valuation`

- **In plain words:** Tells you how many times your prime divides a whole number. Use it when you want to know how "p-heavy" a number is.
- **Call:** `valuation($p, $n)`, from the module `Math::RiceMath::Padic::Valuation`. Import it with `use Math::RiceMath::Padic::Valuation qw(valuation);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | integer | none (prime) | a prime number, up to 2^64. |
| `n` | integer or decimal string | none | a whole number, not zero (up to 128 bits). |

- **Result:** integer (count of factors). A count of factors, 0 or more.
- **Errors:** `p` is not prime, or `n` is 0 (a count would never end). Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Valuation qw(valuation);

print valuation(5, 250), "\n";
```

Output:

```text
3
```

- **Method:** Divide `n` by `p` again and again and count the divisions.

### `rational_valuation`

- **In plain words:** Tells you how many times your prime divides a fraction. A negative answer means the prime divides the bottom part more often.
- **Call:** `rational_valuation($p, $num, $den)`, from the module `Math::RiceMath::Padic::Valuation`. Import it with `use Math::RiceMath::Padic::Valuation qw(rational_valuation);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | integer | none (prime) | a prime. |
| `num` | integer or decimal string | none | whole numbers, the top and the bottom of the fraction. Neither may be 0. |
| `den` | integer or decimal string | none | whole numbers, the top and the bottom of the fraction. Neither may be 0. |

- **Result:** integer (may be negative). A whole number, positive, zero or negative.
- **Errors:** `p` is not prime, `den` is 0, or `num` is 0. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Valuation qw(rational_valuation);

print rational_valuation(5, 3, 250), "\n";
```

Output:

```text
-3
```

- **Method:** Count the factors of `p` in `num` and subtract the count for `den`.

### `factorial_valuation`

- **In plain words:** Tells you how many times your prime divides `n!` (1 x 2 x ... x n). You get the answer without building the huge product.
- **Call:** `factorial_valuation($p, $n)`, from the module `Math::RiceMath::Padic::Valuation`. Import it with `use Math::RiceMath::Padic::Valuation qw(factorial_valuation);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | integer | none (prime) | a prime. |
| `n` | integer or decimal string | none | a whole number from 0 up to 2^64 - 1. |

- **Result:** Math::BigInt. A count of factors, 0 or more.
- **Errors:** `p` is not prime. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Valuation qw(factorial_valuation);

print factorial_valuation(5, 100), "\n";
```

Output:

```text
24
```

- **Method:** Add `n/p`, `n/p^2`, `n/p^3` and so on, each rounded down (Legendre's formula).

### `binomial_valuation`

- **In plain words:** Tells you how many times your prime divides "n choose k", the number of ways to pick `k` items from `n`.
- **Call:** `binomial_valuation($p, $n, $k)`, from the module `Math::RiceMath::Padic::Valuation`. Import it with `use Math::RiceMath::Padic::Valuation qw(binomial_valuation);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | integer | none (prime) | a prime. |
| `n` | integer or decimal string | none | whole numbers with `k` not larger than `n`. |
| `k` | integer or decimal string | none | whole numbers with `k` not larger than `n`. |

- **Result:** Math::BigInt. A count of factors, 0 or more.
- **Errors:** `p` is not prime, or `k` is larger than `n`. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Valuation qw(binomial_valuation);

print binomial_valuation(5, 100, 50), "\n";
```

Output:

```text
0
```

- **Method:** Take the count for `n!` and subtract the counts for `k!` and `(n-k)!`.

### `padic_abs`

- **In plain words:** Tells you how "big" a fraction is when you look at it through your prime. A number with many factors of `p` counts as small.
- **Call:** `padic_abs($p, $num, $den)`, from the module `Math::RiceMath::Padic::Valuation`. Import it with `use Math::RiceMath::Padic::Valuation qw(padic_abs);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | integer | none (prime) | a prime. |
| `num` | integer or decimal string | none | whole numbers, the top and bottom of the fraction. |
| `den` | integer or decimal string | none | whole numbers, the top and bottom of the fraction. |

- **Result:** array reference [numerator, denominator]. An exact fraction `(top, bottom)`. Zero gives `(0, 1)`.
- **Errors:** `p` is not prime, `den` is 0, or the answer does not fit in 128 bits. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Valuation qw(padic_abs);

my $r = padic_abs(5, 3, 250);
print "$r->[0]/$r->[1]\n";
```

Output:

```text
125/1
```

- **Method:** Find the valuation `v` and return `p` to the power `-v` as a fraction.

**Making p-adic numbers**

### `from_integer`

- **In plain words:** Turns a whole number into a p-adic number. Use it to enter your data.
- **Call:** `from_integer($p, $n, $prec)`, from the module `Math::RiceMath::Padic::Convert`. Import it with `use Math::RiceMath::Padic::Convert qw(from_integer);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | integer | none (prime) | a prime. |
| `n` | integer or decimal string | none | a whole number (128 bits). |
| `prec` | integer | base-p digits | how many base-`p` digits to keep, at least 1, and `p^prec` at most 2^62. |

- **Result:** value object. A p-adic number. The number 0 gives a zero with the stated precision.
- **Errors:** `p` is not prime, `prec` is 0, or `p^prec` is more than 2^62. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Convert qw(from_integer);

my $x = from_integer(5, 77, 4);
print $x->valuation, q{ }, $x->unit, q{ }, $x->precision, "\n";
```

Output:

```text
0 77 4
```

- **Method:** Reduce `n` modulo `p^prec` and store the digits.

### `from_rational`

- **In plain words:** Turns a fraction into a p-adic number. Use it when your data is a fraction such as 3/7.
- **Call:** `from_rational($p, $num, $den, $prec)`, from the module `Math::RiceMath::Padic::Convert`. Import it with `use Math::RiceMath::Padic::Convert qw(from_rational);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | integer | none (prime) | a prime. |
| `num` | integer or decimal string | none | whole numbers, the top and bottom. |
| `den` | integer or decimal string | none | whole numbers, the top and bottom. |
| `prec` | integer | base-p digits | digits to keep, at least 1, `p^prec` at most 2^62. |

- **Result:** value object. A p-adic number.
- **Errors:** `p` is not prime, `den` is 0, `prec` is 0, or `p^prec` is more than 2^62. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Convert qw(from_rational);

my $x = from_rational(5, 1, 3, 4);
print $x->valuation, q{ }, $x->unit, q{ }, $x->precision, "\n";
```

Output:

```text
0 417 4
```

- **Method:** Divide `num` by `den` using exact modular arithmetic.

### `teichmuller`

- **In plain words:** Gives the "cleanest" p-adic number that has the same last digit as `a`. Use it when you need a root of 1 that matches a residue.
- **Call:** `teichmuller($p, $a, $prec)`, from the module `Math::RiceMath::Padic::Roots`. Import it with `use Math::RiceMath::Padic::Roots qw(teichmuller);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | integer | none (prime) | a prime. |
| `a` | integer | residue | a whole number from 0 to `p - 1`. |
| `prec` | integer | base-p digits | digits to keep, at least 1, `p^prec` at most 2^62. |

- **Result:** value object. A p-adic number. Input 0 gives a zero.
- **Errors:** `p` is not prime, `a` is `p` or more, `prec` is 0, or `p^prec` is more than 2^62. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Roots qw(teichmuller);

my $t = teichmuller(5, 2, 4);
print $t->unit, q{ }, $t->precision, "\n";
```

Output:

```text
182 4
```

- **Method:** Raise `a` to the power `p` again and again until the digits stop changing.

### `from_digits`

- **In plain words:** Builds a p-adic number from its digits, lowest digit first.
- **Call:** `from_digits($p, $val, \@digits)`, from the module `Math::RiceMath::Padic::Expansion`. Import it with `use Math::RiceMath::Padic::Expansion qw(from_digits);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | integer | none (prime) | a prime. |
| `val` | integer | power of p | the power of `p` of the first digit, from -2^30 to 2^30. |
| `digits` | array reference of integers | base-p digits, lowest first | a list of 1 or more digits, each below `p`, with `p^length` at most 2^62. |

- **Result:** value object. A p-adic number.
- **Errors:** `p` is not prime, `val` is out of range, `digits` is empty, a digit is `p` or more, or there are too many digits. It also fails when the final power is out of range. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Expansion qw(from_digits);

my $x = from_digits(5, 0, [2, 3, 1, 3]);
print $x->unit, q{ }, $x->precision, "\n";
```

Output:

```text
417 4
```

- **Method:** Sum `digit[i] x p^i`, multiply by `p^val` and store the result in normal form.

**Doing arithmetic**

### `add`

- **In plain words:** Adds two p-adic numbers. The answer is only as exact as the less exact input.
- **Call:** `add($a, $b)`, from the module `Math::RiceMath::Padic::Arith`. Import it with `use Math::RiceMath::Padic::Arith qw(add);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `a` | value object | none | p-adic numbers with the same prime. |
| `b` | value object | none | p-adic numbers with the same prime. |

- **Result:** value object. The sum. It keeps the smaller absolute precision.
- **Errors:** The primes differ, or the result power is out of range (beyond 2^30). Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Convert qw(from_integer from_rational);
use Math::RiceMath::Padic::Arith qw(add);

my $x = from_rational(5, 1, 3, 4);
my $s = add($x, from_integer(5, 1, 4));
print $s->unit, q{ }, $s->precision, "\n";
```

Output:

```text
418 4
```

- **Method:** Add the aligned digits and cut to the smaller precision.

### `sub_`

- **In plain words:** Subtracts one p-adic number from another. A zero answer means only that the two agree to their precision.
- **Call:** `sub_($a, $b)`, from the module `Math::RiceMath::Padic::Arith`. Import it with `use Math::RiceMath::Padic::Arith qw(sub_);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `a` | value object | none | p-adic numbers with the same prime. |
| `b` | value object | none | p-adic numbers with the same prime. |

- **Result:** value object. The difference. It keeps the smaller absolute precision.
- **Errors:** The primes differ, or the result power is out of range. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Convert qw(from_integer from_rational);
use Math::RiceMath::Padic::Arith qw(sub_);

my $x = from_rational(5, 1, 3, 4);
my $s = sub_($x, from_integer(5, 1, 4));
print $s->unit, q{ }, $s->precision, "\n";
```

Output:

```text
416 4
```

- **Method:** Add `a` and the negation of `b`.

### `neg`

- **In plain words:** Flips the sign of a p-adic number.
- **Call:** `neg($x)`, from the module `Math::RiceMath::Padic::Arith`. Import it with `use Math::RiceMath::Padic::Arith qw(neg);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | value object | none | a p-adic number. |

- **Result:** value object. The negative of `x`, with the same precision.
- **Errors:** It never fails. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Convert qw(from_rational);
use Math::RiceMath::Padic::Arith qw(neg);

my $x = from_rational(5, 1, 3, 4);
my $n = neg($x);
print $n->unit, q{ }, $n->precision, "\n";
```

Output:

```text
208 4
```

- **Method:** Subtract the unit from `p^precision` and keep the valuation.

### `mul`

- **In plain words:** Multiplies two p-adic numbers.
- **Call:** `mul($a, $b)`, from the module `Math::RiceMath::Padic::Arith`. Import it with `use Math::RiceMath::Padic::Arith qw(mul);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `a` | value object | none | p-adic numbers with the same prime. |
| `b` | value object | none | p-adic numbers with the same prime. |

- **Result:** value object. The product. It keeps the smaller relative precision (number of good digits).
- **Errors:** The primes differ, or the result power is out of range. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Convert qw(from_integer from_rational);
use Math::RiceMath::Padic::Arith qw(mul);

my $x = from_rational(5, 1, 3, 4);
my $m = mul($x, from_integer(5, 3, 4));
print $m->unit, q{ }, $m->precision, "\n";
```

Output:

```text
1 4
```

- **Method:** Multiply the units, add the valuations and cut to the smaller precision.

### `div`

- **In plain words:** Divides one p-adic number by another.
- **Call:** `div($a, $b)`, from the module `Math::RiceMath::Padic::Arith`. Import it with `use Math::RiceMath::Padic::Arith qw(div);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `a` | value object | none | p-adic numbers with the same prime. |
| `b` | value object | none | p-adic numbers with the same prime. |

- **Result:** value object. The quotient. It keeps the smaller relative precision.
- **Errors:** The primes differ, `b` is a zero, or the result power is out of range. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Convert qw(from_integer from_rational);
use Math::RiceMath::Padic::Arith qw(div);

my $x = from_rational(5, 1, 3, 4);
my $q = div($x, from_integer(5, 2, 4));
print $q->unit, q{ }, $q->precision, "\n";
```

Output:

```text
521 4
```

- **Method:** Multiply `a` by the inverse of the unit of `b`.

### `inverse`

- **In plain words:** Gives `1 / x`. Use it when you need to divide by `x` later.
- **Call:** `inverse($x)`, from the module `Math::RiceMath::Padic::Arith`. Import it with `use Math::RiceMath::Padic::Arith qw(inverse);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | value object | none | a p-adic number that is not zero. |

- **Result:** value object. The inverse, with the same relative precision.
- **Errors:** `x` is a zero. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Convert qw(from_rational);
use Math::RiceMath::Padic::Arith qw(inverse);

my $x = from_rational(5, 1, 3, 4);
my $i = inverse($x);
print $i->unit, q{ }, $i->precision, "\n";
```

Output:

```text
3 4
```

- **Method:** Invert the unit modulo `p^precision` and negate the valuation.

### `pow`

- **In plain words:** Raises a p-adic number to a whole power. A negative power divides.
- **Call:** `pow($x, $e)`, from the module `Math::RiceMath::Padic::Arith`. Import it with `use Math::RiceMath::Padic::Arith qw(pow);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | value object | none | a p-adic number. |
| `e` | integer | none | a whole number (64 bits), positive, zero or negative. |

- **Result:** value object. `x` to the power `e`, with the same relative precision.
- **Errors:** `x` is a zero and `e` is 0 or less, or the result power is out of range. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Convert qw(from_rational);
use Math::RiceMath::Padic::Arith qw(pow);

my $x = from_rational(5, 1, 3, 4);
my $r = pow($x, 3);
print $r->unit, q{ }, $r->precision, "\n";
```

Output:

```text
463 4
```

- **Method:** Repeated squaring modulo `p^precision`.

**Digits and fractions**

### `digits`

- **In plain words:** Writes the digits of a p-adic number into your list, lowest digit first.
- **Call:** `digits($x, \@out)`, from the module `Math::RiceMath::Padic::Expansion`. Import it with `use Math::RiceMath::Padic::Expansion qw(digits);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | value object | none | a p-adic number. |
| `out` | array reference | at least x->precision entries | a list with room for at least `$x->precision` digits (at most 62). |

- **Result:** integer (count written). The count of digits written. A zero writes none.
- **Errors:** `out` is too short. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Convert qw(from_rational);
use Math::RiceMath::Padic::Expansion qw(digits);

my $x = from_rational(5, 1, 3, 4);
my @out = (0) x $x->precision;
my $n = digits($x, \@out);
print "$n: @out\n";
```

Output:

```text
4: 2 3 1 3
```

- **Method:** Read the unit in base `p`.

### `to_rational`

- **In plain words:** Finds the small fraction that a p-adic number stands for. Use it to get a readable answer back.
- **Call:** `to_rational($x)`, from the module `Math::RiceMath::Padic::Expansion`. Import it with `use Math::RiceMath::Padic::Expansion qw(to_rational);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | value object | none | a p-adic number with enough digits to hold the fraction. |

- **Result:** list of two Math::BigInt objects (numerator, denominator). A pair `(top, bottom)` with the bottom above 0.
- **Errors:** No small enough fraction fits the digits, or the numbers do not fit 128 bits. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Convert qw(from_rational);
use Math::RiceMath::Padic::Expansion qw(to_rational);

my $x = from_rational(5, 1, 3, 4);
my ($n, $d) = to_rational($x);
print "$n/$d\n";
```

Output:

```text
1/3
```

- **Method:** Rational reconstruction: find the fraction whose parts are at most the square root of half the modulus.

### `mahler_coefficients`

- **In plain words:** Turns a list of sample values `f(0), f(1), ...` into the Mahler coefficients, which describe a function on whole numbers.
- **Call:** `mahler_coefficients(\@values, \@out)`, from the module `Math::RiceMath::Padic::Expansion`. Import it with `use Math::RiceMath::Padic::Expansion qw(mahler_coefficients);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `values` | array reference of value objects | 1 to 64 entries | 1 to 64 p-adic numbers with one prime. |
| `out` | array reference | at least as many entries as values | a list at least as long. |

- **Result:** integer (count written). The count written (same as the input length).
- **Errors:** `values` is empty, longer than 64, or mixes primes; `out` is too short; or a step overflows the power range. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Convert qw(from_integer);
use Math::RiceMath::Padic::Expansion qw(mahler_coefficients);

my @v = map { from_integer(5, $_ * $_, 4) } 0 .. 3;
my @out = (0) x 4;
my $n = mahler_coefficients(\@v, \@out);
print join(q{ }, map { $_->unit } @out[0 .. $n - 1]), "\n";
```

Output:

```text
0 1 2 0
```

- **Method:** Take repeated forward differences.

### `mahler_values`

- **In plain words:** Does the reverse of `mahler_coefficients`: it turns the coefficients back into the sample values.
- **Call:** `mahler_values(\@coeffs, \@out)`, from the module `Math::RiceMath::Padic::Expansion`. Import it with `use Math::RiceMath::Padic::Expansion qw(mahler_values);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `coeffs` | array reference of value objects | 1 to 64 entries | 1 to 64 p-adic numbers with one prime. |
| `out` | array reference | at least as many entries as coeffs | a list at least as long. |

- **Result:** integer (count written). The count written.
- **Errors:** `coeffs` is empty, longer than 64, or mixes primes; `out` is too short; or a step overflows. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Convert qw(from_integer);
use Math::RiceMath::Padic::Expansion qw(mahler_coefficients mahler_values);

my @v = map { from_integer(5, $_ * $_, 4) } 0 .. 3;
my @c = (0) x 4;
mahler_coefficients(\@v, \@c);
my @out = (0) x 4;
my $n = mahler_values(\@c, \@out);
print join(q{ }, map { $_->unit } @out[0 .. $n - 1]), "\n";
```

Output:

```text
0 1 4 9
```

- **Method:** Sum with binomial weights, in place.

**Special functions**

### `morita_gamma`

- **In plain words:** Gives Morita's p-adic gamma function, a smooth stand-in for the factorial on p-adic numbers. It is not the usual gamma function.
- **Call:** `morita_gamma($x)`, from the module `Math::RiceMath::Padic::Gamma`. Import it with `use Math::RiceMath::Padic::Gamma qw(morita_gamma);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | value object | none | a p-adic number with a prime up to 2^20, a valuation of 0 or more, and an absolute precision of at least 1. |

- **Result:** value object. A unit (valuation 0). Its precision is capped near 2^20 residues.
- **Errors:** The prime is above 2^20, the valuation is negative, or the absolute precision is below 1. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Convert qw(from_integer);
use Math::RiceMath::Padic::Gamma qw(morita_gamma);

my $g = morita_gamma(from_integer(5, 7, 3));
print $g->unit, q{ }, $g->precision, "\n";
```

Output:

```text
106 3
```

- **Method:** Multiply the integers below `n` that `p` does not divide, with a sign, and extend by continuity.

### `factorial_unit`

- **In plain words:** Gives `n!` with all factors of `p` removed. Use it when only the part that `p` does not divide matters.
- **Call:** `factorial_unit($p, $n, $prec)`, from the module `Math::RiceMath::Padic::Gamma`. Import it with `use Math::RiceMath::Padic::Gamma qw(factorial_unit);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | integer | none (prime) | a prime up to 2^20. |
| `n` | integer or decimal string | none | a whole number up to 2^64 - 1. |
| `prec` | integer | base-p digits | digits, at least 1, with `p^prec` at most 2^20. |

- **Result:** value object. A p-adic number with valuation 0 and precision `prec`.
- **Errors:** `p` is not prime or is above 2^20, or `prec` is out of range. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Gamma qw(factorial_unit);

my $u = factorial_unit(5, 10, 3);
print $u->unit, q{ }, $u->precision, "\n";
```

Output:

```text
27 3
```

- **Method:** Multiply complete blocks of residues modulo `p^prec` and recurse on `n/p`.

### `factorial_padic`

- **In plain words:** Gives `n!` as a p-adic number, with both the power of `p` and the digits.
- **Call:** `factorial_padic($p, $n, $prec)`, from the module `Math::RiceMath::Padic::Gamma`. Import it with `use Math::RiceMath::Padic::Gamma qw(factorial_padic);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | integer | none (prime) | a prime up to 2^20. |
| `n` | integer or decimal string | none | a whole number. |
| `prec` | integer | base-p digits | digits, at least 1, with `p^prec` at most 2^20. |

- **Result:** value object. A p-adic number with precision `prec`.
- **Errors:** `p` or `prec` is out of range, or the power of `p` in `n!` is above 2^30. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Gamma qw(factorial_padic);

my $f = factorial_padic(5, 10, 3);
print $f->valuation, q{ }, $f->unit, q{ }, $f->precision, "\n";
```

Output:

```text
2 27 3
```

- **Method:** Use Legendre's formula for the power and `factorial_unit` for the digits.

### `binomial_padic`

- **In plain words:** Gives "n choose k" as a p-adic number.
- **Call:** `binomial_padic($p, $n, $k, $prec)`, from the module `Math::RiceMath::Padic::Gamma`. Import it with `use Math::RiceMath::Padic::Gamma qw(binomial_padic);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | integer | none (prime) | a prime up to 2^20. |
| `n` | integer or decimal string | none | whole numbers with `k` not above `n`. |
| `k` | integer or decimal string | none | whole numbers with `k` not above `n`. |
| `prec` | integer | base-p digits | digits, at least 1, with `p^prec` at most 2^20. |

- **Result:** value object. A p-adic number with precision `prec`.
- **Errors:** `p` or `prec` is out of range, `k` is above `n`, or the power of `p` is above 2^30. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Gamma qw(binomial_padic);

my $b = binomial_padic(5, 10, 5, 3);
print $b->valuation, q{ }, $b->unit, q{ }, $b->precision, "\n";
```

Output:

```text
0 2 3
```

- **Method:** Divide the factorial units and use the binomial valuation.

**Polynomial roots**

### `roots_mod_p`

- **In plain words:** Finds every whole number from 0 to `p - 1` that makes the polynomial divisible by `p`. These are the starting points for exact roots.
- **Call:** `roots_mod_p($p, \@coeffs, \@out)`, from the module `Math::RiceMath::Padic::Hensel`. Import it with `use Math::RiceMath::Padic::Hensel qw(roots_mod_p);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | integer | none (prime) | a prime up to 2^20. |
| `coeffs` | array reference of integers | constant term first, 1 to 33 entries | 1 to 33 whole numbers (64 bits). |
| `out` | array reference | at least degree entries | room for at least `the number of coefficients - 1` roots. |

- **Result:** integer (count written). The count of roots, listed once each in rising order.
- **Errors:** `p` is out of range, `coeffs` is empty or too long, `out` is too short, or every coefficient is divisible by `p`. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Hensel qw(roots_mod_p);

my @out = (0) x 2;
my $n = roots_mod_p(5, [-1, 0, 1], \@out);
print "$n: @out[0 .. $n - 1]\n";
```

Output:

```text
2: 1 4
```

- **Method:** Test every residue.

### `hensel_lift`

- **In plain words:** Improves one known root modulo `p` to many digits. Use it when the root is simple (the polynomial is not flat there).
- **Call:** `hensel_lift($p, \@coeffs, $a0, $prec)`, from the module `Math::RiceMath::Padic::Hensel`. Import it with `use Math::RiceMath::Padic::Hensel qw(hensel_lift);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | integer | none (prime) | a prime. |
| `coeffs` | array reference of integers | constant term first, 1 to 33 entries | 1 to 33 whole numbers. |
| `a0` | integer | residue | the known root, below `p`. |
| `prec` | integer | base-p digits | digits, at least 1, `p^prec` at most 2^62. |

- **Result:** value object. A p-adic number with absolute precision `prec`.
- **Errors:** `p` is not prime, `coeffs` has a bad length, `a0` is `p` or more, `prec` is out of range, or `a0` is not a simple root. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Hensel qw(hensel_lift);

my $r = hensel_lift(5, [-1, 0, 1], 1, 4);
print $r->unit, q{ }, $r->precision, "\n";
```

Output:

```text
1 4
```

- **Method:** Newton's method modulo `p^prec`.

### `hensel_lift_general`

- **In plain words:** Improves a root even when the polynomial is flat at the starting point, if the start is close enough.
- **Call:** `hensel_lift_general($p, \@coeffs, $a0, $k, $prec)`, from the module `Math::RiceMath::Padic::Hensel`. Import it with `use Math::RiceMath::Padic::Hensel qw(hensel_lift_general);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | integer | none (prime) | a prime. |
| `coeffs` | array reference of integers | constant term first, 1 to 33 entries | 1 to 33 whole numbers. |
| `a0` | integer | start value below p^k | a start below `p^k`. |
| `k` | integer | base-p digits of a0 | the digits of `a0`, with `p^k` at most 2^62. |
| `prec` | integer | base-p digits | digits, at least 1. |

- **Result:** value object. A p-adic number with absolute precision `prec`.
- **Errors:** An input is out of range, the derivative is 0, the start is not close enough to a root, or the work modulus is above 2^62. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Hensel qw(hensel_lift_general);

my $r = hensel_lift_general(5, [-4, 0, 1], 7, 2, 4);
print $r->unit, q{ }, $r->precision, "\n";
```

Output:

```text
2 4
```

- **Method:** Newton's method after dividing out the power of `p` of the derivative.

### `simple_roots`

- **In plain words:** Finds every simple root in the p-adic whole numbers, with many digits.
- **Call:** `simple_roots($p, \@coeffs, $prec, \@out)`, from the module `Math::RiceMath::Padic::Hensel`. Import it with `use Math::RiceMath::Padic::Hensel qw(simple_roots);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | integer | none (prime) | a prime up to 2^20. |
| `coeffs` | array reference of integers | constant term first, 1 to 33 entries | 1 to 33 whole numbers. |
| `prec` | integer | base-p digits | digits, at least 1, `p^prec` at most 2^62. |
| `out` | array reference | at least degree entries | room for `the number of coefficients - 1` roots. |

- **Result:** integer (count written). The count of roots, in order modulo `p`. Double roots are skipped.
- **Errors:** An input is out of range, or every coefficient is divisible by `p`. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Hensel qw(simple_roots);

my @out = (0) x 2;
my $n = simple_roots(5, [-1, 0, 1], 4, \@out);
print join(q{ }, map { $_->unit } @out[0 .. $n - 1]), "\n";
```

Output:

```text
1 624
```

- **Method:** Find roots modulo `p` and lift each with Newton's method.

### `newton_polygon`

- **In plain words:** Draws the "Newton polygon" of a polynomial: a lower outline that shows how big the roots are.
- **Call:** `newton_polygon($p, \@coeffs, \@out)`, from the module `Math::RiceMath::Padic::Hensel`. Import it with `use Math::RiceMath::Padic::Hensel qw(newton_polygon);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | integer | none (prime) | a prime. |
| `coeffs` | array reference of integers | constant term first, 1 to 33 entries | 1 to 33 whole numbers, not all 0. |
| `out` | array reference | at least as many entries as coeffs | room for `the number of coefficients` corner points. |

- **Result:** integer (count written); each entry is [index, valuation]. The count of corner points written. Each is a pair (index, valuation).
- **Errors:** `p` is not prime, `coeffs` is empty, too long or all zero, or `out` is too short. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Hensel qw(newton_polygon);

my @out = (0) x 3;
my $n = newton_polygon(5, [25, 0, 1], \@out);
print join(q{ }, map { "[@{$_}]" } @out[0 .. $n - 1]), "\n";
```

Output:

```text
[0 2] [2 0]
```

- **Method:** Take the lower convex hull of the points (index, valuation of the coefficient).

### `root_valuations`

- **In plain words:** Tells you the sizes of the roots of a polynomial without finding them.
- **Call:** `root_valuations($p, \@coeffs, \@out)`, from the module `Math::RiceMath::Padic::Hensel`. Import it with `use Math::RiceMath::Padic::Hensel qw(root_valuations);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | integer | none (prime) | a prime. |
| `coeffs` | array reference of integers | constant term first, 1 to 33 entries | 1 to 33 whole numbers, not all 0. |
| `out` | array reference | at least as many entries as coeffs | room for `the number of coefficients` triples. |

- **Result:** integer (count written); each entry is [numerator, denominator, multiplicity]. The count of triples (top, bottom, count): a size as a fraction and how many roots have it.
- **Errors:** `p` is not prime, `coeffs` is empty, too long or all zero, or `out` is too short. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Hensel qw(root_valuations);

my @out = (0) x 3;
my $n = root_valuations(5, [25, 0, 1], \@out);
print join(q{ }, map { "[@{$_}]" } @out[0 .. $n - 1]), "\n";
```

Output:

```text
[1 1 2]
```

- **Method:** Read the slopes of the Newton polygon.

### `roots_in_zp`

- **In plain words:** Finds every root in the p-adic whole numbers, even double roots.
- **Call:** `roots_in_zp($p, \@coeffs, $prec, \@out)`, from the module `Math::RiceMath::Padic::Hensel`. Import it with `use Math::RiceMath::Padic::Hensel qw(roots_in_zp);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | integer | none (prime) | a prime up to 2^20. |
| `coeffs` | array reference of integers | constant term first, 1 to 33 entries | 1 to 33 whole numbers, degree at most 32. |
| `prec` | integer | base-p digits | digits, at least 1. |
| `out` | array reference | at least degree entries | room for the degree many roots. |

- **Result:** integer (count written). The count of roots found.
- **Errors:** An input is out of range, every coefficient is divisible by `p`, a repeated root cannot be resolved, or the work modulus is above 2^62. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Hensel qw(roots_in_zp);

my @out = (0) x 2;
my $n = roots_in_zp(5, [-1, 0, 1], 4, \@out);
print join(q{ }, map { $_->unit } @out[0 .. $n - 1]), "\n";
```

Output:

```text
1 624
```

- **Method:** Search digit by digit and lift each branch.

**Square roots and quadratic forms**

### `sqrt`

- **In plain words:** Finds a square root of a p-adic number, if one exists.
- **Call:** `Math::RiceMath::Padic::Roots::sqrt($x)`, from the module `Math::RiceMath::Padic::Roots`. Load the module with `use Math::RiceMath::Padic::Roots ();` and call it with its full name, because the name is also a Perl built-in.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | value object | none | a p-adic number. For prime 2, it needs at least 3 good digits. |

- **Result:** value object. A root. For odd primes it keeps the precision. For prime 2 it loses one digit.
- **Errors:** `x` has an odd valuation, its unit is not a square, or (prime 2) it has fewer than 3 good digits. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Convert qw(from_integer);
use Math::RiceMath::Padic::Arith qw(mul);
use Math::RiceMath::Padic::Roots ();

my $six = from_integer(5, 6, 4);
my $r = Math::RiceMath::Padic::Roots::sqrt(mul($six, $six));
print $r->unit, q{ }, $r->precision, "\n";
```

Output:

```text
6 4
```

- **Method:** Newton's method on the unit, then halve the valuation.

### `is_square`

- **In plain words:** Tells you whether a p-adic number has a square root. Use it when you do not need the root itself.
- **Call:** `is_square($x)`, from the module `Math::RiceMath::Padic::Roots`. Import it with `use Math::RiceMath::Padic::Roots qw(is_square);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | value object | none | a p-adic number. For prime 2, it needs at least 3 good digits. |

- **Result:** integer (1 or 0). `true` or `false`. A zero gives `true`.
- **Errors:** Prime 2 with an even valuation and fewer than 3 good digits. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Convert qw(from_integer);
use Math::RiceMath::Padic::Roots qw(is_square);

print is_square(from_integer(5, 4, 4)), q{ }, is_square(from_integer(5, 2, 4)), "\n";
```

Output:

```text
1 0
```

- **Method:** Check that the valuation is even and the unit is a square.

### `hilbert_symbol`

- **In plain words:** Gives the Hilbert symbol of two numbers: `1` if `a x^2 + b y^2 = 1` can be solved, `-1` if not.
- **Call:** `hilbert_symbol($a, $b)`, from the module `Math::RiceMath::Padic::Roots`. Import it with `use Math::RiceMath::Padic::Roots qw(hilbert_symbol);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `a` | value object | none | nonzero p-adic numbers with the same prime. For prime 2, each needs at least 3 good digits. |
| `b` | value object | none | nonzero p-adic numbers with the same prime. For prime 2, each needs at least 3 good digits. |

- **Result:** integer (1 or -1). `1` or `-1`.
- **Errors:** The primes differ, a number is zero, or prime 2 has too few digits. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Convert qw(from_integer);
use Math::RiceMath::Padic::Roots qw(hilbert_symbol);

print hilbert_symbol(from_integer(5, 2, 4), from_integer(5, 5, 4)), "\n";
```

Output:

```text
-1
```

- **Method:** Use the standard formula with Legendre symbols.

### `square_class`

- **In plain words:** Sorts a number into its "square class": two numbers share a class when one is the other times a square.
- **Call:** `square_class($x)`, from the module `Math::RiceMath::Padic::Roots`. Import it with `use Math::RiceMath::Padic::Roots qw(square_class);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | value object | none | a nonzero p-adic number. For prime 2, it needs at least 3 good digits. |

- **Result:** integer. A small whole number that stands for the class.
- **Errors:** `x` is a zero, or prime 2 has too few digits. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Convert qw(from_integer);
use Math::RiceMath::Padic::Roots qw(square_class);

print square_class(from_integer(5, 2, 4)), "\n";
```

Output:

```text
2
```

- **Method:** Look at the valuation and the unit modulo 8 (prime 2) or the residue (odd prime).

### `form_discriminant`

- **In plain words:** Gives the square class of the product of the numbers on the diagonal of a quadratic form.
- **Call:** `form_discriminant(\@diag)`, from the module `Math::RiceMath::Padic::Roots`. Import it with `use Math::RiceMath::Padic::Roots qw(form_discriminant);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `diag` | array reference of value objects | 1 to 8 nonzero entries | 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits. |

- **Result:** integer. A small whole number (the class).
- **Errors:** `diag` is empty, too long or mixes primes; an entry is zero or has too few digits; or the product is out of range. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Convert qw(from_integer);
use Math::RiceMath::Padic::Roots qw(form_discriminant);

print form_discriminant([from_integer(5, 2, 4), from_integer(5, 3, 4)]), "\n";
```

Output:

```text
1
```

- **Method:** Multiply the entries and take the square class.

### `hasse_invariant`

- **In plain words:** Gives a sign that, with the discriminant, tells quadratic forms apart.
- **Call:** `hasse_invariant(\@diag)`, from the module `Math::RiceMath::Padic::Roots`. Import it with `use Math::RiceMath::Padic::Roots qw(hasse_invariant);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `diag` | array reference of value objects | 1 to 8 nonzero entries | 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits. |

- **Result:** integer (1 or -1). `1` or `-1`.
- **Errors:** `diag` is empty, too long or mixes primes, or an entry is zero or has too few digits. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Convert qw(from_integer);
use Math::RiceMath::Padic::Roots qw(hasse_invariant);

print hasse_invariant([from_integer(5, 2, 4), from_integer(5, 3, 4)]), "\n";
```

Output:

```text
1
```

- **Method:** Multiply the Hilbert symbols of all pairs of entries.

### `is_isotropic`

- **In plain words:** Tells you whether a quadratic form can be zero for some input that is not all zeros.
- **Call:** `is_isotropic(\@diag)`, from the module `Math::RiceMath::Padic::Roots`. Import it with `use Math::RiceMath::Padic::Roots qw(is_isotropic);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `diag` | array reference of value objects | 1 to 8 nonzero entries | 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits. |

- **Result:** integer (1 or 0). `true` or `false`.
- **Errors:** `diag` is empty, too long or mixes primes, an entry is zero or has too few digits, or the determinant is out of range. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Convert qw(from_integer);
use Math::RiceMath::Padic::Roots qw(is_isotropic);

print is_isotropic([from_integer(5, 1, 4), from_integer(5, -1, 4)]), "\n";
```

Output:

```text
1
```

- **Method:** Use the size of the form, the discriminant and the Hasse invariant.

**Logarithm, exponential and roots of order n**

### `log`

- **In plain words:** Gives the p-adic logarithm of a number. Use it to turn products into sums.
- **Call:** `Math::RiceMath::Padic::Logexp::log($x)`, from the module `Math::RiceMath::Padic::Logexp`. Load the module with `use Math::RiceMath::Padic::Logexp ();` and call it with its full name, because the name is also a Perl built-in.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | value object | none | a p-adic number that is not zero. |

- **Result:** value object. A p-adic number known to the relative precision of `x`.
- **Errors:** `x` is a zero. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Convert qw(from_integer);
use Math::RiceMath::Padic::Logexp ();

my $l = Math::RiceMath::Padic::Logexp::log(from_integer(5, 6, 4));
print $l->valuation, q{ }, $l->unit, q{ }, $l->precision, "\n";
```

Output:

```text
1 111 3
```

- **Method:** Use the series on the unit part. The factors `p` and `-1` give 0.

### `exp`

- **In plain words:** Gives the p-adic exponential of a number that is small enough to converge.
- **Call:** `Math::RiceMath::Padic::Logexp::exp($x)`, from the module `Math::RiceMath::Padic::Logexp`. Load the module with `use Math::RiceMath::Padic::Logexp ();` and call it with its full name, because the name is also a Perl built-in.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | value object | valuation at least 1 (2 at prime 2) | a p-adic number with valuation at least 1 (at least 2 for prime 2). A zero needs the same bound. |

- **Result:** value object. A unit. Its precision is the smaller of the input precision and the most that fits in 2^62.
- **Errors:** `x` is outside the range where the series converges. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Convert qw(from_integer);
use Math::RiceMath::Padic::Logexp ();

my $e = Math::RiceMath::Padic::Logexp::exp(from_integer(5, 5, 4));
print $e->unit, q{ }, $e->precision, "\n";
```

Output:

```text
2956 5
```

- **Method:** Sum the series `x^k / k!`.

### `principal_unit`

- **In plain words:** Strips the power of `p` and the root-of-1 factor from a number, and leaves the part that is close to 1.
- **Call:** `principal_unit($x)`, from the module `Math::RiceMath::Padic::Logexp`. Import it with `use Math::RiceMath::Padic::Logexp qw(principal_unit);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | value object | none | a p-adic number that is not zero. |

- **Result:** value object. A number that is 1 modulo `p` (modulo 4 for prime 2).
- **Errors:** `x` is a zero. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Convert qw(from_integer);
use Math::RiceMath::Padic::Logexp qw(principal_unit);

my $u = principal_unit(from_integer(5, 6, 4));
print $u->unit, q{ }, $u->precision, "\n";
```

Output:

```text
6 4
```

- **Method:** Divide by the Teichmuller factor of the unit.

### `unit_power`

- **In plain words:** Raises a number that is close to 1 to a p-adic power, not just a whole power.
- **Call:** `unit_power($x, $a)`, from the module `Math::RiceMath::Padic::Logexp`. Import it with `use Math::RiceMath::Padic::Logexp qw(unit_power);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | value object | principal unit | a unit that is 1 modulo `p` (modulo 4 for prime 2). |
| `a` | value object | valuation 0 or more | a p-adic number with the same prime and valuation 0 or more. |

- **Result:** value object. A p-adic number.
- **Errors:** `x` is not close to 1, `a` has a negative valuation, or the primes differ. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Convert qw(from_integer);
use Math::RiceMath::Padic::Logexp qw(unit_power);

my $u = unit_power(from_integer(5, 6, 4), from_integer(5, 3, 4));
print $u->unit, q{ }, $u->precision, "\n";
```

Output:

```text
216 4
```

- **Method:** Raise `x` to a whole power that agrees with `a` to the needed digits.

### `principal_root`

- **In plain words:** Finds the n-th root of a number that is close to 1.
- **Call:** `principal_root($x, $n)`, from the module `Math::RiceMath::Padic::Logexp`. Import it with `use Math::RiceMath::Padic::Logexp qw(principal_root);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | value object | principal unit | a unit that is 1 modulo `p` (modulo 4 for prime 2). |
| `n` | integer | positive, not divisible by p | a whole number from 1 up, not divisible by `p`. |

- **Result:** value object. The one root that is also close to 1.
- **Errors:** `x` is a zero or not close to 1, or `n` is 0 or divisible by `p`. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Convert qw(from_integer);
use Math::RiceMath::Padic::Logexp qw(principal_root);

my $r = principal_root(from_integer(5, 6, 4), 3);
print $r->unit, q{ }, $r->precision, "\n";
```

Output:

```text
486 4
```

- **Method:** Raise `x` to the inverse of `n` modulo `p^precision`.

### `nth_root_count`

- **In plain words:** Counts how many n-th roots of 1 exist in the p-adic numbers.
- **Call:** `nth_root_count($p, $n)`, from the module `Math::RiceMath::Padic::Logexp`. Import it with `use Math::RiceMath::Padic::Logexp qw(nth_root_count);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | integer | none (prime) | a prime up to 2^20. |
| `n` | integer | positive, not divisible by p | a whole number from 1 up, not divisible by `p`. |

- **Result:** integer. A count. It is the greatest common divisor of `n` and `p - 1` (1 for prime 2).
- **Errors:** `p` is not prime or is above 2^20, or `n` is 0 or divisible by `p`. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Logexp qw(nth_root_count);

print nth_root_count(5, 2), "\n";
```

Output:

```text
2
```

- **Method:** Compute the greatest common divisor.

### `is_nth_power`

- **In plain words:** Tells you whether a number is an n-th power.
- **Call:** `is_nth_power($x, $n)`, from the module `Math::RiceMath::Padic::Logexp`. Import it with `use Math::RiceMath::Padic::Logexp qw(is_nth_power);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | value object | none | a p-adic number that is not zero. The prime is at most 2^20. |
| `n` | integer | positive, not divisible by p | a whole number from 1 up, not divisible by the prime. |

- **Result:** integer (1 or 0). `true` or `false`.
- **Errors:** `x` is a zero, the prime is above 2^20, or `n` is 0 or divisible by the prime. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Convert qw(from_integer);
use Math::RiceMath::Padic::Logexp qw(is_nth_power);

print is_nth_power(from_integer(5, 4, 4), 2), "\n";
```

Output:

```text
1
```

- **Method:** Check that `n` divides the valuation and that the residue is an n-th power.

### `nth_root`

- **In plain words:** Finds an n-th root of a number, when one exists.
- **Call:** `nth_root($x, $n)`, from the module `Math::RiceMath::Padic::Logexp`. Import it with `use Math::RiceMath::Padic::Logexp qw(nth_root);`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | value object | none | a p-adic number that is not zero, with a valuation that `n` divides. The prime is at most 2^20. |
| `n` | integer | positive, not divisible by p | `x`: a p-adic number that is not zero, with a valuation that `n` divides. The prime is at most 2^20. |

- **Result:** value object. A root with the relative precision of `x`.
- **Errors:** `x` is a zero or not an n-th power, the prime is above 2^20, or `n` is 0 or divisible by the prime. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Convert qw(from_integer);
use Math::RiceMath::Padic::Logexp qw(nth_root);

my $r = nth_root(from_integer(5, 4, 4), 2);
print $r->unit, q{ }, $r->precision, "\n";
```

Output:

```text
2 4
```

- **Method:** Take the root of the residue, then lift it with Newton's method.

**Methods of the `Padic` type**

### `new`

- **In plain words:** Builds a p-adic number when you already know its valuation, its unit and its precision.
- **Call:** `Math::RiceMath::Padic::Padic->new($p, $val, $unit, $prec)`, from the module `Math::RiceMath::Padic::Padic`. Load the module with `use Math::RiceMath::Padic::Padic ();`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | integer | none (prime) | a prime. |
| `val` | integer | power of p | the power of `p`, from -2^30 to 2^30. |
| `unit` | integer | none | a whole number below `p^prec` that `p` does not divide (or 0 for a zero). |
| `prec` | integer | base-p digits | the digit count, `p^prec` at most 2^62. |

- **Result:** value object. A p-adic number.
- **Errors:** `p` is not prime, `val` is out of range, `prec` does not fit `unit`, or `unit` is not below `p^prec` or is divisible by `p`. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Padic ();

my $x = Math::RiceMath::Padic::Padic->new(5, 1, 7, 3);
print $x->valuation, q{ }, $x->unit, q{ }, $x->precision, "\n";
```

Output:

```text
1 7 3
```

- **Method:** Check the inputs and store them.

### `zero`

- **In plain words:** Builds a zero that is known only up to a power of `p`, written `O(p^a)`.
- **Call:** `Math::RiceMath::Padic::Padic->zero($p, $absolute_precision)`, from the module `Math::RiceMath::Padic::Padic`. Load the module with `use Math::RiceMath::Padic::Padic ();`.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | integer | none (prime) | a prime. |
| `absolute_precision` | integer | power of p | a whole number from -2^30 to 2^30. |

- **Result:** value object. A zero with that precision.
- **Errors:** `p` is not prime, or the precision is out of range. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Padic ();

my $z = Math::RiceMath::Padic::Padic->zero(5, 4);
print $z->is_zero, q{ }, $z->absolute_precision, "\n";
```

Output:

```text
1 4
```

- **Method:** Store the zero with no digits.

### `prime`

- **In plain words:** Reads the prime of a p-adic number.
- **Call:** `$x->prime`, from the module `Math::RiceMath::Padic::Padic`. Load the module with `use Math::RiceMath::Padic::Padic ();`.
- **Inputs:**

None. Call the method on a value object.

- **Result:** integer. The prime `p`.
- **Errors:** It never fails. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Padic ();

print Math::RiceMath::Padic::Padic->new(5, 1, 7, 3)->prime, "\n";
```

Output:

```text
5
```

- **Method:** Return the stored prime.

### `valuation`

- **In plain words:** Reads the power of `p` that stands in front of the digits. For a zero it gives the power of the error term.
- **Call:** `$x->valuation`, from the module `Math::RiceMath::Padic::Padic`. Load the module with `use Math::RiceMath::Padic::Padic ();`.
- **Inputs:**

None. Call the method on a value object.

- **Result:** integer (absolute precision for a zero). A whole number.
- **Errors:** It never fails. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Padic ();

print Math::RiceMath::Padic::Padic->new(5, 1, 7, 3)->valuation, "\n";
```

Output:

```text
1
```

- **Method:** Return the stored valuation.

### `unit`

- **In plain words:** Reads the digits of the number as one whole number, with no factor of `p`.
- **Call:** `$x->unit`, from the module `Math::RiceMath::Padic::Padic`. Load the module with `use Math::RiceMath::Padic::Padic ();`.
- **Inputs:**

None. Call the method on a value object.

- **Result:** integer (0 for a zero). A whole number, or 0 for a zero.
- **Errors:** It never fails. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Padic ();

print Math::RiceMath::Padic::Padic->new(5, 1, 7, 3)->unit, "\n";
```

Output:

```text
7
```

- **Method:** Return the stored unit.

### `precision`

- **In plain words:** Tells you how many digits are known. It is 0 for a zero.
- **Call:** `$x->precision`, from the module `Math::RiceMath::Padic::Padic`. Load the module with `use Math::RiceMath::Padic::Padic ();`.
- **Inputs:**

None. Call the method on a value object.

- **Result:** integer (0 for a zero). A count of digits.
- **Errors:** It never fails. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Padic ();

print Math::RiceMath::Padic::Padic->new(5, 1, 7, 3)->precision, "\n";
```

Output:

```text
3
```

- **Method:** Return the stored digit count.

### `absolute_precision`

- **In plain words:** Tells you the power of `p` at which the number stops being known.
- **Call:** `$x->absolute_precision`, from the module `Math::RiceMath::Padic::Padic`. Load the module with `use Math::RiceMath::Padic::Padic ();`.
- **Inputs:**

None. Call the method on a value object.

- **Result:** integer. A whole number: the valuation plus the precision.
- **Errors:** It never fails. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Padic ();

print Math::RiceMath::Padic::Padic->new(5, 1, 7, 3)->absolute_precision, "\n";
```

Output:

```text
4
```

- **Method:** Add the valuation and the digit count.

### `is_zero`

- **In plain words:** Tells you whether the number is a zero (only known to be small).
- **Call:** `$x->is_zero`, from the module `Math::RiceMath::Padic::Padic`. Load the module with `use Math::RiceMath::Padic::Padic ();`.
- **Inputs:**

None. Call the method on a value object.

- **Result:** integer (1 or 0). `true` or `false`.
- **Errors:** It never fails. Perl throws `Math::RiceMath::Padic::Error::InvalidInput` for a bad argument and `Math::RiceMath::Padic::Error::NoValue` when no result exists. Correct the argument that the message names.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Padic::Padic ();

print Math::RiceMath::Padic::Padic->new(5, 1, 7, 3)->is_zero, "\n";
```

Output:

```text
0
```

- **Method:** Check whether the unit is 0.

## Errors

A call that fails throws an object. It does not return an error code. Catch it with `eval`, save `$@` at once, and test it with `isa`:

```perl
my $ok    = eval { valuation( 5, 0 ); 1 };
my $error = $@;
if ( !$ok && ref $error && $error->isa('Math::RiceMath::Padic::Error::NoValue') ) {
    print $error->kind, "\n";
}
```

- `Math::RiceMath::Padic::Error::InvalidInput`: an input is wrong. Examples: p is not prime, a digit or a precision is out of range, two numbers have different primes, or an output buffer is too short. Its field `name` names the argument. Correct that argument.
- `Math::RiceMath::Padic::Error::NoValue`: the input is valid but no result exists. Examples: the valuation of zero, a division by zero, a number that is not a square, roots that cannot be told apart, too few digits, or a result outside the supported bounds. Change the input or ask for more digits.

Both objects have these methods:

| Method | Result |
|---|---|
| `kind` | `InvalidInput` or `NoValue` |
| `message` | the full text of the error |
| `reason` | why the call failed |
| `name` | the argument that is wrong (`InvalidInput` only) |

Writing the object in a string gives its message.

## Number types

- **Value object:** an object of the class `Math::RiceMath::Padic::Padic`. A value that is not zero means `p^val * unit + O(p^(val + prec))`. A zero keeps its absolute precision in `val`, and its `unit` and `prec` are 0.
- **p:** a prime number. `p^prec` must be at most 2^62. Valuations stay between -2^30 and 2^30.
- **Integers:** a Perl integer, or a decimal string for a number outside the exact range of a Perl integer. Do not give a floating-point number.
- **Big numbers:** results that can be large are `Math::BigInt` objects.
- **Buffers:** an array reference. A function writes into it and returns the count of entries written.
- **Polynomials:** an array reference of integers, with the constant term first, 1 to 33 entries.

## Accuracy

Each result is exact. The tests compare each result for equality, with no tolerance. The Perl tests replay the shared reference values of this library and check identities. The largest error found is 0. A value object says how many digits are known, so a result never claims more digits than the input gives.

## Release notes

Newest first. This is what a Perl user can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-padic/blob/main/CHANGELOG.md).

- **Unreleased:** no change after 0.1.1 yet.
- **0.1.1 (2026-12-08):** the Perl module is in this repository. It is in no package registry. Build it from a checkout, as the Install section shows. The functions are the same as in 0.1.0.
- **0.1.0 (2026-12-08):** the first release of the library, with all the functions on this page.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-padic/issues).

**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Technical notes

Version 0.1.2 is not on CPAN. Nothing in the build or gate uploads it. The port needs no compiler. It does not load the Rust crate or the C library. Its tests replay the shared reference values and check identities.

### API tables

`use Math::RiceMath::Padic ();` loads all modules. Its `@EXPORT_OK` names the
packages below; import functions from the individual modules. Use qualified
calls for names that collide with Perl builtins, such as `sqrt`, `log`, `exp`
and `div`. Subtraction is named `sub_`.

The value class is `Math::RiceMath::Padic::Padic`. A nonzero value represents
`p^val * unit + O(p^(val + prec))`; a zero stores its absolute precision in
`val`, with `unit = prec = 0`. Here `p` is prime, `prec` counts relative
base-p digits, `p^prec <= 2^62`, and valuations stay within `+/-2^30`.
Integers may be decimal strings; use strings for integers outside Perl's
native exact range. Do not convert exact results to floating point.

In the tables, `x`, `a` and `b` are value objects, and `out` is a caller-sized
array reference. Buffer functions return the number of entries written;
entries beyond that count are not results. Polynomial coefficients are integer
array references, constant coefficient first, with 1 to 33 entries.

### Values and errors

| Package | Function or method | Arguments | Result |
|---|---|---|---|
| Math::RiceMath::Padic | `import` | requested package names, or empty list | loads modules; no mathematical result |
| Math::RiceMath::Padic::Padic | `new` | class, p, val, unit, prec | checked value in normal form |
| Padic | `zero` | class, p, absolute_precision | zero known to that precision |
| Padic | `normalized` | class, p, val, residue, prec | normalized value; caller supplies valid prime and precision |
| Padic | `prime` | x | prime p |
| Padic | `valuation` | x | valuation, or absolute precision for zero |
| Padic | `unit` | x | unit residue, or 0 |
| Padic | `precision` | x | relative digit count, or 0 |
| Padic | `absolute_precision` | x | val + prec |
| Padic | `is_zero` | x | 1 or 0 |
| Padic | `MAX_MODULUS`, `MAX_VALUATION` | none | 2^62, 2^30 |
| Math::RiceMath::Padic::Error | `new` | class, named fields | error object |
| Error | `throw` | class, named fields | throws error object |
| Error | `kind`, `message`, `name`, `reason` | error object | error details; name is for InvalidInput |

### Arithmetic and conversion

| Package | Function | Arguments | Result |
|---|---|---|---|
| Math::RiceMath::Padic::Arith | `add`, `sub_` | a, b of one prime | sum or difference, smaller absolute precision |
| Arith | `neg` | x | negation, same precision |
| Arith | `mul`, `div` | a, b of one prime | product or quotient, smaller relative precision |
| Arith | `inverse` | nonzero x | reciprocal, same relative precision |
| Arith | `pow` | x, signed exponent e | integer power; zero requires e > 0 |
| Math::RiceMath::Padic::Convert | `from_integer` | p, n, prec | value with prec relative digits (zero is O(p^prec)) |
| Convert | `from_rational` | p, num, nonzero den, prec | value with prec relative digits (zero is O(p^prec)) |
| Math::RiceMath::Padic::Expansion | `digits` | x, out of size at least x->precision | count; unit digits, lowest first; none for zero |
| Expansion | `from_digits` | p, val, nonempty digits array | normalized value known modulo p^(val + length) |
| Expansion | `to_rational` | x | list (numerator, denominator), as Math::BigInt objects |
| Expansion | `mahler_coefficients` | values array, out | count; finite-difference coefficients |
| Expansion | `mahler_values` | coefficients array, out | count; values at consecutive nonnegative integers |

Mahler inputs have 1 to 64 values of one prime; the output buffer must hold
one entry per input. Rational reconstruction needs a reduced fraction within
the reconstruction bound; it can fail at insufficient precision.

### Polynomial and quadratic operations

| Package | Function | Arguments | Result |
|---|---|---|---|
| Math::RiceMath::Padic::Hensel | `roots_mod_p` | p, coeffs, out | count; residue roots in ascending order |
| Hensel | `hensel_lift` | p, coeffs, a0, prec | simple root lifted to absolute precision prec |
| Hensel | `hensel_lift_general` | p, coeffs, a0, k, prec | lifted root with a0 < p^k and v(f(a0)) > 2v(f'(a0)) |
| Hensel | `simple_roots` | p, coeffs, prec, out | count; lifted simple roots |
| Hensel | `newton_polygon` | p, coeffs, out | count; lower hull [index, valuation] pairs |
| Hensel | `root_valuations` | p, coeffs, out | count; reduced [numerator, denominator, multiplicity] triples, zero roots omitted |
| Hensel | `roots_in_zp` | p, coeffs, prec, out | count; roots including nonunit derivatives, ordered by successive digits |
| Math::RiceMath::Padic::Roots | `sqrt` | x | selected square root; binary roots lose one relative digit |
| Roots | `is_square` | x | 1 or 0; insufficient binary precision can fail |
| Roots | `teichmuller` | p, residue a < p, prec | root of unity, or O(p^prec) for a = 0 |
| Roots | `hilbert_symbol` | nonzero a, b of one prime | 1 or -1 |
| Roots | `square_class` | nonzero x | exact square-class representative |
| Roots | `form_discriminant` | diagonal value array | determinant square class |
| Roots | `hasse_invariant` | diagonal value array | product of pairwise Hilbert symbols, 1 or -1 |
| Roots | `is_isotropic` | diagonal value array | 1 if the form has a nonzero zero vector, else 0 |

Trial root functions require `p <= 2^20`. Polynomial output buffers need at
least the degree, except polygon and root-valuation buffers need the coefficient
count. General lifting also requires `p^(prec + 2v(f'(a0))) <= 2^62`.
Repeated roots can be unresolved and raise NoValue. Quadratic forms require
1 to 8 nonzero entries of one prime. Square classes and Hilbert symbols at
2 need at least three relative digits. At odd primes square classes are
1, n, p, np for the least nonresidue n; at 2 they are +/-1, +/-5, +/-2, +/-10.

### Logarithms, valuations and gamma

| Package | Function | Arguments | Result |
|---|---|---|---|
| Math::RiceMath::Padic::Logexp | `log` | nonzero x | Iwasawa logarithm, ignoring valuation and torsion, known modulo p^r |
| Logexp | `exp` | x with valuation >= 1 (>= 2 at 2) | exponential, absolute precision capped by 2^62 |
| Logexp | `principal_unit` | nonzero x | removes valuation and torsion |
| Logexp | `unit_power` | principal x, integral exponent a of same prime | value with precision min(r_x, A_a + v_p(u_x - 1)); use r_x when u_x = 1 |
| Logexp | `principal_root` | principal x, positive n coprime to p | principal nth root |
| Logexp | `nth_root_count` | p, positive n coprime to p | gcd(n, p - 1) roots of unity |
| Logexp | `is_nth_power` | nonzero x, positive n coprime to p | 1 or 0 |
| Logexp | `nth_root` | nonzero x, positive n coprime to p | selected nth root, same relative precision |
| Math::RiceMath::Padic::Valuation | `valuation` | p, nonzero signed n | v_p(n) |
| Valuation | `rational_valuation` | p, nonzero num, nonzero den | v_p(num/den) |
| Valuation | `factorial_valuation` | p, nonnegative n | v_p(n!), Math::BigInt |
| Valuation | `binomial_valuation` | p, nonnegative n, k <= n | v_p(C(n,k)), Math::BigInt |
| Valuation | `padic_abs` | p, num, nonzero den | array reference [numerator, denominator], exact norm |
| Math::RiceMath::Padic::Gamma | `morita_gamma` | x known in Z_p to at least one digit | Morita gamma value |
| Gamma | `factorial_unit` | p, nonnegative n, prec | n! with all p factors removed, valuation zero |
| Gamma | `factorial_padic` | p, nonnegative n, prec | p-adic n! |
| Gamma | `binomial_padic` | p, nonnegative n, k <= n, prec | p-adic binomial coefficient |

General nth roots require `p <= 2^20`; the chosen root has the smallest
residue at odd primes. Factorial and binomial inputs n and k are unsigned
64-bit integers. Gamma and factorial operations require `p <= 2^20` and
cap the modulus at `2^20`; factorial precision must fit that bound.
Morita gamma caps absolute precision there, and binary precision 2 becomes 1.

### Errors

Calls throw objects derived from `Math::RiceMath::Padic::Error`, rather than
returning an error code. Catch with `eval`, save `$@` immediately, and test
`ref $error && $error->isa(...)` as in the example.

`Math::RiceMath::Padic::Error::InvalidInput` reports malformed inputs such as
composite p, an invalid digit or precision, mismatched primes or short output
buffers. Its `name` identifies the argument; `reason` explains the failure.
`Math::RiceMath::Padic::Error::NoValue` reports an unavailable mathematical
result: valuation of zero, division by zero, a nonsquare, unresolved roots,
insufficient precision, or a result outside the supported bounds. Both expose
`kind`, `message` and `reason`; stringification gives the message.

### Lint and tests

Run `tools/gate.sh` from the repository root. The Perl steps are:

- `perl -Iperl/lib -c` on each Perl source and test, and `podchecker` on modules.
- `perlcritic --profile perl/.perlcriticrc` at severity 3, when installed.
- `perltidy --profile=perl/.perltidyrc -st` compared with each file, when installed.
- `prove -I perl/lib -r perl/t`, when `Test2::V0` is installed.

A lint exception uses `## no critic (Policy::Name) -- reason` on the smallest
necessary scope. The gate checks that syntax. No runtime dependency is added
for lint or testing. `20-docs.t` compares the script and each output line with
this document and checks all export names. `21-dist.t` runs `perl Makefile.PL`,
`make distcheck` and `make dist` outside the tree; it skips with a reason if
`make` is absent. Neither test publishes anything.

### Example

The following block is exactly `perl/examples/example.pl`:

```perl
package main;
use strict;
use warnings;
use Carp                             qw(croak);
use Math::RiceMath::Padic::Convert   qw(from_rational);
use Math::RiceMath::Padic::Expansion qw(digits to_rational);
use Math::RiceMath::Padic::Valuation qw(valuation);
use Math::RiceMath::Padic::Hensel    qw(hensel_lift);

my $x = from_rational( 5, 1, 3, 4 );
printf "1/3 in Q_5: valuation=%d unit=%d precision=%d\n", $x->valuation, $x->unit, $x->precision;
my @digits = (0) x $x->precision;
digits( $x, \@digits );
printf "digits (lowest first): %s\n", join q{ }, @digits;
my ( $num, $den ) = to_rational($x);
printf "reconstructed: %s/%s\n", $num, $den;
printf "v_5(250): %d\n", valuation( 5, 250 );
my $root = hensel_lift( 5, [ -1, 0, 1 ], 1, 4 );
printf "lift of x^2 - 1: unit=%d precision=%d\n", $root->unit, $root->precision;

my $succeeded = eval { valuation( 5, 0 ); 1 };
my $error     = $@;
if ( !$succeeded && ref $error && $error->isa('Math::RiceMath::Padic::Error::NoValue') ) {
    printf "caught: %s\n", $error->kind;
}
else {
    croak 'expected a NoValue error';
}

1;
```

<!-- expected output of perl/examples/example.pl -->

```text
1/3 in Q_5: valuation=0 unit=417 precision=4
digits (lowest first): 2 3 1 3
reconstructed: 1/3
v_5(250): 3
lift of x^2 - 1: unit=1 precision=4
caught: NoValue
```
