//! Morita's p-adic gamma function on `Z_p`.
//!
//! Status: implemented. Row `MORITA-GAMMA` writes this module and its test file
//! `tests/gamma.rs`, and sets `status: implemented` in `spec/gamma.yaml`.
//!
//! Function to write (keep the signature exactly):
//!
//! ```text
//! pub fn morita_gamma(x: &Padic) -> Result<Padic, Error>
//! ```
//!
//! Definition: `Gamma_p(n) = (-1)^n * prod_{1 <= j < n, p does not divide j} j` for integers
//! `n >= 0` (`Gamma_p(0) = 1`, `Gamma_p(1) = -1`), extended to `Z_p` by continuity.
//!
//! Rules (value `p^v u`, absolute precision `A = v + r`; a zero `O(p^a)` has `A = a`):
//!
//! ```text
//! p > 2^20:                InvalidInput x (checked first)
//! v < 0, or A < 1:         NoValue (x is not known in Z_p to one digit)
//! B = min(A, cap), cap = the largest b with p^b <= 2^20; for p = 2, B = 2 becomes B = 1
//!   (Gamma_2 modulo 4 is not a function of x modulo 4)
//! m = p^B; n = (p^v u) mod m (0 for a zero, and 0 when v >= B)
//! result: (0, Gamma_p(n) mod m, B), the product formula modulo m (at most 2^20 steps)
//! ```
//!
//! `Gamma_p(n) mod p^B` depends only on `n mod p^B` (for `p = 2` when `B != 2`): the
//! product over a full block of `p^B` integers prime to `p` is `-1 mod p^B` for `p` odd and
//! `1 mod 2^B` for `B >= 3`. Use `crate::modular::{mul_mod, prime_power}`.

use crate::Padic;
use crate::error::{Error, invalid, no_value};
use crate::modular::{mul_mod, prime_power};

/// Morita's gamma: `Gamma_p(n) = (-1)^n prod_{1 <= j < n, p ∤ j} j`,
/// extended to `Z_p` by continuity, with `Gamma_p(0) = 1`.
///
/// The result is a unit of absolute precision `B = min(A, cap)`, where `A` is
/// the input absolute precision and `cap` is the largest exponent with
/// `p^cap <= 2^20`. For `p = 2`, `B = 2` is reduced to 1.
/// Inputs must have `p <= 2^20`, nonnegative valuation, and `A >= 1`.
///
/// # Usage
/// Use it for Morita's `Gamma_p` on `Z_p`; it is not the real gamma function.
/// `p <= 2^20`; `x` needs valuation `>= 0` and absolute precision `>= 1`. The cost grows
/// with `p^B` (at most `2^20` steps).
/// A common mistake is to expect the input precision back: it is capped at `B`.
///
/// # Errors
/// - `InvalidInput` named `x`: the prime of `x` is above `2^20` (checked first).
/// - `NoValue`: `x` has a negative valuation or an absolute precision below 1.
///
/// # Examples
/// ```
/// use ricemath_padic::{from_integer, morita_gamma};
///
/// fn main() -> Result<(), ricemath_padic::Error> {
///     // Gamma_5(6) = (-1)^6 * 1 * 2 * 3 * 4.
///     let g = morita_gamma(&from_integer(5, 6, 4)?)?;
///     assert_eq!((g.valuation(), g.unit(), g.precision()), (0, 24, 4));
///     Ok(())
/// }
/// ```
///
/// # See also
/// - [`factorial_valuation`](crate::factorial_valuation): the power of `p` in `n!`.
/// - [`teichmuller`](crate::teichmuller): another function of a p-adic argument.
/// - Reading: [P-adic gamma function](https://en.wikipedia.org/wiki/P-adic_gamma_function) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/gamma.md#morita_gamma`.
/// Open gap: no source text was read; the books of the spec were not on the machine (AGENTS.md section 5).
/// 
/// - Morita, Y., A p-adic analogue of the Gamma function (1975). Role: see-also. Locator: missing. Read: none.
/// - Robert, A. M., A Course in p-adic Analysis (2000). Role: see-also. Locator: missing. Read: none.
/// - Koblitz, N., p-adic Numbers, p-adic Analysis, and Zeta-Functions (1984). Role: see-also. Locator: missing. Read: none.
pub fn morita_gamma(x: &Padic) -> Result<Padic, Error> {
    let p = x.prime();
    if p > 1 << 20 {
        return Err(invalid("x", "prime must be at most 2^20"));
    }
    let absolute = x.absolute_precision();
    if x.valuation() < 0 || absolute < 1 {
        return Err(no_value("x must be known in Z_p to at least one digit"));
    }
    let mut cap = 0_u32;
    let mut power = 1_u64;
    while power <= (1 << 20) / p {
        power *= p;
        cap += 1;
    }
    let mut precision = u32::try_from(absolute.min(i64::from(cap)))
        .map_err(|_| no_value("precision is outside the supported range"))?;
    if p == 2 && precision == 2 {
        precision = 1;
    }
    let modulus =
        prime_power(p, precision).ok_or_else(|| no_value("modulus exceeds the supported range"))?;
    let n = if x.is_zero() || i64::from(x.valuation()) >= i64::from(precision) {
        0
    } else {
        let scale = prime_power(p, x.valuation().unsigned_abs())
            .ok_or_else(|| no_value("valuation exceeds the supported range"))?;
        mul_mod(scale, x.unit(), modulus)
    };
    let mut product = if n % 2 == 0 { 1 } else { modulus - 1 };
    for j in 1..n {
        if j % p != 0 {
            product = mul_mod(product, j, modulus);
        }
    }
    Padic::normalized(p, 0, product, precision)
}

