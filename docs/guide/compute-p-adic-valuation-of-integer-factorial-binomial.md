# Compute the p-adic valuation of an integer, factorial or binomial coefficient

Compute the p-adic valuation (the exponent of a prime) of an integer or rational,
or use Legendre's formula for factorials and binomial coefficients. All inputs
are dimensionless; `padic_abs` returns the p-adic absolute value as an exact fraction.

## Compute valuations and the p-adic absolute value

Run this body in a Rust test with `ricemath-padic` as a dependency.

```rust
use ricemath_padic::{binomial_valuation, factorial_valuation, padic_abs};
use ricemath_padic::{rational_valuation, valuation};

let p = 5; // Prime base; all numbers are dimensionless.
let v = valuation(p, 250).unwrap();
let rational_v = rational_valuation(p, 1, 25).unwrap();
let factorial_v = factorial_valuation(p, 100).unwrap();
let binomial_v = binomial_valuation(p, 10, 5).unwrap();
let absolute_value = padic_abs(p, 1, 25).unwrap();
println!("v={v}, rational={rational_v}, factorial={factorial_v}");
println!("binomial={binomial_v}, absolute value={absolute_value:?}");
assert_eq!(
    rational_v,
    -i32::try_from(valuation(p, 25).unwrap()).unwrap()
);
```

## Choose inputs

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `p` | Prime base | Prime in `u64` | `InvalidInput`, name `p` |
| `n` for `valuation`, `num`, `den` | Dimensionless integer | `i128`; valuation needs nonzero numerator, `den != 0` | Zero denominator: `InvalidInput`; valuation of zero: `NoValue` |
| `n`, `k` for factorial/binomial | Dimensionless count | `u64`; binomial needs `k <= n` | `k > n`: `NoValue` |

## Handle errors and edge inputs

Match `Error::InvalidInput { name, reason }` to correct inputs; handle
`Error::NoValue { reason }` as an unavailable result. Include a fallback arm:
`Error` is non-exhaustive. Propagate errors instead of `unwrap` in application code.
`padic_abs` accepts a zero numerator and returns zero, unlike `rational_valuation`.
It returns `NoValue` if the fraction cannot fit `u128`.
Negative integers are valid. `0!` has valuation zero. Do not form a factorial
first: `factorial_valuation` uses Legendre's sum without building `n!`.
No `f32` or `f64` is used; do not convert exact integers to floats.

## Check accuracy and validation

Results are exact, with equality rather than a floating tolerance. The
[validation report](../validation-report.json) records successful oracle comparisons / error rows:
`valuation` 81 / 12, `rational_valuation` 33 / 11, `factorial_valuation` 61 / 1,
`binomial_valuation` 47 / 8, `padic_abs` 38 / 6. Sympy comparisons are 81, 33,
42 and 32 for the first four functions; none are counted for `padic_abs`.
These counts describe tested cases, not a bound on untested inputs.
See [the valuation spec](../../spec/valuation.yaml) for methods and validation routes.

## Related

[Convert rationals and read digits](convert-rational-to-p-adic-digits-and-back.md) ·
[Track arithmetic precision](p-adic-arithmetic-with-precision-tracking.md) ·
[Function index](../../README.md#function-index)
