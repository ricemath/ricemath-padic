# Perl: Math::RiceMath::Padic

## Status

Version 0.1.1 is not on CPAN. The distribution is in `perl/`; nothing in the
build or gate uploads it. It is licensed MIT OR Apache-2.0.

## Why this route

This is a pure-Perl port with no compiler and no runtime dependency outside
Perl core. It computes exact residues with core `Math::BigInt` where needed.
It does not load the Rust crate or the C library. Its tests replay the shared
reference values and check identities.

## Setup

Use Perl 5.20 or newer. From the repository root, run the example directly:

```sh
perl -Iperl/lib perl/examples/example.pl
```

For a local installation, with `make` and the test dependency `Test2::V0` available:

```sh
cd perl
perl Makefile.PL
make
make test
make install INSTALL_BASE="$HOME/perl5"
```

Set `PERL5LIB` to the installed `lib/perl5` directory when using a local install.
To build a tarball without publishing, run `make distcheck` and `make dist`.
The gate's distribution test performs these steps in a temporary copy outside
the repository and removes the copy on exit.

## API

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

## Errors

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

## Lint and tests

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

## Example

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
