//! Roots of integer polynomials modulo `p` and Hensel lifting of simple roots to `Z_p`.
//!
//! Status: implemented. Row `HENSEL-LIFTING` writes this module and its test file
//! `tests/hensel.rs`, and sets `status: implemented` in `spec/hensel.yaml`.
//!
//! Functions to write (keep the signatures exactly):
//!
//! ```text
//! pub fn roots_mod_p(p: u64, coeffs: &[i64], out: &mut [u64]) -> Result<usize, Error>
//! pub fn hensel_lift(p: u64, coeffs: &[i64], a0: u64, prec: u32) -> Result<Padic, Error>
//! pub fn simple_roots(p: u64, coeffs: &[i64], prec: u32, out: &mut [Padic]) -> Result<usize, Error>
//! ```
//!
//! The polynomial is `f(x) = sum coeffs[i] x^i` (coefficients from `x^0` up; reduce each
//! coefficient with `crate::modular::residue`). Constants: `MAX_TRIAL_PRIME = 2^20`,
//! at most 33 coefficients (degree 32); define them as private constants of this module.
//!
//! `roots_mod_p`: every `t` in `0..p` with `f(t) = 0 mod p`, ascending, by trial (Horner
//! modulo `p`); writes them into `out` and returns the count. Checks in order: `p` a prime
//! and `p <= 2^20` (`InvalidInput` `p`); `coeffs` 1 to 33 values (`InvalidInput`
//! `coeffs`); `out.len() >= coeffs.len() - 1` (`InvalidInput` `out`). `NoValue` when every
//! coefficient is `0 mod p` (every residue is a root).
//!
//! `hensel_lift`: the root `a` of `f` in `Z_p` with `a = a0 mod p`, for a simple root
//! (`f(a0) = 0 mod p` and `f'(a0) != 0 mod p`), to absolute precision `prec`: the result is
//! `Padic::normalized(p, 0, a mod p^prec, prec)` (a root `0 mod p^prec` gives the zero
//! `O(p^prec)`). Method: Newton `t <- t - f(t) / f'(t)` modulo `p^prec` from `t = a0`; each
//! step doubles the correct digits, so `ceil(log2(prec)) + 1` steps suffice. Checks in
//! order: `p` a prime (`InvalidInput` `p`); `coeffs` 1 to 33 values; `a0 < p` (`InvalidInput`
//! `a0`); `prec >= 1` and `p^prec <= 2^62` (`InvalidInput` `prec`). `NoValue` when `a0` is not
//! a root modulo `p` or not a simple one.
//!
//! `simple_roots`: the lifts (as `hensel_lift`) of every root `t` of `roots_mod_p` with
//! `f'(t) != 0 mod p`, ascending by `t`, into `out`; returns the count. Checks in order:
//! `p` (prime, `<= 2^20`), `coeffs`, `prec`, `out` (`out.len() >= coeffs.len() - 1`).
//! `NoValue` when every coefficient is `0 mod p`.

use crate::Padic;
use crate::error::{Error, invalid, no_value};
use crate::modular::{check_prime, inv_mod, mul_mod, prime_power, residue};

const MAX_TRIAL_PRIME: u64 = 1 << 20;
const MAX_COEFFICIENTS: usize = 33;

fn check_trial(p: u64) -> Result<(), Error> {
    check_prime("p", p)?;
    if p > MAX_TRIAL_PRIME {
        return Err(invalid("p", "must be at most 2^20"));
    }
    Ok(())
}

fn check_coeffs(coeffs: &[i64]) -> Result<(), Error> {
    if coeffs.is_empty() || coeffs.len() > MAX_COEFFICIENTS {
        return Err(invalid("coeffs", "must contain 1 to 33 coefficients"));
    }
    Ok(())
}

fn check_precision(p: u64, prec: u32) -> Result<u64, Error> {
    prime_power(p, prec)
        .filter(|_| prec > 0)
        .ok_or_else(|| invalid("prec", "must be at least 1 with p^prec <= 2^62"))
}

fn check_out(coeffs: &[i64], size: usize) -> Result<(), Error> {
    if size < coeffs.len() - 1 {
        return Err(invalid("out", "must have room for the degree"));
    }
    Ok(())
}

fn reduce(coeffs: &[i64], m: u64) -> [u64; MAX_COEFFICIENTS] {
    let mut reduced = [0; MAX_COEFFICIENTS];
    for (slot, c) in reduced.iter_mut().zip(coeffs) {
        *slot = residue(i128::from(*c), m);
    }
    reduced
}

// Simultaneous Horner recurrences avoid forming degree times coefficient.
fn evaluate(coeffs: &[u64; MAX_COEFFICIENTS], x: u64, m: u64) -> (u64, u64) {
    let (mut value, mut derivative) = (0, 0);
    for c in coeffs.iter().rev() {
        derivative = (mul_mod(derivative, x, m) + value) % m;
        value = (mul_mod(value, x, m) + c) % m;
    }
    (value, derivative)
}

