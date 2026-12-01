//! Valuations: `v_p` of integers, rationals, factorials and binomial coefficients, and the
//! p-adic absolute value.
//!
//! Status: implemented (seed). Spec `spec/valuation.yaml`; tests `tests/valuation.rs`.

use crate::error::{Error, invalid, no_value};
use crate::modular::{check_prime, split_valuation};

/// The p-adic valuation `v_p(n)` of a nonzero integer: the exponent of `p` in `n`.
///
/// # Errors
///
/// `InvalidInput` `p` when `p` is not a prime; `NoValue` when `n = 0` (`v_p(0)` is infinite).
///
/// # Example
///
/// ```
/// assert_eq!(ricemath_padic::valuation::valuation(2, -96), Ok(5));
/// ```
pub fn valuation(p: u64, n: i128) -> Result<u32, Error> {
    check_prime("p", p)?;
    if n == 0 {
        return Err(no_value("the valuation of 0 is infinite"));
    }
    Ok(split_valuation(p, n.unsigned_abs()).0)
}

/// The valuation `v_p(num / den) = v_p(num) - v_p(den)`.
///
/// # Errors
///
/// `InvalidInput` `p` (not a prime), `InvalidInput` `den` (`den = 0`), in this order;
/// `NoValue` when `num = 0`.
///
/// # Example
///
/// ```
/// assert_eq!(ricemath_padic::valuation::rational_valuation(3, 2, 27), Ok(-3));
/// ```
pub fn rational_valuation(p: u64, num: i128, den: i128) -> Result<i32, Error> {
    check_prime("p", p)?;
    if den == 0 {
        return Err(invalid("den", "must not be 0"));
    }
    let v = i32::try_from(valuation(p, num)?).unwrap_or(i32::MAX);
    let w = i32::try_from(valuation(p, den)?).unwrap_or(i32::MAX);
    Ok(v - w)
}

/// `v_p(n!)` by Legendre's formula `sum_{i >= 1} floor(n / p^i)`.
///
/// # Errors
///
/// `InvalidInput` `p` when `p` is not a prime.
///
/// # Example
///
/// ```
/// assert_eq!(ricemath_padic::valuation::factorial_valuation(5, 100), Ok(24));
/// ```
pub fn factorial_valuation(p: u64, n: u64) -> Result<u64, Error> {
    check_prime("p", p)?;
    Ok(legendre(p, n))
}

/// Legendre's sum for a prime `p`.
fn legendre(p: u64, n: u64) -> u64 {
    let mut total = 0;
    let mut q = Some(p);
    while let Some(pk) = q.filter(|&pk| pk <= n) {
        total += n / pk;
        q = pk.checked_mul(p);
    }
    total
}

/// `v_p(C(n, k))` for `0 <= k <= n`, as `v_p(n!) - v_p(k!) - v_p((n - k)!)`.
///
/// # Errors
///
/// `InvalidInput` `p` when `p` is not a prime; `NoValue` when `k > n` (`C(n, k) = 0`).
///
/// # Example
///
/// ```
/// assert_eq!(ricemath_padic::valuation::binomial_valuation(2, 10, 3), Ok(3));
/// ```
pub fn binomial_valuation(p: u64, n: u64, k: u64) -> Result<u64, Error> {
    check_prime("p", p)?;
    if k > n {
        return Err(no_value("C(n, k) = 0 for k > n"));
    }
    Ok(legendre(p, n) - legendre(p, k) - legendre(p, n - k))
}

/// The p-adic absolute value `|num / den|_p = p^(-v)` as an exact fraction
/// `(numerator, denominator)`; `num = 0` gives `(0, 1)`.
///
/// # Errors
///
/// `InvalidInput` `p` (not a prime), `InvalidInput` `den` (`den = 0`), in this order.
///
/// # Example
///
/// ```
/// assert_eq!(ricemath_padic::valuation::padic_abs(3, 2, 27), Ok((27, 1)));
/// assert_eq!(ricemath_padic::valuation::padic_abs(3, 18, 1), Ok((1, 9)));
/// ```
pub fn padic_abs(p: u64, num: i128, den: i128) -> Result<(u128, u128), Error> {
    check_prime("p", p)?;
    if den == 0 {
        return Err(invalid("den", "must not be 0"));
    }
    if num == 0 {
        return Ok((0, 1));
    }
    let v = rational_valuation(p, num, den)?;
    let pk = u128::from(p)
        .checked_pow(v.unsigned_abs())
        .ok_or_else(|| no_value("p^|v| does not fit u128"))?;
    Ok(if v >= 0 { (1, pk) } else { (pk, 1) })
}
