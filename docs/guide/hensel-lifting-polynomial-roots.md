# Find polynomial roots with Hensel lifting

Find integer polynomial roots modulo a prime, then use Hensel's lemma to lift
simple roots to a stated p-adic precision. Coefficients and roots are dimensionless.
`roots_mod_p` finds residues; `hensel_lift` lifts one; `simple_roots` lifts all simple roots.

## Find residues and lift simple roots

Run this body in a Rust test with `ricemath-padic` as a dependency.

```rust
use ricemath_padic::{Padic, hensel_lift, roots_mod_p, simple_roots};

let p = 5; // Prime base; coefficients and roots are dimensionless.
let coeffs = [-1, 0, 1]; // x^2 - 1; constant coefficient first.
let mut residues = [0; 2]; // Capacity at least the polynomial degree.
let count = roots_mod_p(p, &coeffs, &mut residues).unwrap();
let root = hensel_lift(p, &coeffs, residues[0], 4).unwrap();
let mut lifted = [Padic::zero(p, 4).unwrap(); 2];
let lifted_count = simple_roots(p, &coeffs, 4, &mut lifted).unwrap();
println!(
    "roots modulo p: {:?}; chosen lift: {root:?}",
    &residues[..count]
);
println!("all simple lifts: {:?}", &lifted[..lifted_count]);
assert_eq!(root.absolute_precision(), 4);
assert_eq!(lifted_count, count);
assert_eq!(lifted[0], root);
```

## Choose inputs

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `p` | Prime base | Prime in `u64`; `roots_mod_p` and `simple_roots` also need `p <= 2^20` | `InvalidInput`, name `p` |
| `coeffs` | Dimensionless integer coefficients | 1 to 33 `i64` values, degree at most 32 | `InvalidInput`, name `coeffs` |
| `a0` for `hensel_lift` | Residue modulo `p` | `a0 < p`, `f(a0) = 0 mod p`, `f'(a0) != 0 mod p` | Out of range: `InvalidInput`; not simple root: `NoValue` |
| `prec` for lifts | Absolute base-p digits | At least 1, `p^prec <= 2^62` | `InvalidInput`, name `prec` |
| `out` for root enumeration | Root buffer | Length at least `coeffs.len() - 1` | `InvalidInput`, name `out` |

## Handle errors and repeated roots

Match `Error::InvalidInput { name, reason }` to fix inputs or buffer capacity.
Handle `Error::NoValue { reason }` if all coefficients vanish modulo `p`,
or if the chosen residue is not a simple root. Include a fallback arm because
`Error` is non-exhaustive; application code should propagate errors.
Coefficients start with the constant term, not the highest power.
`roots_mod_p` includes repeated roots; `simple_roots` skips them.
`hensel_lift` rejects them. A valid polynomial with no roots returns a count of zero.
Only entries before the returned count are results. No `f32` or `f64` is used.

## Check accuracy and lift precision

Each lift satisfies `f(root) = 0 mod p^prec` and preserves its starting residue.
`prec` is absolute precision; normalization can reduce relative precision for
roots divisible by `p`. A zero residue modulo `p^prec` gives `O(p^prec)`.
The [validation report](../validation-report.json) counts exact oracle matches / error rows:
`roots_mod_p` 71 / 20, `hensel_lift` 175 / 269, `simple_roots` 210 / 13.
It counts 49 and 69 sympy comparisons for `roots_mod_p` and `simple_roots`,
respectively, and none for `hensel_lift`. No floating tolerance applies.
See [the Hensel spec](../../spec/hensel.yaml) for Newton's method and validation routes.

## Related

[Track arithmetic precision](p-adic-arithmetic-with-precision-tracking.md) ·
[Read digits of a lifted root](convert-rational-to-p-adic-digits-and-back.md) ·
[Function index](../../README.md#function-index)