/// The unit part `n! / p^v_p(n!)`, modulo `p^prec`, at valuation zero.
///
/// # Usage
/// Accepts every `u64` n; uses U(n) = W(n) U(n/p) and complete blocks modulo p^prec.
/// Relative precision is exactly `prec`; no allocation is needed.
///
/// # Errors
/// `InvalidInput` named `p` if it is not prime or exceeds 2^20, checked first;
/// then named `prec` unless prec >= 1 and p^prec <= 2^20.
///
/// # Examples
/// ```
/// let u = ricemath_padic::gamma::factorial_unit(3, 6, 3)?;
/// assert_eq!((u.valuation(), u.unit(), u.precision()), (0, 26, 3));
/// # Ok::<(), ricemath_padic::Error>(())
/// ```
///
/// # See also
/// [`factorial_padic`] includes the removed power of p.
/// - Reading: [Factorial](https://en.wikipedia.org/wiki/Factorial) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/gamma.md#factorial_unit`.
/// Open gap: no source text was read; the books of the spec were not on the machine (AGENTS.md section 5).
/// 
/// - Morita, Y., A p-adic analogue of the Gamma function (1975). Role: see-also. Locator: missing. Read: none.
/// - Robert, A. M., A Course in p-adic Analysis (2000). Role: see-also. Locator: missing. Read: none.
/// - Koblitz, N., p-adic Numbers, p-adic Analysis, and Zeta-Functions (1984). Role: see-also. Locator: missing. Read: none.
pub fn factorial_unit(p: u64, n: u64, prec: u32) -> Result<Padic, Error> {
    crate::modular::check_prime("p", p)?;
    if p > 1 << 20 {
        return Err(invalid("p", "must be at most 2^20"));
    }
    let m = prime_power(p, prec)
        .filter(|&m| prec >= 1 && m <= 1 << 20)
        .ok_or_else(|| invalid("prec", "must be positive with p^prec <= 2^20"))?;
    let mut n = n;
    let block = if p != 2 || prec == 2 { m - 1 } else { 1 };
    let mut unit = 1;
    // At most 64 quotients for u64 input and p >= 2; sorted remainders share one sweep.
    let mut remainders = [0_u64; 64];
    for remainder in &mut remainders {
        if n == 0 {
            break;
        }
        *remainder = n % m;
        unit = mul_mod(unit, crate::modular::pow_mod(block, n / m, m), m);
        n /= p;
    }
    remainders.sort_unstable();
    let (mut j, mut prefix) = (0, 1);
    for remainder in remainders {
        while j < remainder {
            j += 1;
            if j % p != 0 {
                prefix = mul_mod(prefix, j, m);
            }
        }
        unit = mul_mod(unit, prefix, m);
    }
    Padic::normalized(p, 0, unit, prec)
}

