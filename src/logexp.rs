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
use crate::error::{Error, invalid, no_value};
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
/// Use it for the p-adic logarithm of a nonzero value; use [`exp`] for the other direction.
/// Only the unit counts, so `x`, `p x` and `-x` have the same logarithm digits when their
/// units have the same precision. A common mistake is to expect `exp(log(x)) = x` for every
/// `x`: the factors that `log` sends to 0 (such as `p` and `-1`) are lost.
///
/// # Errors
/// - `NoValue`: `x` is a zero `O(p^a)`.
///
/// # Examples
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
/// - [`exp`]: the inverse on the disc of convergence.
/// - [`teichmuller`](crate::teichmuller): roots of unity, whose logarithm is 0.
/// - Reading: [P-adic exponential function](https://en.wikipedia.org/wiki/P-adic_exponential_function) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/logexp.md#log`.
/// Open gap: no source text was read; the books of the spec were not on the machine (AGENTS.md section 5).
/// 
/// - Gouvea, F. Q., p-adic Numbers: An Introduction (1997). Role: see-also. Locator: missing. Read: none.
/// - Koblitz, N., p-adic Numbers, p-adic Analysis, and Zeta-Functions (1984). Role: see-also. Locator: missing. Read: none.
/// - Robert, A. M., A Course in p-adic Analysis (2000). Role: see-also. Locator: missing. Read: none.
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
/// Use it for the p-adic exponential; use [`pow`](crate::pow) for an integer power.
/// The series converges only for `v >= 1` (`p` odd) or `v >= 2` (`p = 2`); a zero `O(p^a)`
/// needs the same bound on `a`.
/// A common mistake is `exp(1)`: 1 is a unit, outside the disc, so there is no p-adic `e`
/// from this call.
///
/// # Errors
/// - `NoValue`: `x` is outside the disc of convergence.
///
/// # Examples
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
/// - [`log`]: the inverse on this disc.
/// - [`pow`](crate::pow): an integer power, not the exponential function.
/// - Reading: [P-adic exponential function](https://en.wikipedia.org/wiki/P-adic_exponential_function) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/logexp.md#exp`.
/// Open gap: no source text was read; the books of the spec were not on the machine (AGENTS.md section 5).
/// 
/// - Gouvea, F. Q., p-adic Numbers: An Introduction (1997). Role: see-also. Locator: missing. Read: none.
/// - Koblitz, N., p-adic Numbers, p-adic Analysis, and Zeta-Functions (1984). Role: see-also. Locator: missing. Read: none.
/// - Robert, A. M., A Course in p-adic Analysis (2000). Role: see-also. Locator: missing. Read: none.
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

/// The principal factor of the unit part of a nonzero value, retaining precision `r`.
/// Divide by its Teichmuller factor for odd primes; at 2 choose the sign congruent to 1 mod 4.
/// # Usage
/// Strip the valuation and torsion before applying principal-unit operations.
/// At 2 with only one digit, the result is 1 modulo 2.
/// # Errors
/// Returns `NoValue` for a zero.
/// # Examples
/// ```
/// use ricemath_padic::{Padic, logexp::principal_unit};
/// assert_eq!(principal_unit(&Padic::new(2, -3, 7, 4).unwrap()).unwrap().unit(), 9);
/// ```
/// # See also
/// [`unit_power`], [`crate::roots::teichmuller`], [`log`].
/// - Reading: [P-adic number](https://en.wikipedia.org/wiki/P-adic_number) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/logexp.md#principal_unit`.
/// Open gap: no source text was read; the books of the spec were not on the machine (AGENTS.md section 5).
/// 
/// - Gouvea, F. Q., p-adic Numbers: An Introduction (1997). Role: see-also. Locator: missing. Read: none.
/// - Koblitz, N., p-adic Numbers, p-adic Analysis, and Zeta-Functions (1984). Role: see-also. Locator: missing. Read: none.
/// - Robert, A. M., A Course in p-adic Analysis (2000). Role: see-also. Locator: missing. Read: none.
pub fn principal_unit(x: &Padic) -> Result<Padic, Error> {
    if x.is_zero() {
        return Err(no_value("zero has no principal unit"));
    }
    let (p, r, u) = (x.prime(), x.precision(), x.unit());
    let m = modulus(p, r)?;
    let value = if p == 2 {
        if r == 1 || u % 4 == 1 { u } else { m - u }
    } else {
        let w = crate::roots::teichmuller(p, u % p, r)?;
        mul_mod(u, inverse(w.unit(), m)?, m)
    };
    Padic::normalized(p, 0, value, r)
}

