# Compute the p-adic logarithm, exponential and Morita gamma

Compute the Iwasawa p-adic logarithm, the p-adic exponential on its convergence
disc, and Morita's p-adic gamma function on Z_p. All values are dimensionless.

## Evaluate the functions and check their domains

Run this body in a Rust test with `ricemath-padic` as a dependency.

```rust
use ricemath_padic::{Error, Padic, exp, from_integer, log, morita_gamma, neg};

let x = from_integer(5, 5, 4).unwrap(); // Inside the exponential's disc.
let exponential = exp(&x).unwrap();
assert_eq!(log(&exponential).unwrap(), x);
assert!(log(&from_integer(5, 5, 4).unwrap()).unwrap().is_zero());
let outside = from_integer(2, 2, 4).unwrap(); // Binary valuation must be at least 2.
assert!(matches!(exp(&outside), Err(Error::NoValue { .. })));
let one = from_integer(5, 1, 4).unwrap();
let zero = Padic::zero(5, 4).unwrap();
assert_eq!(morita_gamma(&zero).unwrap(), one);
assert_eq!(morita_gamma(&one).unwrap(), neg(&one));
let binary = from_integer(2, 1, 2).unwrap();
assert_eq!(morita_gamma(&binary).unwrap().precision(), 1);
```

## Choose inputs

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `x` for `log` | Dimensionless p-adic value | Any nonzero `Padic` | `NoValue` for zero |
| Nonzero `x` for `exp` | Dimensionless p-adic value | Valuation at least 1 for odd `p`, at least 2 for `p = 2` | `NoValue` outside the disc |
| Zero `O(p^a)` for `exp` | Absolute base-p digits | `a >= 1` for odd `p`, `a >= 2` for `p = 2` | `NoValue` if precision cannot establish the disc |
| `x` for `morita_gamma` | Dimensionless value in Z_p | Valuation at least 0, absolute precision at least 1, `p <= 2^20` | Large prime: `InvalidInput`, name `x`; other domain failures: `NoValue` |

## Handle domains and the Iwasawa branch

The Iwasawa branch sets `log(p) = log(-1) = 0`. Only the unit part contributes.
Do not expect `exp(log(x))` to recover every nonzero `x`: the logarithm loses
powers of `p` and roots of unity. On the exponential's disc, `log(exp(x))`
recovers the input to the retained precision. The series method is in
[the logarithm and exponential spec](../../spec/logexp.yaml).
Morita's gamma uses `Gamma_p(n) = (-1)^n` times the product of integers
`1 <= j < n` not divisible by `p`, extended to Z_p by continuity.
Its definition and validation routes are in [the gamma spec](../../spec/gamma.yaml).
Match `Error::NoValue { reason }` for domain failures and
`Error::InvalidInput { name, reason }` for the gamma prime limit.
Include a fallback arm because `Error` is non-exhaustive; propagate errors in application code.
These are p-adic functions, not real floating-point functions; no `f32` or `f64` is used.

## Check accuracy and output precision

For input relative precision `r`, `log` is known modulo `p^r`; normalization
can reduce its relative precision. Let `A` be the input absolute precision.
`exp` returns a unit at precision `min(A, top)`, where `top` is the largest
exponent with `p^top <= 2^62`. A valid zero input gives 1 at that precision.
Morita gamma returns a unit at precision `B = min(A, cap)`, where
`p^cap <= 2^20` and `cap` is maximal. At 2, `B = 2` is reduced to 1.
The [validation report](../validation-report.json) counts exact oracle matches / error rows:
`log` 91 / 8, `exp` 89 / 23, `morita_gamma` 102 / 17.
It counts no sympy comparisons for these functions. Independent exact-fraction
or recursion checks and identities are described in the specs. No floating tolerance applies.

## Related

[Track arithmetic precision](p-adic-arithmetic-with-precision-tracking.md) ·
[Compute Teichmuller representatives](p-adic-square-roots-and-teichmuller.md) ·
[Guide index](index.md) · [Function index](../../README.md#function-index)
