//! Valuations: `v_p` of integers, rationals, factorials and binomial coefficients, and the
//! p-adic absolute value.
//!
//! Status: implemented (seed). Spec `spec/valuation.yaml`; tests `tests/valuation.rs`.

use crate::error::{Error, invalid, no_value};
use crate::modular::{check_prime, split_valuation};

/// The p-adic valuation `v_p(n)` of a nonzero integer: the exponent of `p` in `n`.
///
/// # Usage
///
/// Use this function to count factors of a prime in a nonzero `i128` integer `n`.
/// `p` may be any prime in `u64`; the sign of `n` does not affect the count.
/// The result is an exponent, not the absolute value; use [`padic_abs`] for that.
/// Use [`rational_valuation`] for a fraction. Do not pass zero: its valuation is infinite.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `p` when it is not prime;
/// [`Error::NoValue`] when `n = 0` (`v_p(0)` is infinite).
///
/// # Examples
///
/// ```
/// use ricemath_padic::valuation;
/// assert_eq!(valuation(2, -96), Ok(5));
/// ```
///
/// # See also
///
/// [`rational_valuation`] handles fractions and negative exponents;
/// [`factorial_valuation`] counts factors in a factorial without forming it;
/// [`padic_abs`] returns an exact absolute value.
/// - Reading: [P-adic valuation](https://en.wikipedia.org/wiki/P-adic_valuation) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/valuation.md#valuation`.
pub fn valuation(p: u64, n: i128) -> Result<u32, Error> {
    check_prime("p", p)?;
    if n == 0 {
        return Err(no_value("the valuation of 0 is infinite"));
    }
    Ok(split_valuation(p, n.unsigned_abs()).0)
}

/// The valuation `v_p(num / den) = v_p(num) - v_p(den)`.
///
/// # Usage
///
/// Use this function for the exponent of `p` in a fraction, without constructing a [`crate::Padic`].
/// `p` may be any prime in `u64`; `num` and `den` are nonzero `i128` integers.
/// Either sign is allowed, and the fraction need not be reduced.
/// The result may be negative when the denominator has more factors of `p`.
/// Use [`valuation`] for integers; use [`padic_abs`] if the numerator may be zero.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonprime `p`, then for `den = 0`, in that order;
/// [`Error::NoValue`] when `num = 0`.
///
/// # Examples
///
/// ```
/// use ricemath_padic::rational_valuation;
/// assert_eq!(rational_valuation(3, 2, 27), Ok(-3));
/// ```
///
/// # See also
///
/// [`valuation`] handles a single integer;
/// [`padic_abs`] converts the exponent to an exact norm;
/// [`crate::from_rational`] constructs a finite-precision p-adic value.
/// - Reading: [P-adic valuation](https://en.wikipedia.org/wiki/P-adic_valuation) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/valuation.md#rational_valuation`.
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
/// # Usage
///
/// Use this function to count factors of `p` in `n!` without constructing the factorial.
/// `p` may be any prime in `u64`; `n` may be any `u64`, including 0 (`0! = 1`).
/// Pass the factorial argument `n`, not `n!`; the result is an exponent.
/// Use [`valuation`] for a stored integer or [`binomial_valuation`] for `C(n, k)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `p` when it is not prime.
///
/// # Examples
///
/// ```
/// use ricemath_padic::factorial_valuation;
/// assert_eq!(factorial_valuation(5, 100), Ok(24));
/// ```
///
/// # See also
///
/// [`valuation`] counts factors in an integer;
/// [`binomial_valuation`] computes the corresponding exponent for a binomial coefficient.
/// - Reading: [Legendre's formula](https://en.wikipedia.org/wiki/Legendre%27s_formula) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/valuation.md#factorial_valuation`.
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
/// # Usage
///
/// Use this function to count factors of `p` in a binomial coefficient without forming it.
/// `p` may be any prime in `u64`; `n` and `k` are `u64` with `0 <= k <= n`.
/// Both `k = 0` and `k = n` give exponent 0. Do not pass `k > n`: the
/// coefficient is zero and its valuation is infinite. Use [`factorial_valuation`] for `n!`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `p` when it is not prime;
/// [`Error::NoValue`] when `k > n` (`C(n, k) = 0`).
///
/// # Examples
///
/// ```
/// use ricemath_padic::binomial_valuation;
/// assert_eq!(binomial_valuation(2, 10, 3), Ok(3));
/// ```
///
/// # See also
///
/// [`factorial_valuation`] computes the exponents of the constituent factorials;
/// [`valuation`] counts factors when the integer is already available.
/// - Reading: [Binomial coefficient](https://en.wikipedia.org/wiki/Binomial_coefficient) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/valuation.md#binomial_valuation`.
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
/// # Usage
///
/// Use this function for an exact norm, with no floating-point approximation.
/// `p` may be any prime in `u64`; `num` and nonzero `den` are `i128` integers.
/// Either sign is allowed and reduction is unnecessary. Zero has norm `(0, 1)`.
/// More factors of `p` make the norm smaller, not larger; a negative valuation gives
/// an integer norm. Use [`rational_valuation`] for the exponent instead of the fraction.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonprime `p`, then for `den = 0`, in that order.
/// [`Error::NoValue`] if `p^|v|` does not fit `u128`.
///
/// # Examples
///
/// ```
/// use ricemath_padic::padic_abs;
/// assert_eq!(padic_abs(3, 2, 27), Ok((27, 1)));
/// assert_eq!(padic_abs(3, 18, 1), Ok((1, 9)));
/// ```
///
/// # See also
///
/// [`rational_valuation`] returns the signed exponent of a fraction;
/// [`valuation`] returns the exponent of a nonzero integer.
/// - Reading: [P-adic number](https://en.wikipedia.org/wiki/P-adic_number) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/valuation.md#padic_abs`.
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
