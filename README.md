# ricemath-padic

`ricemath-padic` calculates with p-adic numbers in Rust. It gives p-adic valuations, p-adic
expansions of integers and rationals, and Hensel lifts of polynomial roots. It also gives p-adic
square roots, Teichmuller representatives, the Iwasawa p-adic logarithm, the p-adic exponential and
Morita's p-adic gamma function. All results are exact, at a stated precision. The crate is for
work in number theory, computer algebra and teaching.

- `no_std`: the crate works without the standard library.
- No allocation and no unsafe code.
- No floating point: every result is exact integer arithmetic, so `f32` and `f64` are not used.
- The same result on every platform.
- No dependency. The minimum Rust version is 1.85.

To find the function that you need, see the
[guide index and function chooser](docs/guide/index.md).

## Install

```sh
cargo add ricemath-padic
```

Or add this line to the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-padic = "0.1"
```

The default feature is `std`. For `no_std`, set `default-features = false` on the dependency.

## Example

This example finds a p-adic valuation and expands a rational number.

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

## What you can calculate

- [p-adic valuation of an integer, rational, factorial (Legendre) or binomial coefficient](docs/guide/compute-p-adic-valuation-of-integer-factorial-binomial.md)
- [p-adic expansion and digits of a rational number, and rational reconstruction](docs/guide/convert-rational-to-p-adic-digits-and-back.md)
- [p-adic arithmetic with precision tracking: add, subtract, multiply, divide, invert, power](docs/guide/p-adic-arithmetic-with-precision-tracking.md)
- [Polynomial roots modulo p and Hensel lifting to higher p-adic precision](docs/guide/hensel-lifting-polynomial-roots.md)
- [p-adic square roots, the square test in Q_p and Teichmuller representatives](docs/guide/p-adic-square-roots-and-teichmuller.md)
- [p-adic logarithm, p-adic exponential and Morita's p-adic gamma function](docs/guide/p-adic-logarithm-exponential-and-morita-gamma.md)

## Function index

All numbers are dimensionless. `p` is a prime. `prec` is a number of base-p digits. A `Padic` is
`p^v * u + O(p^(v + r))`: valuation `v`, unit `u` and relative precision `r` in digits, with
`p^r <= 2^62`. A zero is `O(p^a)`.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `valuation` | `v_p(n)` (exponent of `p`, `u32`) | prime `p` (`u64`), integer `n` (`i128`) | `n = 0` has no value |
| `rational_valuation` | `v_p(a/b)` (exponent of `p`, `i32`) | `p`, integers `num`, `den` | `v_p(a) - v_p(b)` |
| `factorial_valuation` | `v_p(n!)` (exponent of `p`, `u64`) | `p`, integer `n` (`u64`) | Legendre's formula |
| `binomial_valuation` | `v_p(C(n, k))` (exponent of `p`, `u64`) | `p`, integers `n`, `k` (`u64`) | `k > n` has no value |
| `padic_abs` | p-adic absolute value as a fraction (two `u128`) | `p`, integers `num`, `den` | `p^(-v_p(x))` |
| `from_integer` | `Padic` with `prec` digits | `p`, integer `n`, `prec` (digits) | integer to p-adic; 0 gives `O(p^prec)` |
| `from_rational` | `Padic` with `prec` digits | `p`, `num`, `den`, `prec` (digits) | rational to p-adic; 0 gives `O(p^prec)` |
| `add` | sum (`Padic`) | two `Padic` of one prime | smaller absolute precision |
| `sub` | difference (`Padic`) | two `Padic` of one prime | smaller absolute precision |
| `neg` | negation (`Padic`) | one `Padic` | same precision; cannot fail |
| `mul` | product (`Padic`) | two `Padic` of one prime | smaller relative precision |
| `div` | quotient (`Padic`) | two `Padic` of one prime | smaller relative precision |
| `inverse` | reciprocal (`Padic`) | nonzero `Padic` | same relative precision |
| `pow` | integer power (`Padic`) | `Padic`, exponent `e` (`i64`) | a zero needs `e > 0` |
| `digits` | number of digits written (count); base-p digits of the unit | `Padic`, output slice of `u64` | `r` digits, lowest first; none for a zero |
| `from_digits` | `Padic` known modulo `p^(val + len)` | `p`, `val` (exponent of `p`), digits below `p` | `p^len <= 2^62` |
| `to_rational` | numerator and denominator (two `i128`) | one `Padic` | rational reconstruction |
| `roots_mod_p` | number of roots (count); residues modulo `p` | `p <= 2^20`, `i64` coefficients, output slice | degree at most 32; lowest coefficient first |
| `hensel_lift` | root as `Padic`, absolute precision `prec` (digits) | `p`, coefficients, residue `a0`, `prec` | Hensel's lemma; `a0` must be a simple root |
| `simple_roots` | number of roots (count); lifted `Padic` roots | `p <= 2^20`, coefficients, `prec`, output slice | lifts all simple roots |
| `sqrt` | square root (`Padic`) | one `Padic` | `r` digits (`r - 1` for `p = 2`) |
| `is_square` | `bool` | one `Padic` | square test in `Q_p` |
| `teichmuller` | Teichmuller representative (`Padic`) | `p`, residue `a < p`, `prec` (digits) | `a = 0` gives `O(p^prec)` |
| `log` | Iwasawa logarithm (`Padic`) | nonzero `Padic` | `log p = 0`; known modulo `p^r` |
| `exp` | p-adic exponential (`Padic`) | `Padic` with `v >= 1` (`v >= 2` for `p = 2`) | precision capped at `p^n <= 2^62` |
| `morita_gamma` | Morita's p-adic gamma value (`Padic`) | `Padic` in `Z_p`, `p <= 2^20` | precision capped at `p^n <= 2^20` |

The crate root also has these items:

- the type `Padic`, with `new`, `zero`, `prime`, `valuation`, `unit`, `precision`,
  `absolute_precision` and `is_zero`;
- the type `Error`;
- the constants `MAX_MODULUS` (`2^62`), `MAX_VALUATION` (`2^30`) and `VERSION`.

## Errors, input rules and precision

`Error` has two variants. It is `#[non_exhaustive]`. It implements `Display` and
`core::error::Error`. Each function checks its inputs before it calculates.

