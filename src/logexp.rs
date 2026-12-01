//! The p-adic logarithm (Iwasawa branch, `log p = 0`) and the p-adic exponential.
//!
//! Status: implemented. Row `LOGARITHM-AND-EXPONENTIAL` writes this module and its test file
//! `tests/logexp.rs`, and sets `status: implemented` in `spec/logexp.yaml`.
//!
//! Functions to write (keep the signatures exactly):
//!
//! ```text
//! pub fn log(x: &Padic) -> Result<Padic, Error>
//! pub fn exp(x: &Padic) -> Result<Padic, Error>
//! ```
//!
//! `log` (value `p^v u`, relative precision `r`, `m = p^r`): a zero gives `NoValue`. The
//! result depends on `u` only (`log p = 0`) and is known modulo `p^r`:
//!
//! ```text
//! p odd: w = u^(p-1) mod m (w = 1 mod p); L = log1p(w - 1) * (p - 1)^(-1) mod m
//! p = 2: w = u if u = 1 mod 4 else m - u (log(-1) = 0); for r = 1, w = 1; L = log1p(w - 1)
//! log1p(t) = sum_{k >= 1} (-1)^(k+1) t^k / k mod m, with t = p^s t' (s = v(t)):
//!   term k = p^(k s - v(k)) * t'^k * (k / p^v(k))^(-1) mod m; skip it when
//!   k s - v(k) >= r; k runs from 1 to 2 r + 70 (then every later term is 0 mod m).
//! result: Padic::normalized(p, 0, L, r)
//! ```
//!
//! `exp` (absolute precision `A = v + r`; `lowest = 1` for `p` odd, `2` for `p = 2`;
//! `top` = the largest `n` with `p^n <= 2^62`):
//!
//! ```text
//! zero O(p^a): a < lowest: NoValue; else the value 1 at relative precision min(a, top).
//! v < lowest: NoValue (outside the disc of convergence).
//! B = min(A, top), m = p^B; sum_{k = 0}^{2B + 1} x^k / k! mod m with x^k / k! =
//!   p^(k v - v(k!)) * u^k * (k! / p^v(k!))^(-1); skip a term when k v - v(k!) >= B
//!   (keep the unit part of k! and v(k!) as running values).
//! result: Padic::normalized(p, 0, sum, B)
//! ```
//!
//! Use `crate::modular::{mul_mod, pow_mod, inv_mod, prime_power}`; no float, no allocation.

use crate::Padic;
use crate::error::{Error, no_value};
use crate::modular::{inv_mod, mul_mod, pow_mod, prime_power};

// Split a small positive series index into its valuation and unit part.
fn split(p: u64, mut k: u64) -> (u32, u64) {
    let mut valuation = 0;
    while k % p == 0 {
        k /= p;
        valuation += 1;
    }
    (valuation, k)
}

fn modulus(p: u64, r: u32) -> Result<u64, Error> {
    prime_power(p, r).ok_or_else(|| no_value("the modulus exceeds 2^62"))
}

fn inverse(unit: u64, m: u64) -> Result<u64, Error> {
    inv_mod(unit, m).ok_or_else(|| no_value("the series denominator is not a unit"))
}

fn log1p(p: u64, t: u64, r: u32) -> Result<u64, Error> {
    if t == 0 {
        return Ok(0);
    }
    let m = modulus(p, r)?;
    let (s, unit) = split(p, t);
    let mut power = 1;
    let mut sum = 0;
    for k in 1..=2 * r + 70 {
        power = mul_mod(power, unit, m);
        let (v, denominator) = split(p, u64::from(k));
        let exponent = k * s - v;
        if exponent < r {
            let term = mul_mod(
                mul_mod(power, inverse(denominator, m)?, m),
                modulus(p, exponent)?,
                m,
            );
            sum = if k % 2 == 1 {
                (sum + term) % m
            } else {
                (sum + m - term) % m
            };
        }
    }
    Ok(sum)
}