fn check_principal(x: &Padic) -> Result<(), Error> {
    let divisor = if x.prime() == 2 { 4 } else { x.prime() };
    if x.is_zero() || x.valuation() != 0 || x.unit() % divisor != 1 {
        return Err(no_value("x must be a principal unit"));
    }
    Ok(())
}

/// Raise a principal unit to an integral p-adic exponent of the same prime.
///
/// With `s = v_p(u - 1)` (at least `r_x` when `u = 1`), return precision
/// `B = min(r_x, A_a + s)`, where `A_a` is the exponent's absolute precision.
/// Since `x^(p^A) = 1 mod p^(A+s)`, a residue of `a` suffices.
/// # Usage
/// Requires valuation zero and unit 1 mod p, or 1 mod 4 at 2; the exponent has valuation >= 0.
/// # Errors
/// Returns `NoValue` for a nonprincipal base or a negative exponent valuation;
/// `InvalidInput` named `a` for differing primes. Checks the base first.
/// # Examples
/// ```
/// use ricemath_padic::{Padic, logexp::unit_power};
/// let x = Padic::new(5, 0, 6, 3).unwrap();
/// let a = Padic::new(5, 0, 2, 3).unwrap();
/// assert_eq!(unit_power(&x, &a).unwrap().unit(), 36);
/// ```
/// # See also
/// [`principal_unit`], [`principal_root`], [`exp`].
/// - Reading: [Exponentiation](https://en.wikipedia.org/wiki/Exponentiation) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/logexp.md#unit_power`.
/// Open gap: no source text was read; the books of the spec were not on the machine (AGENTS.md section 5).
/// 
/// - Gouvea, F. Q., p-adic Numbers: An Introduction (1997). Role: see-also. Locator: missing. Read: none.
/// - Koblitz, N., p-adic Numbers, p-adic Analysis, and Zeta-Functions (1984). Role: see-also. Locator: missing. Read: none.
/// - Robert, A. M., A Course in p-adic Analysis (2000). Role: see-also. Locator: missing. Read: none.
pub fn unit_power(x: &Padic, a: &Padic) -> Result<Padic, Error> {
    check_principal(x)?;
    if a.prime() != x.prime() {
        return Err(invalid("a", "must have the same prime as x"));
    }
    if a.valuation() < 0 {
        return Err(no_value("a must be integral"));
    }
    let p = x.prime();
    let s = if x.unit() == 1 {
        x.precision()
    } else {
        split(p, x.unit() - 1).0
    };
    let b = u32::try_from(i64::from(x.precision()).min(a.absolute_precision() + i64::from(s)))
        .map_err(|_| no_value("the result precision is negative"))?;
    let m = modulus(p, b)?;
    // Only the exponent modulo p^B is needed; avoid constructing a possibly enormous p^A.
    let exponent = if a.is_zero() || i64::from(a.valuation()) >= i64::from(b) {
        0
    } else {
        let v = u32::try_from(a.valuation()).map_err(|_| no_value("a must be integral"))?;
        mul_mod(a.unit(), modulus(p, v)?, m)
    };
    Padic::normalized(p, 0, pow_mod(x.unit(), exponent, m), b)
}

