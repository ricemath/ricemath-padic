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
use crate::modular::{check_prime, inv_mod, mul_mod, prime_power, residue, split_valuation};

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
/// # Usage
/// Use it for the roots modulo `p` only; use [`simple_roots`] for lifts to more digits.
/// `p` is a prime `<= 2^20`; `coeffs` has 1 to 33 entries, constant term first; `out` needs
/// at least `coeffs.len() - 1` entries. Double roots are listed once.
/// A common mistake is to give the leading coefficient first.
///
/// # Errors
/// - `InvalidInput` named `p`: not a prime, or above `2^20`.
/// - `InvalidInput` named `coeffs`: empty, or more than 33 entries.
/// - `InvalidInput` named `out`: shorter than `coeffs.len() - 1`.
/// - `NoValue`: every coefficient is `0 mod p`, so every residue is a root.
///
/// # Examples
/// ```
/// use ricemath_padic::roots_mod_p;
///
/// fn main() -> Result<(), ricemath_padic::Error> {
///     let mut out = [0; 2];
///     let n = roots_mod_p(7, &[-2, 0, 1], &mut out)?; // x^2 - 2
///     assert_eq!(out[..n], [3, 4]);
///     Ok(())
/// }
/// ```
///
/// # See also
/// - [`simple_roots`]: lifts every simple root to a chosen precision.
/// - [`hensel_lift`]: lifts one chosen root.
/// - Reading: [Modular arithmetic](https://en.wikipedia.org/wiki/Modular_arithmetic) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/hensel.md#roots_mod_p`.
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
/// # Usage
/// Use it to lift one known simple root; use [`simple_roots`] to find and lift all of them.
/// `p` is a prime; `coeffs` has 1 to 33 entries, constant term first; `a0 < p`; `prec >= 1`
/// with `p^prec <= 2^62`. `prec` is the absolute precision.
/// A common mistake is to pass a double root (`f'(a0) = 0 mod p`), which is not lifted.
///
/// # Errors
/// - `InvalidInput` named `p`: not a prime (checked first).
/// - `InvalidInput` named `coeffs`: empty, or more than 33 entries.
/// - `InvalidInput` named `a0`: `a0 >= p`.
/// - `InvalidInput` named `prec`: `prec` is 0, or `p^prec > 2^62`.
/// - `NoValue`: `a0` is not a root modulo `p`, or not a simple one.
///
/// # Examples
/// ```
/// use ricemath_padic::hensel_lift;
///
/// fn main() -> Result<(), ricemath_padic::Error> {
///     let root = hensel_lift(7, &[-2, 0, 1], 3, 2)?; // 10^2 = 2 mod 49
///     assert_eq!((root.valuation(), root.unit(), root.precision()), (0, 10, 2));
///     Ok(())
/// }
/// ```
///
/// # See also
/// - [`roots_mod_p`]: finds the starting values `a0`.
/// - [`simple_roots`]: the batch form for all simple roots.
/// - [`sqrt`](crate::sqrt): square roots of a p-adic value.
/// - Reading: [Hensel's lemma](https://en.wikipedia.org/wiki/Hensel%27s_lemma) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/hensel.md#hensel_lift`.
/// Open gap: no source text was read; the books of the spec were not on the machine (AGENTS.md section 5).
/// 
/// - Gouvea, F. Q., p-adic Numbers: An Introduction (1997). Role: see-also. Locator: missing. Read: none.
/// - Koblitz, N., p-adic Numbers, p-adic Analysis, and Zeta-Functions (1984). Role: see-also. Locator: missing. Read: none.
/// - Cohen, H., A Course in Computational Algebraic Number Theory (1993). Role: see-also. Locator: missing. Read: none.
pub fn hensel_lift(p: u64, coeffs: &[i64], a0: u64, prec: u32) -> Result<Padic, Error> {
    check_prime("p", p)?;
    check_coeffs(coeffs)?;
    if a0 >= p {
        return Err(invalid("a0", "must be below p"));
    }
    let m = check_precision(p, prec)?;
    lift(p, &reduce(coeffs, m), a0, prec, m)
}