fn nonzero(coeffs: &[u64; MAX_COEFFICIENTS], p: u64) -> Result<(), Error> {
    if coeffs.iter().all(|c| c % p == 0) {
        return Err(no_value("every residue is a root"));
    }
    Ok(())
}

fn lift(
    p: u64,
    coeffs: &[u64; MAX_COEFFICIENTS],
    a0: u64,
    prec: u32,
    m: u64,
) -> Result<Padic, Error> {
    let (value, derivative) = evaluate(coeffs, a0, p);
    if value != 0 || derivative == 0 {
        return Err(no_value("a0 must be a simple root modulo p"));
    }
    let mut root = a0;
    let mut digits = 1;
    while digits < prec {
        let (value, derivative) = evaluate(coeffs, root, m);
        let inverse =
            inv_mod(derivative, m).ok_or_else(|| no_value("derivative is not invertible"))?;
        let correction = mul_mod(value, inverse, m);
        root = (root + m - correction) % m;
        digits *= 2;
    }
    Padic::normalized(p, 0, root, prec)
}

/// Finds all roots of the integer polynomial modulo `p`, in ascending order.
/// Coefficients run from constant term upward. Results have one digit of precision.
///
/// # Errors
/// Checks `p` (prime, at most `2^20`), `coeffs` (1 to 33 entries), then `out`
/// (at least degree entries). Returns `NoValue` for a zero polynomial modulo `p`.
///
/// # Example
/// ```
/// let mut out = [0; 2];
/// assert_eq!(ricemath_padic::hensel::roots_mod_p(7, &[-2, 0, 1], &mut out), Ok(2));
/// assert_eq!(out, [3, 4]);
/// ```
pub fn roots_mod_p(p: u64, coeffs: &[i64], out: &mut [u64]) -> Result<usize, Error> {
    check_trial(p)?;
    check_coeffs(coeffs)?;
    check_out(coeffs, out.len())?;
    let reduced = reduce(coeffs, p);
    nonzero(&reduced, p)?;
    let mut count = 0;
    for t in 0..p {
        if evaluate(&reduced, t, p).0 == 0 {
            *out.get_mut(count)
                .ok_or_else(|| invalid("out", "too short"))? = t;
            count += 1;
        }
    }
    Ok(count)
}

/// Lifts a simple root `a0` by modular Newton iteration to absolute precision `prec`.
/// A zero residue is returned as `O(p^prec)`; other results are normalized.
///
/// # Errors
/// Checks `p` prime, `coeffs` (1 to 33 entries), `a0 < p`, then
/// `prec >= 1` with `p^prec <= 2^62`. Returns `NoValue` if `a0` is not a simple root.
///
/// # Example
/// ```
/// let x = ricemath_padic::hensel::hensel_lift(7, &[-2, 0, 1], 3, 2).unwrap();
/// assert_eq!((x.unit(), x.precision()), (10, 2));
/// ```
pub fn hensel_lift(p: u64, coeffs: &[i64], a0: u64, prec: u32) -> Result<Padic, Error> {
    check_prime("p", p)?;
    check_coeffs(coeffs)?;
    if a0 >= p {
        return Err(invalid("a0", "must be below p"));
    }
    let m = check_precision(p, prec)?;
    lift(p, &reduce(coeffs, m), a0, prec, m)
}

/// Lifts all simple roots modulo `p` to absolute precision `prec`, ordered modulo `p`.
/// Coefficients run from constant term upward; results use the normal form of `Padic`.
///
/// # Errors
/// Checks `p` (prime, at most `2^20`), `coeffs` (1 to 33 entries),
/// `prec >= 1` with `p^prec <= 2^62`, then `out` (at least degree entries).
/// Returns `NoValue` for a zero polynomial modulo `p`.
///
/// # Example
/// ```
/// use ricemath_padic::Padic;
/// let mut out = [Padic::zero(7, 0).unwrap(); 2];
/// assert_eq!(ricemath_padic::hensel::simple_roots(7, &[-2, 0, 1], 2, &mut out), Ok(2));
/// assert_eq!((out[0].unit(), out[1].unit()), (10, 39));
/// ```
pub fn simple_roots(p: u64, coeffs: &[i64], prec: u32, out: &mut [Padic]) -> Result<usize, Error> {
    check_trial(p)?;
    check_coeffs(coeffs)?;
    let m = check_precision(p, prec)?;
    check_out(coeffs, out.len())?;
    let reduced = reduce(coeffs, m);
    nonzero(&reduced, p)?;
    let mut count = 0;
    for t in 0..p {
        let (value, derivative) = evaluate(&reduced, t, p);
        if value == 0 && derivative != 0 {
            *out.get_mut(count)
                .ok_or_else(|| invalid("out", "too short"))? = lift(p, &reduced, t, prec, m)?;
            count += 1;
        }
    }
    Ok(count)
}