/// The unique principal-unit `n`-th root, retaining the input relative precision.
/// # Usage
/// Use a principal unit and `n >= 1` coprime to its prime. Exponentiation by
/// the inverse of `n` modulo `p^r` gives the root, since the principal group has p-power order.
/// # Errors
/// Returns `NoValue` for zero or a nonprincipal base; `InvalidInput` named `n`
/// for zero or an index divisible by the prime. Checks the base first.
/// # Examples
/// ```
/// use ricemath_padic::{Padic, logexp::principal_root};
/// let x = Padic::new(5, 0, 36, 3).unwrap();
/// assert_eq!(principal_root(&x, 2).unwrap().unit(), 6);
/// ```
/// # See also
/// [`unit_power`], [`principal_unit`].
/// - Reading: [Nth root](https://en.wikipedia.org/wiki/Nth_root) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/logexp.md#principal_root`.
/// Open gap: no source text was read; the books of the spec were not on the machine (AGENTS.md section 5).
/// 
/// - Gouvea, F. Q., p-adic Numbers: An Introduction (1997). Role: see-also. Locator: missing. Read: none.
/// - Koblitz, N., p-adic Numbers, p-adic Analysis, and Zeta-Functions (1984). Role: see-also. Locator: missing. Read: none.
/// - Robert, A. M., A Course in p-adic Analysis (2000). Role: see-also. Locator: missing. Read: none.
pub fn principal_root(x: &Padic, n: u64) -> Result<Padic, Error> {
    check_principal(x)?;
    if n == 0 || n % x.prime() == 0 {
        return Err(invalid("n", "must be positive and coprime to p"));
    }
    let m = modulus(x.prime(), x.precision())?;
    Padic::normalized(
        x.prime(),
        0,
        pow_mod(x.unit(), inverse(n, m)?, m),
        x.precision(),
    )
}

/// Count the `n`-th roots of unity in `Q_p`: `gcd(n, p - 1)` (one at 2).
/// # Usage
/// Use a prime `p <= 2^20` and positive `n` coprime to `p`.
/// # Errors
/// `InvalidInput` for an unsupported `p`, then for an invalid `n`.
/// # Examples
/// ```
/// assert_eq!(ricemath_padic::logexp::nth_root_count(7, 3).unwrap(), 3);
/// ```
/// # See also
/// [`nth_root`], [`is_nth_power`].
/// - Reading: [Nth root](https://en.wikipedia.org/wiki/Nth_root) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/logexp.md#nth_root_count`.
/// Open gap: no source text was read; the books of the spec were not on the machine (AGENTS.md section 5).
/// 
/// - Gouvea, F. Q., p-adic Numbers: An Introduction (1997). Role: see-also. Locator: missing. Read: none.
/// - Koblitz, N., p-adic Numbers, p-adic Analysis, and Zeta-Functions (1984). Role: see-also. Locator: missing. Read: none.
/// - Robert, A. M., A Course in p-adic Analysis (2000). Role: see-also. Locator: missing. Read: none.
pub fn nth_root_count(p: u64, n: u64) -> Result<u64, Error> {
    crate::modular::check_prime("p", p)?;
    if p > 1 << 20 {
        return Err(invalid("p", "must be at most 2^20"));
    }
    if n == 0 || n % p == 0 {
        return Err(invalid("n", "must be positive and coprime to p"));
    }
    let (mut a, mut b) = (n, p - 1);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    Ok(a)
}

