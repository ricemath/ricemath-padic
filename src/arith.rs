//! Field arithmetic of p-adic values with precision tracking: sum, difference, negation,
//! product, quotient, inverse and integer power.
//!
//! Status: implemented. Row `ARITHMETIC` writes this module and its test file `tests/arith.rs`,
//! and sets `status: implemented` in `spec/arith.yaml`.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the rules, the
//! citations and the routes):
//!
//! ```text
//! pub fn add(a: &Padic, b: &Padic) -> Result<Padic, Error>
//! pub fn sub(a: &Padic, b: &Padic) -> Result<Padic, Error>
//! pub fn neg(x: &Padic) -> Padic
//! pub fn mul(a: &Padic, b: &Padic) -> Result<Padic, Error>
//! pub fn div(a: &Padic, b: &Padic) -> Result<Padic, Error>
//! pub fn inverse(x: &Padic) -> Result<Padic, Error>
//! pub fn pow(x: &Padic, e: i64) -> Result<Padic, Error>
//! ```
//!
//! Notation: a value is `p^v u` with relative precision `r` and absolute precision `A = v + r`;
//! a zero `O(p^a)` has `v = a`, `u = 0`, `r = 0` (see [`Padic`]). Every result
//! is built with the crate-internal `Padic::normalized(p, val, residue, prec)`.
//!
//! Input rule: two-argument functions need the same prime, else `InvalidInput` `b`.
//!
//! Rules (route O of the fixtures follows them exactly):
//!
//! ```text
//! neg:  u -> p^r - u (same v and r); a zero stays the same zero.
//! add:  A = min(A_a, A_b); w = min(v_a, v_b). If w >= A: the zero O(p^A).
//!       Else residue = sum over the operands t with u_t != 0 and v_t < A of
//!       u_t * p^(v_t - w), modulo p^(A - w); result normalized(p, w, residue, A - w).
//!       (A - w is at most the larger relative precision, so p^(A - w) <= 2^62.)
//! sub:  add(a, neg(b)).
//! mul:  any zero involved: the zero O(p^(v_a + v_b)). Else v = v_a + v_b,
//!       r = min(r_a, r_b), u = u_a u_b mod p^r.
//! div:  b a zero: NoValue. a a zero: the zero O(p^(v_a - v_b)). Else v = v_a - v_b,
//!       r = min(r_a, r_b), u = u_a * u_b^(-1) mod p^r.
//! inverse: a zero: NoValue. Else v = -v, same r, u^(-1) mod p^r.
//! pow:  a zero with e <= 0: NoValue; a zero with e > 0: the zero O(p^(e v)).
//!       Else v = e v, same r, u^e mod p^r (e < 0: (u^(-1))^|e|; e = 0 gives 1 at
//!       precision r). e = i64::MIN must work.
//! Every result valuation with |v| > MAX_VALUATION (compute it in i128): NoValue.
//! ```
//!
//! Use the crate-internal helpers `crate::modular::{mul_mod, pow_mod, inv_mod, prime_power}`
//! and `crate::error::{invalid, no_value}`. Products go through `u128`; nothing allocates.

use crate::error::{invalid, no_value};
use crate::modular::{inv_mod, mul_mod, pow_mod, prime_power};
use crate::{Error, MAX_VALUATION, Padic};

fn same_prime(a: &Padic, b: &Padic) -> Result<(), Error> {
    if a.prime() != b.prime() {
        return Err(invalid("b", "must have the same prime as a"));
    }
    Ok(())
}

fn modulus(x: &Padic) -> Result<u64, Error> {
    prime_power(x.prime(), x.precision())
        .ok_or_else(|| no_value("precision exceeds the modulus bound"))
}

fn valuation(v: i128) -> Result<i64, Error> {
    if v.abs() > i128::from(MAX_VALUATION) {
        return Err(no_value("the valuation is outside +-MAX_VALUATION"));
    }
    i64::try_from(v).map_err(|_| no_value("valuation does not fit"))
}

