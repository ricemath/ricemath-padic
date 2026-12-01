# Convert a rational number to p-adic digits and back

Convert a dimensionless rational number to a p-adic expansion, read its base-p
unit digits, and use rational reconstruction to recover a bounded fraction.
`from_integer` handles integer inputs with the same precision rule.

## Expand a rational and reconstruct it

Run this body in a Rust test with `ricemath-padic` as a dependency.

```rust
use ricemath_padic::{digits, from_digits, from_rational, to_rational};

let x = from_rational(5, 1, 3, 4).unwrap(); // Dimensionless 1/3; four base-5 digits.
let mut out = [0; 62]; // At most 62 digits under the modulus cap.
let count = digits(&x, &mut out).unwrap();
let known = &out[..count];
let restored = from_digits(x.prime(), x.valuation(), known).unwrap();
let fraction = to_rational(&x).unwrap();
println!("unit digits, lowest first: {known:?}; fraction: {fraction:?}");
assert_eq!(restored, x);
assert_eq!(from_rational(5, fraction.0, fraction.1, 4).unwrap(), x);
```

## Choose inputs

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `p` | Prime base | Prime in `u64`; conversion needs `p^prec <= 2^62` | `InvalidInput` (`p` or `prec`) |
| `num`, `den`, integer `n` | Dimensionless integer | `i128`, `den != 0` | Zero denominator: `InvalidInput`, name `den` |
| `prec` | Relative base-p digits | At least 1, `p^prec <= 2^62` | `InvalidInput`, name `prec` |
| `out` for `digits` | Digit buffer | Length at least `x.precision()` | `InvalidInput`, name `out` |
| `val`, digits for `from_digits` | Exponent, base-p digits | `abs(val) <= 2^30`; nonempty slice, each digit `< p`, `p^len <= 2^62` | `InvalidInput` (`val` or `digits`) |
| `x` for `to_rational` | Dimensionless p-adic value | Any `Padic`; bounded fraction must exist and fit `i128` | `NoValue` if reconstruction fails |

## Handle errors and preserve digit order

Match `Error::InvalidInput { name, reason }` to fix inputs or enlarge buffers.
Handle `Error::NoValue { reason }` from reconstruction; include a fallback arm
because `Error` is non-exhaustive. Application code should propagate errors.
Digits describe the unit, lowest first. Retain `x.valuation()` to restore the value.
Initial zero digits increase the valuation; an all-zero slice gives `O(p^(val + len))`.
Converting zero gives `O(p^prec)`; reading its digits writes nothing.
Precision counts base-p digits, not decimal places or `f32` mantissa bits; no floats are used.

## Check accuracy and reconstruction limits

For nonzero `x = p^v u + O(p^(v+r))`, reconstruction searches for `a/b`
with `a = u b mod p^r`, `abs(a), b <= floor(sqrt((p^r - 1)/2))`, `b > 0`,
and `gcd(a,b) = 1`, then scales by `p^v`. It need not recover an arbitrary
original fraction. Zero reconstructs to `(0, 1)`.
The [validation report](../validation-report.json) counts exact oracle matches / error rows:
`from_integer` 248 / 38, `from_rational` 246 / 35, `digits` 70 / 51,
`from_digits` 80 / 27, `to_rational` 106 / 22. It counts 246 sympy matches
for `from_rational`; none for the other four. No floating tolerance applies.
See [conversion](../../spec/convert.yaml) and [expansion](../../spec/expansion.yaml) specs.

## Related

[Compute valuations](compute-p-adic-valuation-of-integer-factorial-binomial.md) ·
[Track arithmetic precision](p-adic-arithmetic-with-precision-tracking.md) ·
[Function index](../../README.md#function-index)
