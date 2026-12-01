//! Conversions from integers and rationals to [`Padic`] values.
//!
//! Status: implemented (seed). Spec `spec/convert.yaml`; tests `tests/convert.rs`.

use crate::error::{Error, invalid};
use crate::modular::{check_prime, inv_mod, mul_mod, prime_power, residue, split_valuation};
use crate::padic::Padic;

/// Checks a precision: at least 1 and `p^prec <= MAX_MODULUS`; returns `p^prec`.
fn modulus(p: u64, prec: u32) -> Result<u64, Error> {
    prime_power(p, prec)
        .filter(|_| prec >= 1)
        .ok_or_else(|| invalid("prec", "must be at least 1 with p^prec <= 2^62"))
}

/// The unit part of `|n|` modulo `m` with the sign of `n`, and the valuation of `n != 0`.
fn split(p: u64, n: i128, m: u64) -> (u32, u64) {
    let (v, rest) = split_valuation(p, n.unsigned_abs());
    let r = residue(i128::try_from(rest % u128::from(m)).unwrap_or(0), m);
    (v, if n < 0 { (m - r) % m } else { r })
}

/// The integer `n` as a p-adic value of relative precision `prec`; `n = 0` gives the zero
/// `O(p^prec)`.
///
/// # Errors
///
/// `InvalidInput` `p` (not a prime), then `InvalidInput` `prec` (0, or `p^prec > 2^62`).
///
/// # Example
///
/// ```
/// let x = ricemath_padic::convert::from_integer(3, -18, 4).unwrap();
/// assert_eq!((x.valuation(), x.unit(), x.precision()), (2, 79, 4)); // -2 = 79 mod 81
/// ```
pub fn from_integer(p: u64, n: i128, prec: u32) -> Result<Padic, Error> {
    from_rational(p, n, 1, prec)
}

/// The rational `num / den` as a p-adic value of relative precision `prec`; `num = 0` gives
/// the zero `O(p^prec)`.
///
/// # Errors
///
/// `InvalidInput` `p` (not a prime), `InvalidInput` `den` (`den = 0`), `InvalidInput`
/// `prec` (0, or `p^prec > 2^62`), in this order.
///
/// # Example
///
/// ```
/// let x = ricemath_padic::convert::from_rational(5, 1, 3, 4).unwrap();
/// assert_eq!((x.valuation(), x.unit(), x.precision()), (0, 417, 4)); // 3 * 417 = 1 mod 625
/// ```
pub fn from_rational(p: u64, num: i128, den: i128, prec: u32) -> Result<Padic, Error> {
    check_prime("p", p)?;
    if den == 0 {
        return Err(invalid("den", "must not be 0"));
    }
    let m = modulus(p, prec)?;
    if num == 0 {
        return Padic::normalized(p, 0, 0, prec);
    }
    let (a, un) = split(p, num, m);
    let (b, ud) = split(p, den, m);
    let unit = mul_mod(un, inv_mod(ud, m).unwrap_or(0), m);
    Padic::normalized(p, i64::from(a) - i64::from(b), unit, prec)
}