/// The sum of two values, known to the smaller absolute precision.
///
/// Both operands must have the same prime.
///
/// # Usage
/// Use it to sum two values of one prime; use [`sub`] for a difference. The result is known
/// to the smaller absolute precision `v + r`, not the smaller relative precision `r`.
/// A common mistake is to expect all digits to survive: cancelling leading digits raise the
/// valuation and lower the relative precision, possibly to a zero `O(p^A)`.
///
/// # Errors
/// - `InvalidInput` named `b`: `a` and `b` have different primes.
/// - `NoValue`: the result valuation is outside `+-MAX_VALUATION`.
///
/// # Examples
/// ```
/// use ricemath_padic::{add, from_integer};
///
/// fn main() -> Result<(), ricemath_padic::Error> {
///     let sum = add(&from_integer(5, 7, 4)?, &from_integer(5, 18, 4)?)?;
///     // 25 = 5^2, known modulo 5^4.
///     assert_eq!((sum.valuation(), sum.unit(), sum.precision()), (2, 1, 2));
///     Ok(())
/// }
/// ```
///
/// # See also
/// - [`sub`]: the difference.
/// - [`neg`]: the additive inverse.
/// - [`mul`]: the product, which keeps relative precision instead.
/// - Reading: [Addition](https://en.wikipedia.org/wiki/Addition) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/arith.md#add`.
pub fn add(a: &Padic, b: &Padic) -> Result<Padic, Error> {
    same_prime(a, b)?;
    let absolute = a.absolute_precision().min(b.absolute_precision());
    let w = i64::from(a.valuation().min(b.valuation()));
    if w >= absolute {
        return Padic::normalized(a.prime(), absolute, 0, 0);
    }
    let r = u32::try_from(absolute - w).map_err(|_| no_value("precision does not fit"))?;
    let m =
        prime_power(a.prime(), r).ok_or_else(|| no_value("precision exceeds the modulus bound"))?;
    let mut sum = 0;
    for t in [a, b] {
        if !t.is_zero() && i64::from(t.valuation()) < absolute {
            let shift = u64::try_from(i64::from(t.valuation()) - w)
                .map_err(|_| no_value("negative shift"))?;
            sum = (sum + mul_mod(t.unit(), pow_mod(a.prime(), shift, m), m)) % m;
        }
    }
    Padic::normalized(a.prime(), w, sum, r)
}

/// The difference of two values, known to the smaller absolute precision.
///
/// Both operands must have the same prime.
///
/// # Usage
/// Use it for `a - b` with one prime; it is [`add`] of `a` and [`neg`] of `b`.
/// The result is known to the smaller absolute precision. A common mistake is to read a zero
/// result as exact equality: it only says that `a` and `b` agree modulo `p^A`.
///
/// # Errors
/// - `InvalidInput` named `b`: `a` and `b` have different primes.
/// - `NoValue`: the result valuation is outside `+-MAX_VALUATION`.
///
/// # Examples
/// ```
/// use ricemath_padic::{from_integer, sub};
///
/// fn main() -> Result<(), ricemath_padic::Error> {
///     let difference = sub(&from_integer(5, 7, 4)?, &from_integer(5, 2, 4)?)?;
///     assert_eq!((difference.valuation(), difference.unit(), difference.precision()), (1, 1, 3));
///     Ok(())
/// }
/// ```
///
/// # See also
/// - [`add`]: the sum.
/// - [`neg`]: the additive inverse.
/// - [`div`]: the quotient.
/// - Reading: [Subtraction](https://en.wikipedia.org/wiki/Subtraction) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/arith.md#sub`.
pub fn sub(a: &Padic, b: &Padic) -> Result<Padic, Error> {
    same_prime(a, b)?;
    add(a, &neg(b))
}

/// The additive inverse, preserving valuation and relative precision.
///
/// Every valid value is accepted; a zero stays unchanged.
///
/// # Usage
/// Use it for `-x`; for `a - b` call [`sub`] directly. The unit becomes `p^r - u`.
/// A common mistake is to look for a sign in the unit: it is always a residue in `0..p^r`,
/// so `-1` appears as `p^r - 1`.
///
/// # Examples
/// ```
/// use ricemath_padic::{from_integer, neg};
///
/// fn main() -> Result<(), ricemath_padic::Error> {
///     let minus_one = neg(&from_integer(5, 1, 4)?);
///     assert_eq!((minus_one.valuation(), minus_one.unit()), (0, 624)); // 5^4 - 1
///     Ok(())
/// }
/// ```
///
/// # See also
/// - [`sub`]: the difference of two values.
/// - [`add`]: the sum; a value plus its negative is a zero.
/// - [`inverse`]: the multiplicative inverse, not the additive one.
/// - Reading: [Additive inverse](https://en.wikipedia.org/wiki/Additive_inverse) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/arith.md#neg`.
#[must_use]
pub fn neg(x: &Padic) -> Padic {
    if x.is_zero() {
        return *x;
    }
    // The modulus exists and negation preserves the normal form and valuation.
    let m = prime_power(x.prime(), x.precision()).unwrap_or(1);
    Padic::normalized(
        x.prime(),
        i64::from(x.valuation()),
        m - x.unit(),
        x.precision(),
    )
    .unwrap_or(*x)
}

