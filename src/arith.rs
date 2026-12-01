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
/// # Errors
///
/// Different primes give `InvalidInput` for `b`; an out-of-range result valuation gives `NoValue`.
///
/// # Example
///
/// ```
/// let x = ricemath_padic::Padic::new(5, 0, 1, 3).unwrap();
/// assert_eq!(ricemath_padic::arith::add(&x, &x).unwrap().unit(), 2);
/// ```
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
/// # Errors
///
/// Different primes give `InvalidInput` for `b`; an out-of-range result valuation gives `NoValue`.
///
/// # Example
///
/// ```
/// let x = ricemath_padic::Padic::new(5, 0, 1, 3).unwrap();
/// assert_eq!(ricemath_padic::arith::sub(&x, &x).unwrap().is_zero(), true);
/// ```
pub fn sub(a: &Padic, b: &Padic) -> Result<Padic, Error> {
    same_prime(a, b)?;
    add(a, &neg(b))
}

/// The additive inverse, preserving valuation and relative precision.
///
/// Every valid value is accepted; a zero stays unchanged.
///
/// # Errors
///
/// This function is infallible for valid `Padic` values.
///
/// # Example
///
/// ```
/// let x = ricemath_padic::Padic::new(5, 0, 1, 3).unwrap();
/// assert_eq!(ricemath_padic::arith::neg(&x).unit(), 124);
/// ```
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
/// # Errors
///
/// Different primes give `InvalidInput` for `b`; an out-of-range valuation gives `NoValue`.
///
/// # Example
///
/// ```
/// let x = ricemath_padic::Padic::new(5, 0, 1, 3).unwrap();
/// assert_eq!(ricemath_padic::arith::mul(&x, &x).unwrap().unit(), 1);
/// ```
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
/// # Errors
///
/// Different primes give `InvalidInput` for `b`; a zero divisor or out-of-range valuation gives `NoValue`.
///
/// # Example
///
/// ```
/// let x = ricemath_padic::Padic::new(5, 0, 1, 3).unwrap();
/// assert_eq!(ricemath_padic::arith::div(&x, &x).unwrap().unit(), 1);
/// ```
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
/// # Errors
///
/// A zero operand or out-of-range valuation gives `NoValue`.
///
/// # Example
///
/// ```
/// let x = ricemath_padic::Padic::new(5, 0, 1, 3).unwrap();
/// assert_eq!(ricemath_padic::arith::inverse(&x).unwrap().unit(), 1);
/// ```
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
/// # Errors
///
/// Zero with a nonpositive exponent or an out-of-range valuation gives `NoValue`.
///
/// # Example
///
/// ```
/// let x = ricemath_padic::Padic::new(5, 0, 1, 3).unwrap();
/// assert_eq!(ricemath_padic::arith::pow(&x, -3).unwrap().unit(), 1);
/// ```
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