// Probe at the largest supported modulus. Only a vanishing residue needs exact
// checked arithmetic to distinguish a zero derivative from a large valuation.
fn general_derivative(p: u64, coeffs: &[i64], a0: u64) -> Result<u32, Error> {
    let mut modulus = 1_u64;
    while let Some(next) = modulus.checked_mul(p).filter(|m| *m <= 1 << 62) {
        modulus = next;
    }
    let derivative = evaluate(&reduce(coeffs, modulus), a0 % modulus, modulus).1;
    if derivative != 0 {
        return Ok(split_valuation(p, u128::from(derivative)).0);
    }
    let (mut value, mut derivative) = (0_i128, 0_i128);
    for coefficient in coeffs.iter().rev() {
        derivative = derivative
            .checked_mul(i128::from(a0))
            .and_then(|n| n.checked_add(value))
            .ok_or_else(|| no_value("derivative valuation exceeds arithmetic capacity"))?;
        value = value
            .checked_mul(i128::from(a0))
            .and_then(|n| n.checked_add(i128::from(*coefficient)))
            .ok_or_else(|| no_value("derivative valuation exceeds arithmetic capacity"))?;
    }
    if derivative == 0 {
        return Err(no_value("derivative is zero at a0"));
    }
    Ok(split_valuation(p, derivative.unsigned_abs()).0)
}

/// Lifts a root satisfying the general Hensel condition to absolute precision `prec`.
/// With `d = v_p(f'(a0))` and `e = v_p(f(a0))`, requires `e > 2d`.
/// The root agrees with `a0` modulo `p^(e-d)`; an exact root stays fixed.
///
/// # Usage
/// Supply a prime, 1 to 33 constant-first coefficients, and `a0 < p^k`, where
/// `p^k <= 2^62` (including `k = 0`). The derivative must be nonzero.
/// Newton iteration divides out `p^d` before inversion and works modulo
/// `p^(prec+2d) <= 2^62`. The normalized result has absolute precision `prec`.
///
/// # Errors
/// Checks prime `p`, coefficient count, `k`, `a0`, then positive `prec` with
/// `p^prec <= 2^62`; failures are `InvalidInput` naming that argument.
/// `InvalidInput` named `prec` also means `p^(prec+2d) > 2^62`.
/// `NoValue` means a zero derivative, `e <= 2d`, or arithmetic capacity exceeded
/// while resolving a derivative that vanishes modulo the largest supported power.
///
/// # Examples
/// ```
/// let root = ricemath_padic::hensel::hensel_lift_general(2, &[-17, 0, 1], 1, 1, 8)?;
/// assert_eq!(root.unit() * root.unit() % 256, 17);
/// # Ok::<(), ricemath_padic::Error>(())
/// ```
///
/// # See also
/// - [`hensel_lift`]: the case with a unit derivative.
/// - [`simple_roots`]: finds and lifts simple roots modulo `p`.
/// - Reading: [Hensel's lemma](https://en.wikipedia.org/wiki/Hensel%27s_lemma) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/hensel.md#hensel_lift_general`.
/// Open gap: no source text was read; the books of the spec were not on the machine (AGENTS.md section 5).
/// 
/// - Gouvea, F. Q., p-adic Numbers: An Introduction (1997). Role: see-also. Locator: missing. Read: none.
/// - Koblitz, N., p-adic Numbers, p-adic Analysis, and Zeta-Functions (1984). Role: see-also. Locator: missing. Read: none.
/// - Cohen, H., A Course in Computational Algebraic Number Theory (1993). Role: see-also. Locator: missing. Read: none.
pub fn hensel_lift_general(
    p: u64,
    coeffs: &[i64],
    a0: u64,
    k: u32,
    prec: u32,
) -> Result<Padic, Error> {
    check_prime("p", p)?;
    check_coeffs(coeffs)?;
    let bound = prime_power(p, k).ok_or_else(|| invalid("k", "p^k must be at most 2^62"))?;
    if a0 >= bound {
        return Err(invalid("a0", "must be below p^k"));
    }
    let output_modulus = check_precision(p, prec)?;
    let d = general_derivative(p, coeffs, a0)?;
    let modulus = check_precision(p, prec + 2 * d)?;
    let divisor = prime_power(p, d).ok_or_else(|| no_value("valuation overflow"))?;
    let reduced = reduce(coeffs, modulus);
    if evaluate(&reduced, a0 % modulus, modulus).0 % (divisor * divisor * p) != 0 {
        return Err(no_value("general Hensel condition e > 2d is not satisfied"));
    }
    let quotient_modulus = modulus / divisor;
    let mut root = a0 % quotient_modulus;
    let mut digits = d + 1;
    while digits < prec + d {
        let (value, derivative) = evaluate(&reduced, root, modulus);
        let inverse = inv_mod(derivative / divisor, quotient_modulus)
            .ok_or_else(|| no_value("divided derivative is not invertible"))?;
        let correction = mul_mod(value / divisor, inverse, quotient_modulus);
        root = (root + quotient_modulus - correction) % quotient_modulus;
        digits = 2 * digits - d;
    }
    Padic::normalized(p, 0, root % output_modulus, prec)
}