/// The product, with the smaller relative precision for nonzero operands.
///
/// Both operands must have the same prime. A zero gives `O(p^(v_a + v_b))`.
///
/// # Usage
/// Use it for a product of two values of one prime; use [`pow`] for a repeated factor.
/// The valuations add and the smaller relative precision `r` is kept.
/// A common mistake is to expect the smaller absolute precision, which is the rule of
/// [`add`] and not of a product.
///
/// # Errors
/// - `InvalidInput` named `b`: `a` and `b` have different primes.
/// - `NoValue`: the result valuation is outside `+-MAX_VALUATION`.
///
/// # Examples
/// ```
/// use ricemath_padic::{from_integer, mul};
///
/// fn main() -> Result<(), ricemath_padic::Error> {
///     let product = mul(&from_integer(5, 10, 4)?, &from_integer(5, 3, 4)?)?;
///     // 30 = 5 * 6.
///     assert_eq!((product.valuation(), product.unit(), product.precision()), (1, 6, 4));
///     Ok(())
/// }
/// ```
///
/// # See also
/// - [`div`]: the quotient.
/// - [`pow`]: an integer power.
/// - [`add`]: the sum.
/// - Reading: [Multiplication](https://en.wikipedia.org/wiki/Multiplication) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/arith.md#mul`.
pub fn mul(a: &Padic, b: &Padic) -> Result<Padic, Error> {
    same_prime(a, b)?;
    let v = valuation(i128::from(a.valuation()) + i128::from(b.valuation()))?;
    if a.is_zero() || b.is_zero() {
        return Padic::normalized(a.prime(), v, 0, 0);
    }
    let r = a.precision().min(b.precision());
    let m =
        prime_power(a.prime(), r).ok_or_else(|| no_value("precision exceeds the modulus bound"))?;
    Padic::normalized(a.prime(), v, mul_mod(a.unit(), b.unit(), m), r)
}

/// The quotient, with the smaller relative precision for nonzero operands.
///
/// Both operands must have the same prime; the divisor must be nonzero. A zero numerator gives `O(p^(v_a - v_b))`.
///
/// # Usage
/// Use it for `a / b` with one prime; use [`inverse`] for `1 / b`.
/// For an exact rational with integer parts, [`from_rational`](crate::from_rational) is direct.
/// A common mistake is to divide by a zero `O(p^a)`: such a value may be a small nonzero
/// number that is not known precisely enough, and it is rejected.
///
/// # Errors
/// - `InvalidInput` named `b`: `a` and `b` have different primes.
/// - `NoValue`: `b` is a zero, or the result valuation is outside `+-MAX_VALUATION`.
///
/// # Examples
/// ```
/// use ricemath_padic::{div, from_integer, from_rational};
///
/// fn main() -> Result<(), ricemath_padic::Error> {
///     let third = div(&from_integer(5, 1, 4)?, &from_integer(5, 3, 4)?)?;
///     assert_eq!(third, from_rational(5, 1, 3, 4)?);
///     Ok(())
/// }
/// ```
///
/// # See also
/// - [`mul`]: the product, which undoes a quotient to the common precision.
/// - [`inverse`]: the quotient with numerator 1.
/// - [`from_rational`](crate::from_rational): a quotient of two integers.
/// - Reading: [Division (mathematics)](https://en.wikipedia.org/wiki/Division_(mathematics)) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/arith.md#div`.
/// Open gap: no source text was read; the books of the spec were not on the machine (AGENTS.md section 5).
/// 
/// - Gouvea, F. Q., p-adic Numbers: An Introduction (1997). Role: see-also. Locator: missing. Read: none.
/// - Koblitz, N., p-adic Numbers, p-adic Analysis, and Zeta-Functions (1984). Role: see-also. Locator: missing. Read: none.
pub fn div(a: &Padic, b: &Padic) -> Result<Padic, Error> {
    same_prime(a, b)?;
    if b.is_zero() {
        return Err(no_value("division by zero"));
    }
    let v = valuation(i128::from(a.valuation()) - i128::from(b.valuation()))?;
    if a.is_zero() {
        return Padic::normalized(a.prime(), v, 0, 0);
    }
    let r = a.precision().min(b.precision());
    let m =
        prime_power(a.prime(), r).ok_or_else(|| no_value("precision exceeds the modulus bound"))?;
    let unit = inv_mod(b.unit(), m).ok_or_else(|| no_value("unit has no inverse"))?;
    Padic::normalized(a.prime(), v, mul_mod(a.unit(), unit, m), r)
}

