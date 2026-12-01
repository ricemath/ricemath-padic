# ricemath-padic

p-adic numbers at a fixed precision in Rust: valuations of integers, rationals, factorials and
binomial coefficients; conversions; arithmetic with precision tracking; digit expansions and
rational reconstruction; Hensel lifting of polynomial roots; square roots and Teichmuller
representatives; the p-adic logarithm, exponential and Morita's p-adic gamma function. Every result
is exact. A value is `p^v * u + O(p^(v + r))` with `p^r <= 2^62`, stored in `u64`. `no_std`, no
allocation, no dependency, no unsafe code; an overflow is an error, never a wrong value.

## Status: started, nothing published

The repository is seeded: the `Padic` type, the valuations, the conversions, the oracle fixtures of
every planned function and the gate. The SkyBuild factory writes the other functions row by row
(`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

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

The release row fills this table (function, what it gives, stated range, fixture rows equal).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