- `Error::InvalidInput { name, reason }`: `p` is not a prime (every function that takes `p`);
  `prec` is 0 or `p^prec > 2^62`; `den = 0`; a digit or residue is out of range; the two values of
  `add`, `sub`, `mul` or `div` have different primes (`name` is `b`); an output slice is too short;
  `p > 2^20` in `roots_mod_p`, `simple_roots` or `morita_gamma`.
- `Error::NoValue { reason }`: the valuation of 0; `k > n` in `binomial_valuation`; division by a
  zero or the inverse of a zero; a zero to a power `e <= 0`; a result valuation outside `+-2^30`;
  `to_rational` finds no bounded fraction or it does not fit `i128`; a zero polynomial modulo `p`;
  `a0` is not a simple root; `sqrt` of a non-square; `sqrt` or `is_square` for `p = 2` when the
  precision does not decide; `log` of a zero; `exp` outside its disc of convergence;
  `morita_gamma` outside `Z_p` or with absolute precision below 1.

```rust
use ricemath_padic::{Error, from_rational, valuation};

assert!(matches!(valuation(5, 0), Err(Error::NoValue { .. })));
assert!(matches!(valuation(4, 8), Err(Error::InvalidInput { name: "p", .. })));
let bad = from_rational(5, 1, 0, 4);
assert!(matches!(bad, Err(Error::InvalidInput { name: "den", .. })));
```

The crate uses capped relative precision. A sum is known to the smaller absolute precision of its
terms. A product is known to the smaller relative precision. A function never returns a digit that
its inputs do not fix. An overflow is an error, never a wrong value.

## Accuracy and validation

The tests compare results for equality, with no tolerance. `docs/validation-report.json` counts
4315 reference rows over 26 functions. 3347 rows equal the exact Python oracle (route O), and 968
rows expect an error. 655 rows also equal sympy (route X), for the 9 functions where the report
counts such rows. `PLAN.md` describes two more routes: a second independent method (route S) and
identities in the tests (route P). There is no comparison with PARI/GP or Sage. Speed is not
measured.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python (package
`pyrmathpadic`, exact Python integers). Status: complete, not yet published. See
[docs/python.md](docs/python.md).

### C

The repository of this crate also contains a C library for C, with every function of the crate.
It uses `unsafe` only at the C boundary. Status: complete, not yet published. See
[docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a WebAssembly module and a JavaScript wrapper with exact
`bigint` values. Status: complete, not yet published. See [docs/wasm.md](docs/wasm.md).
For JavaScript, install the package from npm with `npm install @ricemath/padic` (Node 22 or later).

### Go

The repository of this crate also contains a complete port for Go (package `padic`, standard
library only). Status: complete, not yet published. Install line for the first tag:
`go get ricemath.com/padic@latest`. See https://pkg.go.dev/ricemath.com/padic and
[docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a complete port for Perl. It is pure Perl and needs no
compiler. Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains an Office.js add-in for Excel over the WebAssembly
module. Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel (XLL add-in,
64-bit Excel for Windows). Status: complete, not yet published. See
[docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave.
Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The specs in `spec/` cite these works. Each is recorded as `read: none` with the locator `missing`:
no source text was read.

- Gouvea, F. Q., *p-adic Numbers: An Introduction*
- Koblitz, N., *p-adic Numbers, p-adic Analysis, and Zeta-Functions*
- Robert, A. M., *A Course in p-adic Analysis*
- Serre, J.-P., *A Course in Arithmetic*
- Cohen, H., *A Course in Computational Algebraic Number Theory*
- Morita, Y., *A p-adic analogue of the Gamma function* (1975)
- Wang, P. S., *A p-adic algorithm for univariate partial fractions* (1981, rational reconstruction)

sympy 1.14.0 and mpmath 1.3.0 (BSD-3-Clause) are value sources of the fixture generator. See
`PROVENANCE.md` and `NOTICE`.

The licence is MIT OR Apache-2.0.