/// The factorial n! as a p-adic value with relative precision `prec`.
///
/// # Usage
/// The valuation comes from Legendre's sum; the unit uses [`factorial_unit`]'s block rule.
///
/// # Errors
/// Checks `p` then `prec` as in [`factorial_unit`]. `NoValue` if `v_p(n!) > 2^30`.
///
/// # Examples
/// ```
/// let f = ricemath_padic::gamma::factorial_padic(3, 6, 3)?;
/// assert_eq!((f.valuation(), f.unit(), f.precision()), (2, 26, 3));
/// # Ok::<(), ricemath_padic::Error>(())
/// ```
///
/// # See also
/// [`binomial_padic`] computes factorial quotients even with large factorial valuations.
/// - Reading: [Factorial](https://en.wikipedia.org/wiki/Factorial) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/gamma.md#factorial_padic`.
/// Open gap: no source text was read; the books of the spec were not on the machine (AGENTS.md section 5).
/// 
/// - Morita, Y., A p-adic analogue of the Gamma function (1975). Role: see-also. Locator: missing. Read: none.
/// - Robert, A. M., A Course in p-adic Analysis (2000). Role: see-also. Locator: missing. Read: none.
/// - Koblitz, N., p-adic Numbers, p-adic Analysis, and Zeta-Functions (1984). Role: see-also. Locator: missing. Read: none.
pub fn factorial_padic(p: u64, n: u64, prec: u32) -> Result<Padic, Error> {
    let unit = factorial_unit(p, n, prec)?.unit();
    let val = crate::valuation::factorial_valuation(p, n)?;
    if val > 1 << 30 {
        return Err(no_value("factorial valuation exceeds 2^30"));
    }
    let val = i64::try_from(val).map_err(|_| no_value("valuation exceeds i64"))?;
    Padic::normalized(p, val, unit, prec)
}

/// The binomial coefficient C(n, k), with relative precision `prec`.
///
/// # Usage
/// Divide the factorial units modulo p^prec and use the binomial valuation.
/// All n and k in `u64` with k <= n are supported.
///
/// # Errors
/// Checks `p` then `prec` as in [`factorial_unit`], then `InvalidInput` named `k`
/// if k > n. `NoValue` if the result valuation exceeds 2^30.
///
/// # Examples
/// ```
/// let b = ricemath_padic::gamma::binomial_padic(3, 6, 2, 3)?;
/// assert_eq!((b.valuation(), b.unit(), b.precision()), (1, 5, 3));
/// # Ok::<(), ricemath_padic::Error>(())
/// ```
///
/// # See also
/// [`factorial_unit`] and [`factorial_padic`] compute the constituent factorials.
/// - Reading: [Binomial coefficient](https://en.wikipedia.org/wiki/Binomial_coefficient) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/gamma.md#binomial_padic`.
/// Open gap: no source text was read; the books of the spec were not on the machine (AGENTS.md section 5).
/// 
/// - Morita, Y., A p-adic analogue of the Gamma function (1975). Role: see-also. Locator: missing. Read: none.
/// - Robert, A. M., A Course in p-adic Analysis (2000). Role: see-also. Locator: missing. Read: none.
/// - Koblitz, N., p-adic Numbers, p-adic Analysis, and Zeta-Functions (1984). Role: see-also. Locator: missing. Read: none.
pub fn binomial_padic(p: u64, n: u64, k: u64, prec: u32) -> Result<Padic, Error> {
    let numerator = factorial_unit(p, n, prec)?.unit();
    let m = p.pow(prec);
    if k > n {
        return Err(invalid("k", "must be at most n"));
    }
    let val = crate::valuation::binomial_valuation(p, n, k)?;
    if val > 1 << 30 {
        return Err(no_value("binomial valuation exceeds 2^30"));
    }
    let denominator = mul_mod(
        factorial_unit(p, k, prec)?.unit(),
        factorial_unit(p, n - k, prec)?.unit(),
        m,
    );
    let inverse = crate::modular::inv_mod(denominator, m)
        .ok_or_else(|| no_value("factorial unit has no inverse"))?;
    let unit = mul_mod(numerator, inverse, m);
    let val = i64::try_from(val).map_err(|_| no_value("valuation exceeds i64"))?;
    Padic::normalized(p, val, unit, prec)
}