/// Test for an `n`-th power using the valuation and the nonzero residue modulo `p`.
/// # Usage
/// Use a nonzero value with `p <= 2^20` and positive `n` coprime to `p`.
/// # Errors
/// `NoValue` for zero; `InvalidInput` for an unsupported `p` or invalid `n`.
/// # Examples
/// ```
/// let x = ricemath_padic::Padic::new(5, -2, 4, 3).unwrap();
/// assert!(ricemath_padic::logexp::is_nth_power(&x, 2).unwrap());
/// ```
/// # See also
/// [`nth_root`], [`nth_root_count`].
/// - Reading: [Nth root](https://en.wikipedia.org/wiki/Nth_root) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/logexp.md#is_nth_power`.
/// Open gap: no source text was read; the books of the spec were not on the machine (AGENTS.md section 5).
/// 
/// - Gouvea, F. Q., p-adic Numbers: An Introduction (1997). Role: see-also. Locator: missing. Read: none.
/// - Koblitz, N., p-adic Numbers, p-adic Analysis, and Zeta-Functions (1984). Role: see-also. Locator: missing. Read: none.
/// - Robert, A. M., A Course in p-adic Analysis (2000). Role: see-also. Locator: missing. Read: none.
pub fn is_nth_power(x: &Padic, n: u64) -> Result<bool, Error> {
    if x.is_zero() {
        return Err(no_value("zero has no nonzero root"));
    }
    let g = nth_root_count(x.prime(), n)?;
    Ok(i128::from(x.valuation()) % i128::from(n) == 0
        && pow_mod(x.unit() % x.prime(), (x.prime() - 1) / g, x.prime()) == 1)
}

/// An `n`-th root of a nonzero value, retaining its relative precision.
/// Choose the smallest root residue modulo odd `p`; at 2 retain the sign factor.
/// # Usage
/// Use `p <= 2^20`, positive `n` coprime to `p`, and a valuation divisible by `n`.
/// # Errors
/// `NoValue` for zero or a non-power; `InvalidInput` for unsupported `p` or invalid `n`.
/// # Examples
/// ```
/// let x = ricemath_padic::Padic::new(5, -2, 4, 3).unwrap();
/// let y = ricemath_padic::logexp::nth_root(&x, 2).unwrap();
/// assert_eq!(ricemath_padic::pow(&y, 2).unwrap(), x);
/// ```
/// # See also
/// [`principal_root`], [`is_nth_power`], [`crate::roots::sqrt`].
/// - Reading: [Nth root](https://en.wikipedia.org/wiki/Nth_root) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/logexp.md#nth_root`.
/// Open gap: no source text was read; the books of the spec were not on the machine (AGENTS.md section 5).
/// 
/// - Gouvea, F. Q., p-adic Numbers: An Introduction (1997). Role: see-also. Locator: missing. Read: none.
/// - Koblitz, N., p-adic Numbers, p-adic Analysis, and Zeta-Functions (1984). Role: see-also. Locator: missing. Read: none.
/// - Robert, A. M., A Course in p-adic Analysis (2000). Role: see-also. Locator: missing. Read: none.
pub fn nth_root(x: &Padic, n: u64) -> Result<Padic, Error> {
    if !is_nth_power(x, n)? {
        return Err(no_value("x is not an n-th power"));
    }
    let (p, r) = (x.prime(), x.precision());
    let m = modulus(p, r)?;
    let principal = principal_unit(x)?;
    let torsion = if p == 2 {
        if r == 1 || x.unit() % 4 == 1 {
            1
        } else {
            m - 1
        }
    } else {
        let b = (1..p)
            .find(|&b| pow_mod(b, n, p) == x.unit() % p)
            .ok_or_else(|| no_value("no root residue exists"))?;
        crate::roots::teichmuller(p, b, r)?.unit()
    };
    let unit = mul_mod(torsion, principal_root(&principal, n)?.unit(), m);
    let v = i64::try_from(i128::from(x.valuation()) / i128::from(n))
        .map_err(|_| no_value("the root valuation is out of range"))?;
    Padic::normalized(p, v, unit, r)
}

#[cfg(test)]
mod mutant_tests {
    use super::log1p;

    #[test]
    fn logarithm_series_returns_a_reduced_residue() {
        // Modulo 16, log(1 + 4) = 4 - 8 = 12; subsequent terms vanish.
        assert_eq!(log1p(2, 4, 4), Ok(12));
        // Modulo 9, log(1 + 3) = 3; subsequent terms vanish.
        assert_eq!(log1p(3, 3, 2), Ok(3));
    }
}
