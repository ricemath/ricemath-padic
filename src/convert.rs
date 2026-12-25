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
/// # Usage
/// Use it to enter an integer `n` (any `i128`); use [`from_rational`] for a fraction.
/// `p` must be a prime; `prec >= 1` is a number of base-`p` digits with `p^prec <= 2^62`.
/// A common mistake is to read `prec` as an absolute precision: it is relative, so a
/// multiple of `p^v` is known modulo `p^(v + prec)`.
///
/// # Errors
/// - `InvalidInput` named `p`: `p` is not a prime (checked first).
/// - `InvalidInput` named `prec`: `prec` is 0, or `p^prec > 2^62`.
///
/// # Examples
/// ```
/// use ricemath_padic::from_integer;
///
/// fn main() -> Result<(), ricemath_padic::Error> {
///     let x = from_integer(3, -18, 4)?; // -18 = 3^2 * (-2), and -2 = 79 mod 81
///     assert_eq!((x.valuation(), x.unit(), x.precision()), (2, 79, 4));
///     Ok(())
/// }
/// ```
///
/// # See also
/// - [`from_rational`]: the same conversion for `num / den`.
/// - [`from_digits`](crate::from_digits): a value from its base-`p` digits.
/// - [`digits`](crate::digits): the digits of the unit of the result.
/// - Reading: [P-adic number](https://en.wikipedia.org/wiki/P-adic_number) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/convert.md#from_integer`.
/// Open gap: no source text was read; the books of the spec were not on the machine (AGENTS.md section 5).
/// 
/// - Gouvea, F. Q., p-adic Numbers: An Introduction (1997). Role: see-also. Locator: missing. Read: none.
/// - Koblitz, N., p-adic Numbers, p-adic Analysis, and Zeta-Functions (1984). Role: see-also. Locator: missing. Read: none.
pub fn from_integer(p: u64, n: i128, prec: u32) -> Result<Padic, Error> {
    from_rational(p, n, 1, prec)
}

/// The rational `num / den` as a p-adic value of relative precision `prec`; `num = 0` gives
/// the zero `O(p^prec)`.
///
/// # Usage
/// Use it to enter `num / den` (each an `i128`); use [`from_integer`] when `den` is 1.
/// `p` must be a prime; `prec >= 1` is a relative precision with `p^prec <= 2^62`.
/// `den` may be a multiple of `p`: the valuation is then negative when `num` has fewer
/// factors `p`. A common mistake is to swap `num` and `den`, or to pass `den = 0`.
///
/// # Errors
/// - `InvalidInput` named `p`: `p` is not a prime (checked first).
/// - `InvalidInput` named `den`: `den` is 0.
/// - `InvalidInput` named `prec`: `prec` is 0, or `p^prec > 2^62`.
///
/// # Examples
/// ```
/// use ricemath_padic::from_rational;
///
/// fn main() -> Result<(), ricemath_padic::Error> {
///     let third = from_rational(5, 1, 3, 4)?; // 3 * 417 = 1 mod 625
///     assert_eq!((third.valuation(), third.unit(), third.precision()), (0, 417, 4));
///     Ok(())
/// }
/// ```
///
/// # See also
/// - [`from_integer`]: the case `den = 1`.
/// - [`to_rational`](crate::to_rational): the inverse, for small fractions.
/// - [`div`](crate::div): the quotient of two p-adic values.
/// - Reading: [Rational number](https://en.wikipedia.org/wiki/Rational_number) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/convert.md#from_rational`.
/// Open gap: no source text was read; the books of the spec were not on the machine (AGENTS.md section 5).
/// 
/// - Gouvea, F. Q., p-adic Numbers: An Introduction (1997). Role: see-also. Locator: missing. Read: none.
/// - Koblitz, N., p-adic Numbers, p-adic Analysis, and Zeta-Functions (1984). Role: see-also. Locator: missing. Read: none.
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

#[cfg(test)]
mod mutant_tests {
    use super::split;

    #[test]
    fn split_keeps_the_integer_sign() {
        // The signed units of 2 and -2 modulo 125 are 2 and 123.
        assert_eq!(split(5, 2, 125), (0, 2));
        assert_eq!(split(5, -2, 125), (0, 123));
    }
}