/// Returns the lower Newton polygon vertices, in increasing coefficient index.
/// Coefficients run from the constant term upward; zero coefficients are omitted.
/// Collinear interior points are omitted. All valuations are exact.
///
/// # Errors
/// Checks, in order: `p` is prime; `coeffs` contains 1 to 33 entries and is not
/// identically zero; `out` has at least `coeffs.len()` entries. Failures are
/// `Error::InvalidInput` naming the argument.
///
/// # Examples
/// ```
/// let mut out = [(0, 0); 3];
/// assert_eq!(ricemath_padic::hensel::newton_polygon(2, &[4, 0, 1], &mut out), Ok(2));
/// assert_eq!(&out[..2], &[(0, 2), (2, 0)]);
/// ```
pub fn newton_polygon(p: u64, coeffs: &[i64], out: &mut [(u32, u32)]) -> Result<usize, Error> {
    check_prime("p", p)?;
    check_coeffs(coeffs)?;
    if coeffs.iter().all(|c| *c == 0) {
        return Err(invalid("coeffs", "must not be identically zero"));
    }
    if out.len() < coeffs.len() {
        return Err(invalid("out", "must have room for every coefficient"));
    }
    let mut count = 0;
    for (index, coefficient) in coeffs.iter().enumerate().filter(|(_, c)| **c != 0) {
        let mut unit = coefficient.unsigned_abs();
        let mut valuation = 0;
        while unit % p == 0 {
            unit /= p;
            valuation += 1;
        }
        let point = (
            u32::try_from(index).map_err(|_| no_value("index overflow"))?,
            valuation,
        );
        while count >= 2 {
            let a = *out
                .get(count - 2)
                .ok_or_else(|| invalid("out", "too short"))?;
            let b = *out
                .get(count - 1)
                .ok_or_else(|| invalid("out", "too short"))?;
            if turn(a, b, point) > 0 {
                break;
            }
            count -= 1;
        }
        *out.get_mut(count)
            .ok_or_else(|| invalid("out", "too short"))? = point;
        count += 1;
    }
    Ok(count)
}

fn turn(a: (u32, u32), b: (u32, u32), c: (u32, u32)) -> i128 {
    (i128::from(b.0) - i128::from(a.0)) * (i128::from(c.1) - i128::from(a.1))
        - (i128::from(b.1) - i128::from(a.1)) * (i128::from(c.0) - i128::from(a.0))
}

/// Returns distinct root valuations as reduced `(numerator, denominator, count)`
/// triples, in ascending order. Each lower hull segment gives minus its slope,
/// with multiplicity its horizontal length. Roots at zero are omitted.
///
/// # Errors
/// Checks, in order: prime `p`; 1 to 33 coefficients, not all zero; output capacity
/// at least `coeffs.len()`. Returns `Error::InvalidInput` naming a failed argument.
///
/// # Examples
/// ```
/// let mut out = [(0, 0, 0); 3];
/// assert_eq!(ricemath_padic::hensel::root_valuations(2, &[4, 0, 1], &mut out), Ok(1));
/// assert_eq!(out[0], (1, 1, 2));
/// ```
pub fn root_valuations(
    p: u64,
    coeffs: &[i64],
    out: &mut [(i64, u64, u32)],
) -> Result<usize, Error> {
    let mut vertices = [(0, 0); MAX_COEFFICIENTS];
    // A bounded prefix propagates the caller's capacity check in argument order.
    let capacity = out.len().min(MAX_COEFFICIENTS);
    let hull = vertices
        .get_mut(..capacity)
        .ok_or_else(|| invalid("out", "too short"))?;
    let size = newton_polygon(p, coeffs, hull)?;
    let mut count = 0;
    for segment in hull
        .get(..size)
        .ok_or_else(|| invalid("out", "too short"))?
        .windows(2)
        .rev()
    {
        let a = segment.first().ok_or_else(|| no_value("missing vertex"))?;
        let b = segment.last().ok_or_else(|| no_value("missing vertex"))?;
        let numerator = i64::from(a.1) - i64::from(b.1);
        let width = b.0 - a.0;
        let mut divisor = numerator.unsigned_abs();
        let mut remainder = u64::from(width);
        while remainder != 0 {
            (divisor, remainder) = (remainder, divisor % remainder);
        }
        let signed = i64::try_from(divisor).map_err(|_| no_value("divisor overflow"))?;
        *out.get_mut(count)
            .ok_or_else(|| invalid("out", "too short"))? =
            (numerator / signed, u64::from(width) / divisor, width);
        count += 1;
    }
    Ok(count)
}
