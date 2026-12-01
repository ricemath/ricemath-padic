//! Square roots in `Q_p` and Teichmuller representatives.
//!
//! Status: implemented. Row `SQUARE-ROOTS-AND-TEICHMULLER` writes this module and its test file
//! `tests/roots.rs`, and sets `status: implemented` in `spec/roots.yaml`.
//!
//! Functions to write (keep the signatures exactly):
//!
//! ```text
//! pub fn sqrt(x: &Padic) -> Result<Padic, Error>
//! pub fn is_square(x: &Padic) -> Result<bool, Error>
//! pub fn teichmuller(p: u64, a: u64, prec: u32) -> Result<Padic, Error>
//! ```
//!
//! `sqrt` (value `p^v u`, relative precision `r`):
//!
//! ```text
//! zero O(p^a):     the zero O(p^ceil(a / 2))   (ceil also for a < 0)
//! v odd:           NoValue
//! p odd:           u mod p must be a quadratic residue (Euler's criterion), else NoValue.
//!                  y0 = a square root of u mod p (Tonelli-Shanks; the non-residue is the
//!                  first z = 2, 3, ... with Euler's criterion -1), then Newton
//!                  y <- (y + u / y) / 2 modulo p^r. Root choice: y mod p <= (p - 1) / 2,
//!                  else y <- p^r - y. Result: v / 2, y, r.
//! p = 2:           r < 3: NoValue (the precision does not decide). u mod 8 != 1: NoValue.
//!                  y = the root with y = 1 mod 4 of y^2 = u modulo 2^r, as a residue
//!                  modulo 2^(r-1): start y = 1; for k = 3 .. r-1, when y^2 != u mod 2^(k+1)
//!                  add 2^(k-1). Result: v / 2, y mod 2^(r-1), r - 1.
//! ```
//!
//! `is_square`: a zero gives `true`; `v` odd gives `false`; `p` odd: Euler's criterion of
//! `u mod p`; `p = 2`: `r < 3` gives `NoValue`, else `u mod 8 == 1`.
//!
//! `teichmuller`: the `(p-1)`-th root of unity `omega(a) = a mod p`, to relative precision
//! `prec`: `t = a`, then `prec - 1` times `t <- t^p mod p^prec`; result `(0, t, prec)`.
//! `a = 0` gives the zero `O(p^prec)`. Checks in order: `p` a prime (`InvalidInput` `p`);
//! `a < p` (`InvalidInput` `a`); `prec >= 1` and `p^prec <= 2^62` (`InvalidInput` `prec`).
//!
//! All residues stay below `2^62`; products go through `crate::modular::mul_mod`.

use crate::Padic;
use crate::error::{Error, invalid, no_value};
use crate::modular::{check_prime, inv_mod, mul_mod, pow_mod, prime_power};

/// The square root with the root choice stated above. Odd primes retain relative
/// precision; at 2 one digit is lost. A zero has absolute precision `ceil(a/2)`.
/// Inputs are valid normal form values of [`Padic`].
///
/// # Errors
/// `NoValue` for odd valuation, a nonsquare unit, or binary precision below 3.
///
/// # Example
/// ```
/// let x = ricemath_padic::Padic::new(5, 0, 4, 3).unwrap();
/// assert_eq!(ricemath_padic::roots::sqrt(&x).unwrap().unit(), 2);
/// ```
pub fn sqrt(x: &Padic) -> Result<Padic, Error> {
    let p = x.prime();
    if x.is_zero() {
        let a = i64::from(x.valuation());
        return Padic::normalized(p, a.div_euclid(2) + a.rem_euclid(2), 0, 0);
    }
    if !is_square(x)? {
        return Err(no_value("the value is not a square"));
    }
    let r = x.precision();
    let u = x.unit();
    let v = i64::from(x.valuation() / 2);
    if p == 2 {
        let mut y = 1;
        for k in 3..r {
            let m = 1_u64 << (k + 1);
            if mul_mod(y, y, m) != u % m {
                y += 1_u64 << (k - 1);
            }
        }
        return Padic::normalized(p, v, y, r - 1);
    }
    let mut y = tonelli(u % p, p);
    // Each Newton step doubles the known digits. Work at the final modulus;
    // all iterates remain units because their residue modulo p is fixed.
    let m = prime_power(p, r).ok_or_else(|| no_value("modulus exceeds the limit"))?;
    let mut digits = 1;
    while digits < r {
        let inverse = inv_mod(y, m).ok_or_else(|| no_value("root is not a unit"))?;
        y = mul_mod((y + mul_mod(u, inverse, m)) % m, m.div_ceil(2), m);
        digits *= 2;
    }
    if y % p > (p - 1) / 2 {
        y = m - y;
    }
    Padic::normalized(p, v, y, r)
}

/// Tonelli-Shanks for a nonzero quadratic residue modulo an odd prime.
fn tonelli(u: u64, p: u64) -> u64 {
    let mut s = (p - 1).trailing_zeros();
    let q = (p - 1) >> s;
    let mut z = 2;
    while pow_mod(z, (p - 1) / 2, p) != p - 1 {
        z += 1;
    }
    let mut c = pow_mod(z, q, p);
    let mut y = pow_mod(u, q.div_ceil(2), p);
    let mut t = pow_mod(u, q, p);
    while t != 1 {
        let mut i = 0;
        let mut power = t;
        while power != 1 {
            power = mul_mod(power, power, p);
            i += 1;
        }
        let b = pow_mod(c, 1_u64 << (s - i - 1), p);
        y = mul_mod(y, b, p);
        c = mul_mod(b, b, p);
        t = mul_mod(t, c, p);
        s = i;
    }
    y
}

/// Whether a normal form value is a square in `Q_p`. Zeros give `true`;
/// nonzero values need even valuation and a square unit. No precision is changed.
///
/// # Errors
/// `NoValue` for a binary unit of relative precision below 3 and even valuation.
///
/// # Example
/// ```
/// let x = ricemath_padic::Padic::new(3, 1, 1, 4).unwrap();
/// assert_eq!(ricemath_padic::roots::is_square(&x), Ok(false));
/// ```
pub fn is_square(x: &Padic) -> Result<bool, Error> {
    if x.is_zero() {
        return Ok(true);
    }
    if x.valuation() % 2 != 0 {
        return Ok(false);
    }
    if x.prime() == 2 {
        if x.precision() < 3 {
            return Err(no_value("binary precision must be at least 3"));
        }
        return Ok(x.unit() % 8 == 1);
    }
    Ok(pow_mod(x.unit() % x.prime(), (x.prime() - 1) / 2, x.prime()) == 1)
}

/// The Teichmuller representative congruent to `a` modulo `p`, with relative
/// precision `prec`. For `a = 0` returns the zero `O(p^prec)`.
///
/// # Errors
/// `InvalidInput`, in order: `p` is not prime; `a >= p`; `prec` is zero or
/// `p^prec > 2^62`.
///
/// # Example
/// ```
/// assert_eq!(ricemath_padic::roots::teichmuller(5, 4, 3).unwrap().unit(), 124);
/// ```
pub fn teichmuller(p: u64, a: u64, prec: u32) -> Result<Padic, Error> {
    check_prime("p", p)?;
    if a >= p {
        return Err(invalid("a", "must be below p"));
    }
    let m = prime_power(p, prec)
        .filter(|_| prec >= 1)
        .ok_or_else(|| invalid("prec", "must be at least 1 with p^prec <= 2^62"))?;
    let mut t = a;
    for _ in 1..prec {
        t = pow_mod(t, p, m);
    }
    Padic::normalized(p, 0, t, prec)
}