/// The Iwasawa logarithm of a nonzero value, with `log(p) = log(-1) = 0`.
///
/// Only the unit part is used. The result is known modulo `p^r`, where `r` is
/// the input relative precision, and is returned in normal form.
///
/// # Usage
///
/// Use it for the p-adic logarithm of a nonzero value; use [`exp`] for the other direction.
/// Only the unit counts, so `x`, `p x` and `-x` have the same logarithm digits when their
/// units have the same precision. A common mistake is to expect `exp(log(x)) = x` for every
/// `x`: the factors that `log` sends to 0 (such as `p` and `-1`) are lost.
///
/// # Errors
///
/// - `NoValue`: `x` is a zero `O(p^a)`.
///
/// # Examples
///
/// ```
/// use ricemath_padic::{add, from_integer, log, mul};
///
/// fn main() -> Result<(), ricemath_padic::Error> {
///     let a = from_integer(5, 2, 6)?;
///     // log(a^2) = log(a) + log(a)
///     assert_eq!(log(&mul(&a, &a)?)?, add(&log(&a)?, &log(&a)?)?);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`exp`]: the inverse on the disc of convergence.
/// - [`teichmuller`](crate::teichmuller): roots of unity, whose logarithm is 0.
pub fn log(x: &Padic) -> Result<Padic, Error> {
    if x.is_zero() {
        return Err(no_value("the logarithm of zero is not defined"));
    }
    let p = x.prime();
    let r = x.precision();
    let m = modulus(p, r)?;
    let unit = x.unit();
    let value = if p == 2 {
        let w = if r == 1 {
            1
        } else if unit % 4 == 1 {
            unit
        } else {
            m - unit
        };
        log1p(p, w - 1, r)?
    } else {
        let w = pow_mod(unit, p - 1, m);
        mul_mod(log1p(p, w - 1, r)?, inverse(p - 1, m)?, m)
    };
    Padic::normalized(p, 0, value, r)
}

/// The p-adic exponential, defined by `sum x^k / k!` on its convergence disc.
///
/// Requires valuation at least 1 for odd primes, or at least 2 for `p = 2`.
/// A zero `O(p^a)` must satisfy the same bound on `a`. The result has valuation
/// zero and relative precision `min(A, top)`, where `A` is the input absolute
/// precision and `top` is the largest exponent with `p^top <= 2^62`.
///
/// # Usage
///
/// Use it for the p-adic exponential; use [`pow`](crate::pow) for an integer power.
/// The series converges only for `v >= 1` (`p` odd) or `v >= 2` (`p = 2`); a zero `O(p^a)`
/// needs the same bound on `a`.
/// A common mistake is `exp(1)`: 1 is a unit, outside the disc, so there is no p-adic `e`
/// from this call.
///
/// # Errors
///
/// - `NoValue`: `x` is outside the disc of convergence.
///
/// # Examples
///
/// ```
/// use ricemath_padic::{exp, from_integer, log};
///
/// fn main() -> Result<(), ricemath_padic::Error> {
///     let x = from_integer(5, 5, 4)?;
///     assert_eq!(log(&exp(&x)?)?, x);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`log`]: the inverse on this disc.
/// - [`pow`](crate::pow): an integer power, not the exponential function.
pub fn exp(x: &Padic) -> Result<Padic, Error> {
    let p = x.prime();
    let lowest = if p == 2 { 2 } else { 1 };
    if x.valuation() < lowest {
        return Err(no_value(
            "the input is outside the exponential convergence disc",
        ));
    }
    let mut top = 0;
    while prime_power(p, top + 1).is_some() {
        top += 1;
    }
    let b = u32::try_from(x.absolute_precision().min(i64::from(top)))
        .map_err(|_| no_value("the absolute precision is negative"))?;
    let m = modulus(p, b)?;
    if x.is_zero() {
        return Padic::normalized(p, 0, 1, b);
    }
    let mut power = 1;
    let mut factorial_unit = 1;
    let mut factorial_valuation = 0;
    let mut sum = 1;
    for k in 1..=2 * b + 1 {
        power = mul_mod(power, x.unit(), m);
        let (v, unit) = split(p, u64::from(k));
        factorial_unit = mul_mod(factorial_unit, unit, m);
        factorial_valuation += v;
        let exponent = i64::from(k) * i64::from(x.valuation()) - i64::from(factorial_valuation);
        if exponent < i64::from(b) {
            let exponent = u32::try_from(exponent)
                .map_err(|_| no_value("the series term has negative valuation"))?;
            let term = mul_mod(
                mul_mod(power, inverse(factorial_unit, m)?, m),
                modulus(p, exponent)?,
                m,
            );
            sum = (sum + term) % m;
        }
    }
    Padic::normalized(p, 0, sum, b)
}
