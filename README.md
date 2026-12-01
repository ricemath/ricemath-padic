# ricemath-padic

p-adic numbers at a fixed precision in Rust: valuations of integers, rationals, factorials and
binomial coefficients; conversions; arithmetic with precision tracking; digit expansions and
rational reconstruction; Hensel lifting of polynomial roots; square roots and Teichmuller
representatives; the p-adic logarithm, exponential and Morita's p-adic gamma function. Every result
is exact. A value is `p^v * u + O(p^(v + r))` with `p^r <= 2^62`, stored in `u64`. `no_std`, no
allocation, no dependency, no unsafe code; an overflow is an error, never a wrong value.

## Status: 0.1.0 prepared, nothing published

All 26 functions of release 0.1 are implemented. Nothing is on crates.io; the crate has
`publish = false` until the owner publishes (`docs/release-checklist-0.1.md`).

Every value is checked for equality against an exact Python oracle and a second independent method
(exact fractions, brute force, digit recursions), and against sympy where sympy has the function.

```rust
use ricemath_padic::{from_rational, valuation, Padic};

assert_eq!(valuation(5, 250), Ok(3));
let x = from_rational(7, -1, 2, 3).unwrap(); // -1/2 in Z_7 modulo 7^3
assert_eq!(x, Padic::new(7, 0, 171, 3).unwrap()); // 2 * 171 = 342 = -1 mod 343
```

## Precision

A function states the precision of its result (capped relative precision): a sum is known to the
smaller absolute precision of its terms, a product to the smaller relative precision. A zero is
`O(p^a)`: it is known to be 0 modulo `p^a`. A function never returns a digit that its inputs do not
fix.

## Functions

Below, a value is `p^v u` with relative precision `r` and absolute precision `A = v + r`. The
ranges and rules are those of `spec/*.yaml` and of the module docs. The counts are those of
`docs/validation-report.json`: the fixture rows of the function, the rows whose result equals the
oracle (route O), the rows that expect an error, and the rows that also equal sympy (route X).

| Function | What it gives | Stated range and precision rule | Rows | Equal | Error rows | Route X rows |
|---|---|---|---:|---:|---:|---:|
| `valuation` | `v_p(n)` of an integer | prime `p < 2^64`, `n` in `i128`; exact | 93 | 81 | 12 | 81 |
| `rational_valuation` | `v_p(a/b) = v_p(a) - v_p(b)` | prime `p < 2^64`, `a`, `b` in `i128`; exact | 44 | 33 | 11 | 33 |
| `factorial_valuation` | `v_p(n!)` (Legendre) | prime `p < 2^64`, `n` in `u64`; exact | 62 | 61 | 1 | 42 |
| `binomial_valuation` | `v_p(C(n, k))` | prime `p < 2^64`, `n`, `k` in `u64`; exact | 55 | 47 | 8 | 32 |
| `padic_abs` | `p^(-v_p(x))` of a rational, as an exact fraction | prime `p < 2^64`, numerator and denominator in `i128`; exact | 44 | 38 | 6 | 0 |
| `from_integer` | an integer as a p-adic value | `p^prec <= 2^62`, `prec >= 1`, `n` in `i128`; relative precision `prec`; 0 gives `O(p^prec)` | 286 | 248 | 38 | 0 |
| `from_rational` | a rational as a p-adic value | `p^prec <= 2^62`, `prec >= 1`, `num`, `den` in `i128`; relative precision `prec`; 0 gives `O(p^prec)` | 281 | 246 | 35 | 246 |
| `add` | sum | one prime, result valuation within `+-2^30`; the smaller absolute precision | 140 | 139 | 1 | 0 |
| `sub` | difference | one prime, result valuation within `+-2^30`; the smaller absolute precision | 140 | 139 | 1 | 0 |
| `neg` | negation | every value; same `v` and `r` | 112 | 112 | 0 | 0 |
| `mul` | product | one prime, result valuation within `+-2^30`; the smaller relative precision | 140 | 137 | 3 | 0 |
| `div` | quotient | one prime, divisor not zero, result valuation within `+-2^30`; the smaller relative precision | 140 | 124 | 16 | 0 |
| `inverse` | inverse | value not zero, result valuation within `+-2^30`; same `r` | 112 | 96 | 16 | 0 |
| `pow` | integer power | exponent in `i64` (a zero needs `e > 0`), result valuation within `+-2^30`; same `r` | 672 | 408 | 264 | 0 |
| `digits` | the base-p digits of the unit | every value; `r` digits, none for a zero | 121 | 70 | 51 | 0 |
| `from_digits` | a value from its digits | digits `< p`, `p^len <= 2^62`; known modulo `p^(val + len)` | 107 | 80 | 27 | 0 |
| `to_rational` | rational reconstruction | every value, result in `i128`; `abs(a)`, `b <= floor(sqrt((p^r - 1)/2))`, times `p^v` | 128 | 106 | 22 | 0 |
| `roots_mod_p` | the roots of an integer polynomial modulo `p` | `p <= 2^20`, degree `<= 32`, `i64` coefficients; exact residues | 91 | 71 | 20 | 49 |
| `hensel_lift` | the lift of a simple root to `Z_p` | degree `<= 32`, `i64` coefficients, `p^prec <= 2^62`; absolute precision `prec` | 444 | 175 | 269 | 0 |
| `simple_roots` | the lifts of all simple roots | `p <= 2^20`, degree `<= 32`, `i64` coefficients, `p^prec <= 2^62`; absolute precision `prec` | 223 | 210 | 13 | 69 |
| `sqrt` | square root with a stated root choice | every value (`p = 2` needs `r >= 3`); `r` digits (`r - 1` for `p = 2`); `O(p^a)` gives `O(p^ceil(a/2))` | 205 | 139 | 66 | 67 |
| `is_square` | the square test in `Q_p` | every value (`p = 2` needs `r >= 3`); a bool | 205 | 197 | 8 | 0 |
| `teichmuller` | the Teichmuller representative of `a mod p` | `a < p`, `p^prec <= 2^62`; relative precision `prec`; `a = 0` gives `O(p^prec)` | 138 | 107 | 31 | 36 |
| `log` | Iwasawa logarithm (`log p = 0`) | every nonzero value; known modulo `p^r` | 99 | 91 | 8 | 0 |
| `exp` | p-adic exponential | `v >= 1` (`p` odd), `v >= 2` (`p = 2`); known modulo `p^B`, `B = min(A, top)`, `top` the largest `n` with `p^n <= 2^62` | 112 | 89 | 23 | 0 |
| `morita_gamma` | Morita's p-adic gamma function | `x` in `Z_p` with `A >= 1`, `p <= 2^20`; modulo `p^B`, `B = min(A, cap)`, `p^cap <= 2^20` (`p = 2`: `B = 2` becomes 1) | 119 | 102 | 17 | 0 |

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