/// The multiplicative inverse, with negated valuation and unchanged relative precision.
///
/// The operand must be nonzero.
///
/// # Usage
/// Use it for `1 / x`; use [`div`] when the numerator is not 1.
/// The valuation changes sign, so a multiple of `p` has an inverse outside `Z_p`.
/// A common mistake is to read this as an inverse modulo `p^r` of the whole number: only
/// the unit is inverted modulo `p^r`.
///
/// # Errors
/// - `NoValue`: `x` is a zero `O(p^a)`.
///
/// # Examples
/// ```
/// use ricemath_padic::{from_integer, from_rational, inverse};
///
/// fn main() -> Result<(), ricemath_padic::Error> {
///     let third = inverse(&from_integer(5, 3, 4)?)?;
///     assert_eq!(third, from_rational(5, 1, 3, 4)?);
///     Ok(())
/// }
/// ```
///
/// # See also
/// - [`div`]: a general quotient.
/// - [`pow`]: `pow(x, -1)` gives the inverse as a power.
/// - [`neg`]: the additive inverse.
/// - Reading: [Modular multiplicative inverse](https://en.wikipedia.org/wiki/Modular_multiplicative_inverse) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/arith.md#inverse`.
/// Open gap: no source text was read; the books of the spec were not on the machine (AGENTS.md section 5).
/// 
/// - Gouvea, F. Q., p-adic Numbers: An Introduction (1997). Role: see-also. Locator: missing. Read: none.
/// - Koblitz, N., p-adic Numbers, p-adic Analysis, and Zeta-Functions (1984). Role: see-also. Locator: missing. Read: none.
pub fn inverse(x: &Padic) -> Result<Padic, Error> {
    if x.is_zero() {
        return Err(no_value("inverse of zero"));
    }
    let m = modulus(x)?;
    let unit = inv_mod(x.unit(), m).ok_or_else(|| no_value("unit has no inverse"))?;
    Padic::normalized(x.prime(), -i64::from(x.valuation()), unit, x.precision())
}

/// The integer power, preserving relative precision for a nonzero operand.
///
/// Zero requires a positive exponent and gives `O(p^(e v))`. All integer exponents are accepted for nonzero values.
///
/// # Usage
/// Use it for `x^e` with any `i64` exponent; for two different factors use [`mul`].
/// `e = 0` gives 1 at the relative precision of a nonzero `x`.
/// A common mistake is a zero `x` with `e <= 0`, including `e = 0`, which has no value.
///
/// # Errors
/// - `NoValue`: `x` is a zero and `e <= 0`, or the result valuation `e v` is outside
///   `+-MAX_VALUATION`.
///
/// # Examples
/// ```
/// use ricemath_padic::{from_integer, pow};
///
/// fn main() -> Result<(), ricemath_padic::Error> {
///     let cube = pow(&from_integer(5, 2, 4)?, 3)?;
///     assert_eq!((cube.valuation(), cube.unit(), cube.precision()), (0, 8, 4));
///     Ok(())
/// }
/// ```
///
/// # See also
/// - [`mul`]: one product.
/// - [`inverse`]: the power `-1`.
/// - [`exp`](crate::exp): the p-adic exponential function, a series and not an integer power.
/// - Reading: [Exponentiation by squaring](https://en.wikipedia.org/wiki/Exponentiation_by_squaring) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/arith.md#pow`.
/// Open gap: no source text was read; the books of the spec were not on the machine (AGENTS.md section 5).
/// 
/// - Gouvea, F. Q., p-adic Numbers: An Introduction (1997). Role: see-also. Locator: missing. Read: none.
/// - Koblitz, N., p-adic Numbers, p-adic Analysis, and Zeta-Functions (1984). Role: see-also. Locator: missing. Read: none.
pub fn pow(x: &Padic, e: i64) -> Result<Padic, Error> {
    if x.is_zero() && e <= 0 {
        return Err(no_value("zero requires a positive exponent"));
    }
    let v = valuation(i128::from(e) * i128::from(x.valuation()))?;
    if x.is_zero() {
        return Padic::normalized(x.prime(), v, 0, 0);
    }
    let m = modulus(x)?;
    let unit = if e < 0 {
        inv_mod(x.unit(), m).ok_or_else(|| no_value("unit has no inverse"))?
    } else {
        x.unit()
    };
    Padic::normalized(
        x.prime(),
        v,
        pow_mod(unit, e.unsigned_abs(), m),
        x.precision(),
    )
}