/// Lifts all simple roots modulo `p` to absolute precision `prec`, ordered modulo `p`.
/// Coefficients run from constant term upward; results use the normal form of `Padic`.
///
/// # Usage
/// Use it to get all simple roots in `Z_p`; use [`hensel_lift`] for one known root.
/// `p` is a prime `<= 2^20`; `coeffs` has 1 to 33 entries, constant term first; `prec >= 1`
/// with `p^prec <= 2^62`; `out` needs at least `coeffs.len() - 1` entries.
/// A common mistake is to expect double roots: they are skipped without an error.
///
/// # Errors
/// - `InvalidInput` named `p`: not a prime, or above `2^20`.
/// - `InvalidInput` named `coeffs`: empty, or more than 33 entries.
/// - `InvalidInput` named `prec`: `prec` is 0, or `p^prec > 2^62`.
/// - `InvalidInput` named `out`: shorter than `coeffs.len() - 1`.
/// - `NoValue`: every coefficient is `0 mod p`.
///
/// # Examples
/// ```
/// use ricemath_padic::{Padic, simple_roots};
///
/// fn main() -> Result<(), ricemath_padic::Error> {
///     let mut out = [Padic::zero(7, 0)?; 2];
///     let n = simple_roots(7, &[-2, 0, 1], 2, &mut out)?;
///     assert_eq!(n, 2);
///     assert_eq!((out[0].unit(), out[1].unit()), (10, 39));
///     Ok(())
/// }
/// ```
///
/// # See also
/// - [`hensel_lift`]: lifts one chosen root.
/// - [`roots_mod_p`]: the roots modulo `p` only, double roots included.
/// - Reading: [Zero of a function](https://en.wikipedia.org/wiki/Zero_of_a_function) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/hensel.md#simple_roots`.
/// Open gap: no source text was read; the books of the spec were not on the machine (AGENTS.md section 5).
/// 
/// - Gouvea, F. Q., p-adic Numbers: An Introduction (1997). Role: see-also. Locator: missing. Read: none.
/// - Koblitz, N., p-adic Numbers, p-adic Analysis, and Zeta-Functions (1984). Role: see-also. Locator: missing. Read: none.
/// - Cohen, H., A Course in Computational Algebraic Number Theory (1993). Role: see-also. Locator: missing. Read: none.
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
/// # Usage
/// Use it to inspect the slopes that determine root valuations over an algebraic
/// closure of `Q_p`. Supply a prime `p`, 1 to 33 coefficients in constant-first
/// order, and space in `out` for every coefficient. At least one coefficient must
/// be nonzero. Only the returned number of entries in `out` contains vertices.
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
///
/// # See also
/// - [`root_valuations`]: converts polygon slopes to root valuations and multiplicities.
/// - [`hensel_lift`]: lifts a known simple root modulo `p`.
/// - Reading: [Newton polygon](https://en.wikipedia.org/wiki/Newton_polygon) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/hensel.md#newton_polygon`.
/// Open gap: no source text was read; the books of the spec were not on the machine (AGENTS.md section 5).
/// 
/// - Gouvea, F. Q., p-adic Numbers: An Introduction (1997). Role: see-also. Locator: missing. Read: none.
/// - Koblitz, N., p-adic Numbers, p-adic Analysis, and Zeta-Functions (1984). Role: see-also. Locator: missing. Read: none.
/// - Cohen, H., A Course in Computational Algebraic Number Theory (1993). Role: see-also. Locator: missing. Read: none.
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
        let point = (
            u32::try_from(index).map_err(|_| no_value("index overflow"))?,
            split_valuation(p, u128::from(coefficient.unsigned_abs())).0,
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
/// # Usage
/// Use it to find the valuations and multiplicities of nonzero roots over an
/// algebraic closure of `Q_p`. Supply a prime `p`, 1 to 33 coefficients in
/// constant-first order, and space in `out` for every coefficient. At least one
/// coefficient must be nonzero. Read only the returned number of triples;
/// a valuation does not guarantee that a root belongs to `Q_p` itself.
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
///
/// # See also
/// - [`newton_polygon`]: returns the vertices used to compute these valuations.
/// - [`simple_roots`]: lifts all simple roots modulo `p` to p-adic values.
/// - Reading: [Newton polygon](https://en.wikipedia.org/wiki/Newton_polygon) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/hensel.md#root_valuations`.
/// Open gap: no source text was read; the books of the spec were not on the machine (AGENTS.md section 5).
/// 
/// - Gouvea, F. Q., p-adic Numbers: An Introduction (1997). Role: see-also. Locator: missing. Read: none.
/// - Koblitz, N., p-adic Numbers, p-adic Analysis, and Zeta-Functions (1984). Role: see-also. Locator: missing. Read: none.
/// - Cohen, H., A Course in Computational Algebraic Number Theory (1993). Role: see-also. Locator: missing. Read: none.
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

/// Finds every root in `Z_p`, including roots with a nonunit derivative.
///
/// # Usage
/// Coefficients are constant first, with degree at most 32. Use a prime at most
/// `2^20`, positive absolute precision, and output capacity at least the degree.
/// Ordered by successive base-p digits; distinct roots may coincide at output precision.
///
/// # Errors
/// Checks `p`, `coeffs`, `prec`, then `out`, as [`simple_roots`] does.
/// Returns `NoValue` for coefficients all divisible by `p`, repeated roots or
/// unresolved arithmetic; a lift modulus above `2^62` is `InvalidInput` `prec`.
///
/// # Examples
/// ```
/// use ricemath_padic::{Padic, hensel::roots_in_zp};
/// let mut out = [Padic::zero(2, 0)?; 2];
/// assert_eq!(roots_in_zp(2, &[-17, 0, 1], 8, &mut out)?, 2);
/// # Ok::<(), ricemath_padic::Error>(())
/// ```
///
/// # See also
/// - [`hensel_lift_general`]: lifts a certified individual root.
/// - [`simple_roots`]: roots with unit derivatives only.
/// - Reading: [P-adic number](https://en.wikipedia.org/wiki/P-adic_number) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/hensel.md#roots_in_zp`.
/// Open gap: no source text was read; the books of the spec were not on the machine (AGENTS.md section 5).
/// 
/// - Gouvea, F. Q., p-adic Numbers: An Introduction (1997). Role: see-also. Locator: missing. Read: none.
/// - Koblitz, N., p-adic Numbers, p-adic Analysis, and Zeta-Functions (1984). Role: see-also. Locator: missing. Read: none.
/// - Cohen, H., A Course in Computational Algebraic Number Theory (1993). Role: see-also. Locator: missing. Read: none.
pub fn roots_in_zp(p: u64, coeffs: &[i64], prec: u32, out: &mut [Padic]) -> Result<usize, Error> {
    check_trial(p)?;
    check_coeffs(coeffs)?;
    check_precision(p, prec)?;
    check_out(coeffs, out.len())?;
    nonzero(&reduce(coeffs, p), p)?;
    let mut modulus = p;
    while let Some(next) = modulus.checked_mul(p).filter(|m| *m <= 1 << 62) {
        modulus = next;
    }
    let reduced = reduce(coeffs, modulus);
    // At most 188 levels: each frame stores a parent and its next child.
    let mut stack = [(0_u64, 1_u64, 0_u64); 189];
    let (mut depth, mut count) = (0_usize, 0_usize);
    loop {
        let frame = stack
            .get_mut(depth)
            .ok_or_else(|| no_value("depth limit"))?;
        if frame.2 == p {
            if depth == 0 {
                return Ok(count);
            }
            depth -= 1;
            continue;
        }
        let (parent, step, digit) = *frame;
        frame.2 += 1;
        let next = step
            .checked_mul(p)
            .filter(|m| *m <= modulus)
            .ok_or_else(|| no_value("unresolved class exceeds arithmetic capacity"))?;
        let a = parent + digit * step;
        let (value, derivative) = evaluate(&reduced, a, modulus);
        if value % next != 0 {
            continue;
        }
        let j = u32::try_from(depth + 1).map_err(|_| no_value("depth overflow"))?;
        let d = if derivative == 0 && value != 0 {
            64
        } else {
            general_derivative(p, coeffs, a)?
        };
        if j > d {
            let divisor = prime_power(p, d).ok_or_else(|| no_value("valuation overflow"))?;
            // With d < j the derivative valuation is constant on the class.
            // A root belongs to this class exactly when e >= j+d.
            if u128::from(value) % (u128::from(next) * u128::from(divisor)) != 0 {
                continue;
            }
            *out.get_mut(count)
                .ok_or_else(|| invalid("out", "too short"))? =
                hensel_lift_general(p, coeffs, a, j, prec)?;
            count += 1;
        } else {
            if j >= 2 * prec + 64 {
                return Err(no_value("class unresolved at depth limit"));
            }
            depth += 1;
            *stack
                .get_mut(depth)
                .ok_or_else(|| no_value("depth limit"))? = (a, next, 0);
        }
    }
}
