# Compute p-adic square roots and Teichmuller representatives

Compute a p-adic square root, test whether a value is a square in Q_p, or lift
a residue to its Teichmuller representative (a root of unity). All values are dimensionless.

## Test a square and choose a root

Run this body in a Rust test with `ricemath-padic` as a dependency.

```rust
use ricemath_padic::{Error, Padic, from_integer, is_square, pow, sqrt, teichmuller};

let x = from_integer(5, 4, 4).unwrap();
let root = sqrt(&x).unwrap(); // Tonelli-Shanks, then Newton lifting.
assert_eq!(is_square(&x), Ok(true));
assert_eq!(pow(&root, 2).unwrap(), x);
let binary = from_integer(2, 9, 5).unwrap();
assert_eq!(sqrt(&binary).unwrap().precision(), binary.precision() - 1);
let uncertain = from_integer(2, 1, 2).unwrap();
assert!(matches!(is_square(&uncertain), Err(Error::NoValue { .. })));
assert_eq!(is_square(&Padic::zero(5, 4).unwrap()), Ok(true));
assert_eq!(is_square(&from_integer(5, 5, 4).unwrap()), Ok(false));
let omega = teichmuller(5, 2, 4).unwrap();
let one = from_integer(5, 1, 4).unwrap();
assert_eq!(omega.unit() % 5, 2);
assert_eq!(pow(&omega, 4).unwrap(), one);
```

## Choose inputs

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `x` for `sqrt` and `is_square` | Dimensionless p-adic value | Any valid `Padic`; nonzero squares need even valuation and a square unit | `sqrt`: `NoValue` for a non-square; `is_square`: `false` |
| Binary input with even valuation | Relative binary digits | At least 3 digits; square unit is `1 mod 8` | Below 3 digits: `NoValue` from either function |
| `p`, `a` for `teichmuller` | Prime base, residue | Prime `p` in `u64`, `0 <= a < p` | `InvalidInput`, name `p` or `a` |
| `prec` for `teichmuller` | Relative base-p digits | At least 1, `p^prec <= 2^62` | `InvalidInput`, name `prec` |

## Handle non-squares and uncertain binary inputs

Use `is_square` when only existence matters; use `sqrt` to construct one root.
For odd primes the square test uses Euler's criterion. A nonzero odd valuation
is never a square. At 2, insufficient precision for an even valuation gives
an error rather than `false`. Zeros return `true` from `is_square`.
Match `Error::NoValue { reason }` for a missing root or insufficient precision.
Match `Error::InvalidInput { name, reason }` for invalid Teichmuller inputs.
Include a fallback arm because `Error` is non-exhaustive; propagate errors in application code.
`teichmuller` lifts a residue to a root of unity; `from_integer` embeds the integer itself.
The zero residue gives `O(p^prec)`. No `f32` or `f64` is used.

## Check accuracy and root precision

For odd primes, `sqrt` retains relative precision `r` and chooses the root whose
residue is at most `(p - 1)/2`. At 2 it returns `r - 1` digits with unit `1 mod 4`.
The root valuation is half the input valuation. A zero `O(p^a)` gives
`O(p^ceil(a/2))`. Squaring a root agrees with the input to the root's result precision.
Nonzero Teichmuller lifts retain `prec` digits and satisfy `omega^(p-1) = 1` there.
The [validation report](../validation-report.json) counts exact oracle matches / error rows:
`sqrt` 139 / 66, `is_square` 197 / 8, `teichmuller` 107 / 31.
It counts 67 sympy comparisons for `sqrt`, 36 for `teichmuller`, and none for `is_square`.
No floating tolerance applies. See [the roots spec](../../spec/roots.yaml) for methods and routes.

## Related

[Lift polynomial roots](hensel-lifting-polynomial-roots.md) ·
[Compute logarithms and exponentials](p-adic-logarithm-exponential-and-morita-gamma.md) ·
[Guide index](index.md) · [Function index](../../README.md#function-index)
