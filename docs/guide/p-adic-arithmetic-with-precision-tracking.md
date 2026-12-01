# Compute p-adic arithmetic with precision tracking

Add, subtract, multiply, divide, invert and raise dimensionless p-adic numbers
to integer powers in Q_p with capped relative precision. Use named functions
such as `add` and `mul`; results carry their own precision.

## Calculate a sum, product and quotient

Run this body in a Rust test with `ricemath-padic` as a dependency.

```rust
use ricemath_padic::{add, div, from_integer, inverse, mul, neg, pow, sub};

let a = from_integer(5, 25, 4).unwrap(); // Dimensionless; valuation 2, four digits.
let b = from_integer(5, 5, 3).unwrap(); // Valuation 1, three digits.
let sum = add(&a, &b).unwrap();
let product = mul(&a, &b).unwrap();
let quotient = div(&a, &b).unwrap();
let reciprocal = inverse(&b).unwrap();
let squared = pow(&b, 2).unwrap();
let zero = sub(&a, &a).unwrap();
println!("sum={sum:?}, product={product:?}, quotient={quotient:?}");
println!("inverse={reciprocal:?}, square={squared:?}, cancellation={zero:?}");
assert_eq!(
    sum.absolute_precision(),
    a.absolute_precision().min(b.absolute_precision())
);
assert_eq!(product.precision(), a.precision().min(b.precision()));
assert_eq!(add(&a, &neg(&a)).unwrap(), zero);
```

## Choose inputs

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `a`, `b`, `x` | Dimensionless p-adic value | Valid `Padic`; binary operations need one prime | `InvalidInput`, name `b`, for different primes |
| Divisor or inverse input | Dimensionless p-adic value | Nonzero `Padic` | `NoValue` for zero |
| `e` for `pow` | Integer exponent | `i64`; zero base needs `e > 0` | `NoValue` for zero with `e <= 0` |
| Result valuation | Exponent of `p` | Within `+-2^30` | `NoValue` on overflow |

## Handle errors and cancellation

Match `Error::InvalidInput { name, reason }` to correct mismatched primes;
handle `Error::NoValue { reason }` for zero divisors or valuation overflow.
Include a fallback arm because `Error` is non-exhaustive. Propagate errors
instead of `unwrap` in application code. `neg` returns a `Padic` directly.
A zero represents `O(p^A)`, not an exactly known zero with infinite precision.
Cancellation can produce this zero; do not invert it. Zero times a value gives
`O(p^(v_a + v_b))`; zero divided by a nonzero value gives `O(p^(v_a - v_b))`.
No float is used, so `f32` rounding does not set precision.

## Check accuracy and retained precision

For nonzero values, relative precision is `r` and absolute precision is `v + r`.
A sum or difference keeps the smaller absolute precision; cancellation can reduce `r`.
Nonzero products and quotients keep the smaller `r`; inverse and powers keep `r`.
`neg` preserves precision. These rules are in [the arithmetic spec](../../spec/arith.yaml).
The [validation report](../validation-report.json) counts exact oracle matches / error rows:
`add` 139 / 1, `sub` 139 / 1, `neg` 112 / 0, `mul` 137 / 3,
`div` 124 / 16, `inverse` 96 / 16, `pow` 408 / 264. It counts no sympy
comparisons for these functions. Results use exact residues, without a floating tolerance.

## Related

[Build values from rationals](convert-rational-to-p-adic-digits-and-back.md) ·
[Lift polynomial roots](hensel-lifting-polynomial-roots.md) ·
[Function index](../../README.md#function-index)
