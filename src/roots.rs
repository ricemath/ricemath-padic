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

/// The least quadratic non-residue modulo an odd prime.
fn least_non_residue(p: u64) -> u64 {
    let mut n = 2;
    while pow_mod(n, (p - 1) / 2, p) != p - 1 {
        n += 1;
    }
    n
}

/// The parity of the Legendre symbol `(t / p)`: `true` when it is `-1`.
fn is_non_residue(t: u64, p: u64) -> bool {
    pow_mod(t % p, (p - 1) / 2, p) != 1
}

/// The Hilbert symbol `(a, b)_p` of two nonzero values of `Q_p`, `1` or `-1`.
///
/// With `a = p^al u` and `b = p^be v`: for odd `p` the symbol is
/// `(-1)^(al be (p-1)/2) (u/p)^be (v/p)^al`; for `p = 2` it is
/// `(-1)^(eps(u) eps(v) + al om(v) + be om(u))` with `eps(t) = (t-1)/2` and
/// `om(t) = (t^2-1)/8`, both taken mod 2.
///
/// # Errors
/// `InvalidInput` (`b`) when the primes differ; `NoValue` when a value is zero, or
/// when `p = 2` and a relative precision is below 3.
///
/// # Example
/// ```
/// let a = ricemath_padic::Padic::new(3, 0, 2, 1).unwrap();
/// let b = ricemath_padic::Padic::new(3, 1, 1, 1).unwrap();
/// assert_eq!(ricemath_padic::roots::hilbert_symbol(&a, &b), Ok(-1));
/// ```
pub fn hilbert_symbol(a: &Padic, b: &Padic) -> Result<i8, Error> {
    let p = a.prime();
    if b.prime() != p {
        return Err(invalid("b", "must have the same prime as a"));
    }
    if a.is_zero() || b.is_zero() {
        return Err(no_value("the Hilbert symbol of a zero is undefined"));
    }
    let (al, be) = (
        a.valuation().unsigned_abs() % 2,
        b.valuation().unsigned_abs() % 2,
    );
    let (u, v) = (a.unit(), b.unit());
    let odd = |x: u32| x % 2 == 1;
    let negative = if p == 2 {
        if a.precision() < 3 || b.precision() < 3 {
            return Err(no_value("binary precision must be at least 3"));
        }
        let eps = |t: u64| (t % 4) / 2;
        let om = |t: u64| u32::from(matches!(t % 8, 3 | 5));
        let sum = u32::try_from(eps(u) * eps(v)).unwrap_or(0) + al * om(v) + be * om(u);
        odd(sum)
    } else {
        let eps = u32::try_from(((p - 1) / 2) % 2).unwrap_or(0);
        let sum = al * be * eps
            + be * u32::from(is_non_residue(u, p))
            + al * u32::from(is_non_residue(v, p));
        odd(sum)
    };
    Ok(if negative { -1 } else { 1 })
}

/// The representative of the square class of a nonzero value of `Q_p`.
///
/// For odd `p`: one of `1`, `n`, `p`, `n p`, with `n` the least non-residue. For `p = 2`:
/// one of `1`, `-1`, `5`, `-5`, `2`, `-2`, `10`, `-10`.
///
/// # Errors
/// `NoValue` for a zero, or for `p = 2` with relative precision below 3.
///
/// # Example
/// ```
/// let x = ricemath_padic::Padic::new(7, 1, 3, 2).unwrap();
/// assert_eq!(ricemath_padic::roots::square_class(&x), Ok(21));
/// ```
pub fn square_class(x: &Padic) -> Result<i128, Error> {
    if x.is_zero() {
        return Err(no_value("a zero has no square class"));
    }
    let p = x.prime();
    let odd_valuation = x.valuation() % 2 != 0;
    let u = x.unit();
    let (unit_class, factor) = if p == 2 {
        if x.precision() < 3 {
            return Err(no_value("binary precision must be at least 3"));
        }
        let class: i128 = match u % 8 {
            1 => 1,
            3 => -5,
            5 => 5,
            _ => -1,
        };
        (class, 2)
    } else {
        let class = if is_non_residue(u, p) {
            i128::from(least_non_residue(p))
        } else {
            1
        };
        (class, i128::from(p))
    };
    Ok(if odd_valuation {
        unit_class * factor
    } else {
        unit_class
    })
/// The square root with the root choice stated above. Odd primes retain relative
/// precision; at 2 one digit is lost. A zero has absolute precision `ceil(a/2)`.
/// Inputs are valid normal form values of [`Padic`].
///
/// # Usage
///
/// Use this function to construct a root; use [`is_square`] if you only need a test.
/// Any valid `Padic` is accepted, including negative valuations and zeros.
/// A nonzero input needs even valuation and a square unit; at `p = 2`, at least
/// 3 relative binary digits and `unit = 1 mod 8` are required.
/// For odd `p`, the root has residue at most `(p - 1) / 2`; at 2 it is `1 mod 4`.
/// Do not expect both roots or unchanged binary precision: one binary digit is lost.
///
/// # Errors
///
/// [`Error::NoValue`] for a nonzero input with odd valuation, a nonsquare unit,
/// or, at `p = 2` with even valuation, relative precision below 3.
///
/// # Examples
///
/// ```
/// use ricemath_padic::{Padic, sqrt};
/// let x = Padic::new(5, 0, 4, 3).unwrap();
/// let root = sqrt(&x).unwrap();
/// assert_eq!((root.valuation(), root.unit(), root.precision()), (0, 2, 3));
/// ```
///
/// # See also
///
/// [`is_square`] tests existence without constructing a root;
/// [`crate::hensel_lift`] lifts a simple root of an integer polynomial.
pub fn sqrt(x: &Padic) -> Result<Padic, Error>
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

/// The least quadratic non-residue modulo an odd prime.
fn least_non_residue(p: u64) -> u64 {
    let mut n = 2;
    while pow_mod(n, (p - 1) / 2, p) != p - 1 {
        n += 1;
    }
    n
}

/// The parity of the Legendre symbol `(t / p)`: `true` when it is `-1`.
fn is_non_residue(t: u64, p: u64) -> bool {
    pow_mod(t % p, (p - 1) / 2, p) != 1
}

/// The Hilbert symbol `(a, b)_p` of two nonzero values of `Q_p`, `1` or `-1`.
///
/// With `a = p^al u` and `b = p^be v`: for odd `p` the symbol is
/// `(-1)^(al be (p-1)/2) (u/p)^be (v/p)^al`; for `p = 2` it is
/// `(-1)^(eps(u) eps(v) + al om(v) + be om(u))` with `eps(t) = (t-1)/2` and
/// `om(t) = (t^2-1)/8`, both taken mod 2.
///
/// # Errors
/// `InvalidInput` (`b`) when the primes differ; `NoValue` when a value is zero, or
/// when `p = 2` and a relative precision is below 3.
///
/// # Example
/// ```
/// let a = ricemath_padic::Padic::new(3, 0, 2, 1).unwrap();
/// let b = ricemath_padic::Padic::new(3, 1, 1, 1).unwrap();
/// assert_eq!(ricemath_padic::roots::hilbert_symbol(&a, &b), Ok(-1));
/// ```
pub fn hilbert_symbol(a: &Padic, b: &Padic) -> Result<i8, Error> {
    let p = a.prime();
    if b.prime() != p {
        return Err(invalid("b", "must have the same prime as a"));
    }
    if a.is_zero() || b.is_zero() {
        return Err(no_value("the Hilbert symbol of a zero is undefined"));
    }
    let (al, be) = (
        a.valuation().unsigned_abs() % 2,
        b.valuation().unsigned_abs() % 2,
    );
    let (u, v) = (a.unit(), b.unit());
    let odd = |x: u32| x % 2 == 1;
    let negative = if p == 2 {
        if a.precision() < 3 || b.precision() < 3 {
            return Err(no_value("binary precision must be at least 3"));
        }
        let eps = |t: u64| (t % 4) / 2;
        let om = |t: u64| u32::from(matches!(t % 8, 3 | 5));
        let sum = u32::try_from(eps(u) * eps(v)).unwrap_or(0) + al * om(v) + be * om(u);
        odd(sum)
    } else {
        let eps = u32::try_from(((p - 1) / 2) % 2).unwrap_or(0);
        let sum = al * be * eps
            + be * u32::from(is_non_residue(u, p))
            + al * u32::from(is_non_residue(v, p));
        odd(sum)
    };
    Ok(if negative { -1 } else { 1 })
}

/// The representative of the square class of a nonzero value of `Q_p`.
///
/// For odd `p`: one of `1`, `n`, `p`, `n p`, with `n` the least non-residue. For `p = 2`:
/// one of `1`, `-1`, `5`, `-5`, `2`, `-2`, `10`, `-10`.
///
/// # Errors
/// `NoValue` for a zero, or for `p = 2` with relative precision below 3.
///
/// # Example
/// ```
/// let x = ricemath_padic::Padic::new(7, 1, 3, 2).unwrap();
/// assert_eq!(ricemath_padic::roots::square_class(&x), Ok(21));
/// ```
pub fn square_class(x: &Padic) -> Result<i128, Error> {
    if x.is_zero() {
        return Err(no_value("a zero has no square class"));
    }
    let p = x.prime();
    let odd_valuation = x.valuation() % 2 != 0;
    let u = x.unit();
    let (unit_class, factor) = if p == 2 {
        if x.precision() < 3 {
            return Err(no_value("binary precision must be at least 3"));
        }
        let class: i128 = match u % 8 {
            1 => 1,
            3 => -5,
            5 => 5,
            _ => -1,
        };
        (class, 2)
    } else {
        let class = if is_non_residue(u, p) {
            i128::from(least_non_residue(p))
        } else {
            1
        };
        (class, i128::from(p))
    };
    Ok(if odd_valuation {
        unit_class * factor
    } else {
        unit_class
    })
/// Whether a normal form value is a square in `Q_p`. Zeros give `true`;
/// nonzero values need even valuation and a square unit. No precision is changed.
///
/// # Usage
///
/// Use this predicate for any valid [`Padic`]; use [`sqrt`] to construct a root.
/// Zeros return `true`, including zeros with negative absolute precision.
/// Nonzero odd valuations return `false`; even valuations require a square unit.
/// At `p = 2`, an even valuation needs at least 3 relative binary digits to decide
/// whether `unit = 1 mod 8`. Insufficient precision is an error, not `false`.
///
/// # Errors
///
/// [`Error::NoValue`] for a nonzero binary input with even valuation and
/// relative precision below 3.
///
/// # Examples
///
/// ```
/// use ricemath_padic::{Padic, is_square};
/// let x = Padic::new(3, 1, 1, 4).unwrap();
/// assert_eq!(is_square(&x), Ok(false)); // Odd valuation.
/// ```
///
/// # See also
///
/// [`sqrt`] constructs the chosen root when it exists;
/// [`crate::Padic::valuation`] reads the exponent whose parity is tested.
pub fn is_square(x: &Padic) -> Result<bool, Error>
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

/// The least quadratic non-residue modulo an odd prime.
fn least_non_residue(p: u64) -> u64 {
    let mut n = 2;
    while pow_mod(n, (p - 1) / 2, p) != p - 1 {
        n += 1;
    }
    n
}

/// The parity of the Legendre symbol `(t / p)`: `true` when it is `-1`.
fn is_non_residue(t: u64, p: u64) -> bool {
    pow_mod(t % p, (p - 1) / 2, p) != 1
}

/// The Hilbert symbol `(a, b)_p` of two nonzero values of `Q_p`, `1` or `-1`.
///
/// With `a = p^al u` and `b = p^be v`: for odd `p` the symbol is
/// `(-1)^(al be (p-1)/2) (u/p)^be (v/p)^al`; for `p = 2` it is
/// `(-1)^(eps(u) eps(v) + al om(v) + be om(u))` with `eps(t) = (t-1)/2` and
/// `om(t) = (t^2-1)/8`, both taken mod 2.
///
/// # Errors
/// `InvalidInput` (`b`) when the primes differ; `NoValue` when a value is zero, or
/// when `p = 2` and a relative precision is below 3.
///
/// # Example
/// ```
/// let a = ricemath_padic::Padic::new(3, 0, 2, 1).unwrap();
/// let b = ricemath_padic::Padic::new(3, 1, 1, 1).unwrap();
/// assert_eq!(ricemath_padic::roots::hilbert_symbol(&a, &b), Ok(-1));
/// ```
pub fn hilbert_symbol(a: &Padic, b: &Padic) -> Result<i8, Error> {
    let p = a.prime();
    if b.prime() != p {
        return Err(invalid("b", "must have the same prime as a"));
    }
    if a.is_zero() || b.is_zero() {
        return Err(no_value("the Hilbert symbol of a zero is undefined"));
    }
    let (al, be) = (
        a.valuation().unsigned_abs() % 2,
        b.valuation().unsigned_abs() % 2,
    );
    let (u, v) = (a.unit(), b.unit());
    let odd = |x: u32| x % 2 == 1;
    let negative = if p == 2 {
        if a.precision() < 3 || b.precision() < 3 {
            return Err(no_value("binary precision must be at least 3"));
        }
        let eps = |t: u64| (t % 4) / 2;
        let om = |t: u64| u32::from(matches!(t % 8, 3 | 5));
        let sum = u32::try_from(eps(u) * eps(v)).unwrap_or(0) + al * om(v) + be * om(u);
        odd(sum)
    } else {
        let eps = u32::try_from(((p - 1) / 2) % 2).unwrap_or(0);
        let sum = al * be * eps
            + be * u32::from(is_non_residue(u, p))
            + al * u32::from(is_non_residue(v, p));
        odd(sum)
    };
    Ok(if negative { -1 } else { 1 })
}

/// The representative of the square class of a nonzero value of `Q_p`.
///
/// For odd `p`: one of `1`, `n`, `p`, `n p`, with `n` the least non-residue. For `p = 2`:
/// one of `1`, `-1`, `5`, `-5`, `2`, `-2`, `10`, `-10`.
///
/// # Errors
/// `NoValue` for a zero, or for `p = 2` with relative precision below 3.
///
/// # Example
/// ```
/// let x = ricemath_padic::Padic::new(7, 1, 3, 2).unwrap();
/// assert_eq!(ricemath_padic::roots::square_class(&x), Ok(21));
/// ```
pub fn square_class(x: &Padic) -> Result<i128, Error> {
    if x.is_zero() {
        return Err(no_value("a zero has no square class"));
    }
    let p = x.prime();
    let odd_valuation = x.valuation() % 2 != 0;
    let u = x.unit();
    let (unit_class, factor) = if p == 2 {
        if x.precision() < 3 {
            return Err(no_value("binary precision must be at least 3"));
        }
        let class: i128 = match u % 8 {
            1 => 1,
            3 => -5,
            5 => 5,
            _ => -1,
        };
        (class, 2)
    } else {
        let class = if is_non_residue(u, p) {
            i128::from(least_non_residue(p))
        } else {
            1
        };
        (class, i128::from(p))
    };
    Ok(if odd_valuation {
        unit_class * factor
    } else {
        unit_class
    })
/// The square root with the root choice stated above. Odd primes retain relative
/// precision; at 2 one digit is lost. A zero has absolute precision `ceil(a/2)`.
/// Inputs are valid normal form values of [`Padic`].
///
/// # Usage
///
/// Use this function to construct a root; use [`is_square`] if you only need a test.
/// Any valid `Padic` is accepted, including negative valuations and zeros.
/// A nonzero input needs even valuation and a square unit; at `p = 2`, at least
/// 3 relative binary digits and `unit = 1 mod 8` are required.
/// For odd `p`, the root has residue at most `(p - 1) / 2`; at 2 it is `1 mod 4`.
/// Do not expect both roots or unchanged binary precision: one binary digit is lost.
///
/// # Errors
///
/// [`Error::NoValue`] for a nonzero input with odd valuation, a nonsquare unit,
/// or, at `p = 2` with even valuation, relative precision below 3.
///
/// # Examples
///
/// ```
/// use ricemath_padic::{Padic, sqrt};
/// let x = Padic::new(5, 0, 4, 3).unwrap();
/// let root = sqrt(&x).unwrap();
/// assert_eq!((root.valuation(), root.unit(), root.precision()), (0, 2, 3));
/// ```
///
/// # See also
///
/// [`is_square`] tests existence without constructing a root;
/// [`crate::hensel_lift`] lifts a simple root of an integer polynomial.
pub fn sqrt(x: &Padic) -> Result<Padic, Error>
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

/// The least quadratic non-residue modulo an odd prime.
fn least_non_residue(p: u64) -> u64 {
    let mut n = 2;
    while pow_mod(n, (p - 1) / 2, p) != p - 1 {
        n += 1;
    }
    n
}

/// The parity of the Legendre symbol `(t / p)`: `true` when it is `-1`.
fn is_non_residue(t: u64, p: u64) -> bool {
    pow_mod(t % p, (p - 1) / 2, p) != 1
}

/// The Hilbert symbol `(a, b)_p` of two nonzero values of `Q_p`, `1` or `-1`.
///
/// With `a = p^al u` and `b = p^be v`: for odd `p` the symbol is
/// `(-1)^(al be (p-1)/2) (u/p)^be (v/p)^al`; for `p = 2` it is
/// `(-1)^(eps(u) eps(v) + al om(v) + be om(u))` with `eps(t) = (t-1)/2` and
/// `om(t) = (t^2-1)/8`, both taken mod 2.
///
/// # Errors
/// `InvalidInput` (`b`) when the primes differ; `NoValue` when a value is zero, or
/// when `p = 2` and a relative precision is below 3.
///
/// # Example
/// ```
/// let a = ricemath_padic::Padic::new(3, 0, 2, 1).unwrap();
/// let b = ricemath_padic::Padic::new(3, 1, 1, 1).unwrap();
/// assert_eq!(ricemath_padic::roots::hilbert_symbol(&a, &b), Ok(-1));
/// ```
pub fn hilbert_symbol(a: &Padic, b: &Padic) -> Result<i8, Error> {
    let p = a.prime();
    if b.prime() != p {
        return Err(invalid("b", "must have the same prime as a"));
    }
    if a.is_zero() || b.is_zero() {
        return Err(no_value("the Hilbert symbol of a zero is undefined"));
    }
    let (al, be) = (
        a.valuation().unsigned_abs() % 2,
        b.valuation().unsigned_abs() % 2,
    );
    let (u, v) = (a.unit(), b.unit());
    let odd = |x: u32| x % 2 == 1;
    let negative = if p == 2 {
        if a.precision() < 3 || b.precision() < 3 {
            return Err(no_value("binary precision must be at least 3"));
        }
        let eps = |t: u64| (t % 4) / 2;
        let om = |t: u64| u32::from(matches!(t % 8, 3 | 5));
        let sum = u32::try_from(eps(u) * eps(v)).unwrap_or(0) + al * om(v) + be * om(u);
        odd(sum)
    } else {
        let eps = u32::try_from(((p - 1) / 2) % 2).unwrap_or(0);
        let sum = al * be * eps
            + be * u32::from(is_non_residue(u, p))
            + al * u32::from(is_non_residue(v, p));
        odd(sum)
    };
    Ok(if negative { -1 } else { 1 })
}

/// The representative of the square class of a nonzero value of `Q_p`.
///
/// For odd `p`: one of `1`, `n`, `p`, `n p`, with `n` the least non-residue. For `p = 2`:
/// one of `1`, `-1`, `5`, `-5`, `2`, `-2`, `10`, `-10`.
///
/// # Errors
/// `NoValue` for a zero, or for `p = 2` with relative precision below 3.
///
/// # Example
/// ```
/// let x = ricemath_padic::Padic::new(7, 1, 3, 2).unwrap();
/// assert_eq!(ricemath_padic::roots::square_class(&x), Ok(21));
/// ```
pub fn square_class(x: &Padic) -> Result<i128, Error> {
    if x.is_zero() {
        return Err(no_value("a zero has no square class"));
    }
    let p = x.prime();
    let odd_valuation = x.valuation() % 2 != 0;
    let u = x.unit();
    let (unit_class, factor) = if p == 2 {
        if x.precision() < 3 {
            return Err(no_value("binary precision must be at least 3"));
        }
        let class: i128 = match u % 8 {
            1 => 1,
            3 => -5,
            5 => 5,
            _ => -1,
        };
        (class, 2)
    } else {
        let class = if is_non_residue(u, p) {
            i128::from(least_non_residue(p))
        } else {
            1
        };
        (class, i128::from(p))
    };
    Ok(if odd_valuation {
        unit_class * factor
    } else {
        unit_class
    })
/// The Teichmuller representative congruent to `a` modulo `p`, with relative
/// precision `prec`. For `a = 0` returns the zero `O(p^prec)`.
///
/// # Usage
///
/// Use this function for the canonical lift of a residue, a `(p - 1)`-th root of
/// unity when `a != 0`. Use [`crate::from_integer`] for the integer itself instead.
/// `p` is a prime in `u64`, `0 <= a < p`, and `prec >= 1` counts relative base-`p`
/// digits with `p^prec <= 2^62`. Reduce `a` modulo `p` before calling;
/// it is not reduced automatically. For `a = 0`, `prec` becomes absolute precision.
///
/// # Errors
///
/// [`Error::InvalidInput`], in order: `p` is not prime; `a >= p`;
/// `prec` is zero or `p^prec > 2^62`.
///
/// # Examples
///
/// ```
/// use ricemath_padic::teichmuller;
/// let omega = teichmuller(5, 4, 3).unwrap(); // The lift of -1 modulo 5.
/// assert_eq!((omega.valuation(), omega.unit(), omega.precision()), (0, 124, 3));
/// ```
///
/// # See also
///
/// [`crate::from_integer`] embeds an integer without choosing a root of unity;
/// [`crate::pow`] raises the representative to an integer power.
pub fn teichmuller(p: u64, a: u64, prec: u32) -> Result<Padic, Error>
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

/// The least quadratic non-residue modulo an odd prime.
fn least_non_residue(p: u64) -> u64 {
    let mut n = 2;
    while pow_mod(n, (p - 1) / 2, p) != p - 1 {
        n += 1;
    }
    n
}

/// The parity of the Legendre symbol `(t / p)`: `true` when it is `-1`.
fn is_non_residue(t: u64, p: u64) -> bool {
    pow_mod(t % p, (p - 1) / 2, p) != 1
}

/// The Hilbert symbol `(a, b)_p` of two nonzero values of `Q_p`, `1` or `-1`.
///
/// With `a = p^al u` and `b = p^be v`: for odd `p` the symbol is
/// `(-1)^(al be (p-1)/2) (u/p)^be (v/p)^al`; for `p = 2` it is
/// `(-1)^(eps(u) eps(v) + al om(v) + be om(u))` with `eps(t) = (t-1)/2` and
/// `om(t) = (t^2-1)/8`, both taken mod 2.
///
/// # Errors
/// `InvalidInput` (`b`) when the primes differ; `NoValue` when a value is zero, or
/// when `p = 2` and a relative precision is below 3.
///
/// # Example
/// ```
/// let a = ricemath_padic::Padic::new(3, 0, 2, 1).unwrap();
/// let b = ricemath_padic::Padic::new(3, 1, 1, 1).unwrap();
/// assert_eq!(ricemath_padic::roots::hilbert_symbol(&a, &b), Ok(-1));
/// ```
pub fn hilbert_symbol(a: &Padic, b: &Padic) -> Result<i8, Error> {
    let p = a.prime();
    if b.prime() != p {
        return Err(invalid("b", "must have the same prime as a"));
    }
    if a.is_zero() || b.is_zero() {
        return Err(no_value("the Hilbert symbol of a zero is undefined"));
    }
    let (al, be) = (
        a.valuation().unsigned_abs() % 2,
        b.valuation().unsigned_abs() % 2,
    );
    let (u, v) = (a.unit(), b.unit());
    let odd = |x: u32| x % 2 == 1;
    let negative = if p == 2 {
        if a.precision() < 3 || b.precision() < 3 {
            return Err(no_value("binary precision must be at least 3"));
        }
        let eps = |t: u64| (t % 4) / 2;
        let om = |t: u64| u32::from(matches!(t % 8, 3 | 5));
        let sum = u32::try_from(eps(u) * eps(v)).unwrap_or(0) + al * om(v) + be * om(u);
        odd(sum)
    } else {
        let eps = u32::try_from(((p - 1) / 2) % 2).unwrap_or(0);
        let sum = al * be * eps
            + be * u32::from(is_non_residue(u, p))
            + al * u32::from(is_non_residue(v, p));
        odd(sum)
    };
    Ok(if negative { -1 } else { 1 })
}

/// The representative of the square class of a nonzero value of `Q_p`.
///
/// For odd `p`: one of `1`, `n`, `p`, `n p`, with `n` the least non-residue. For `p = 2`:
/// one of `1`, `-1`, `5`, `-5`, `2`, `-2`, `10`, `-10`.
///
/// # Errors
/// `NoValue` for a zero, or for `p = 2` with relative precision below 3.
///
/// # Example
/// ```
/// let x = ricemath_padic::Padic::new(7, 1, 3, 2).unwrap();
/// assert_eq!(ricemath_padic::roots::square_class(&x), Ok(21));
/// ```
pub fn square_class(x: &Padic) -> Result<i128, Error> {
    if x.is_zero() {
        return Err(no_value("a zero has no square class"));
    }
    let p = x.prime();
    let odd_valuation = x.valuation() % 2 != 0;
    let u = x.unit();
    let (unit_class, factor) = if p == 2 {
        if x.precision() < 3 {
            return Err(no_value("binary precision must be at least 3"));
        }
        let class: i128 = match u % 8 {
            1 => 1,
            3 => -5,
            5 => 5,
            _ => -1,
        };
        (class, 2)
    } else {
        let class = if is_non_residue(u, p) {
            i128::from(least_non_residue(p))
        } else {
            1
        };
        (class, i128::from(p))
    };
    Ok(if odd_valuation {
        unit_class * factor
    } else {
        unit_class
    })
/// The square root with the root choice stated above. Odd primes retain relative
/// precision; at 2 one digit is lost. A zero has absolute precision `ceil(a/2)`.
/// Inputs are valid normal form values of [`Padic`].
///
/// # Usage
///
/// Use this function to construct a root; use [`is_square`] if you only need a test.
/// Any valid `Padic` is accepted, including negative valuations and zeros.
/// A nonzero input needs even valuation and a square unit; at `p = 2`, at least
/// 3 relative binary digits and `unit = 1 mod 8` are required.
/// For odd `p`, the root has residue at most `(p - 1) / 2`; at 2 it is `1 mod 4`.
/// Do not expect both roots or unchanged binary precision: one binary digit is lost.
///
/// # Errors
///
/// [`Error::NoValue`] for a nonzero input with odd valuation, a nonsquare unit,
/// or, at `p = 2` with even valuation, relative precision below 3.
///
/// # Examples
///
/// ```
/// use ricemath_padic::{Padic, sqrt};
/// let x = Padic::new(5, 0, 4, 3).unwrap();
/// let root = sqrt(&x).unwrap();
/// assert_eq!((root.valuation(), root.unit(), root.precision()), (0, 2, 3));
/// ```
///
/// # See also
///
/// [`is_square`] tests existence without constructing a root;
/// [`crate::hensel_lift`] lifts a simple root of an integer polynomial.
pub fn sqrt(x: &Padic) -> Result<Padic, Error>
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

/// The least quadratic non-residue modulo an odd prime.
fn least_non_residue(p: u64) -> u64 {
    let mut n = 2;
    while pow_mod(n, (p - 1) / 2, p) != p - 1 {
        n += 1;
    }
    n
}

/// The parity of the Legendre symbol `(t / p)`: `true` when it is `-1`.
fn is_non_residue(t: u64, p: u64) -> bool {
    pow_mod(t % p, (p - 1) / 2, p) != 1
}

/// The Hilbert symbol `(a, b)_p` of two nonzero values of `Q_p`, `1` or `-1`.
///
/// With `a = p^al u` and `b = p^be v`: for odd `p` the symbol is
/// `(-1)^(al be (p-1)/2) (u/p)^be (v/p)^al`; for `p = 2` it is
/// `(-1)^(eps(u) eps(v) + al om(v) + be om(u))` with `eps(t) = (t-1)/2` and
/// `om(t) = (t^2-1)/8`, both taken mod 2.
///
/// # Errors
/// `InvalidInput` (`b`) when the primes differ; `NoValue` when a value is zero, or
/// when `p = 2` and a relative precision is below 3.
///
/// # Example
/// ```
/// let a = ricemath_padic::Padic::new(3, 0, 2, 1).unwrap();
/// let b = ricemath_padic::Padic::new(3, 1, 1, 1).unwrap();
/// assert_eq!(ricemath_padic::roots::hilbert_symbol(&a, &b), Ok(-1));
/// ```
pub fn hilbert_symbol(a: &Padic, b: &Padic) -> Result<i8, Error> {
    let p = a.prime();
    if b.prime() != p {
        return Err(invalid("b", "must have the same prime as a"));
    }
    if a.is_zero() || b.is_zero() {
        return Err(no_value("the Hilbert symbol of a zero is undefined"));
    }
    let (al, be) = (
        a.valuation().unsigned_abs() % 2,
        b.valuation().unsigned_abs() % 2,
    );
    let (u, v) = (a.unit(), b.unit());
    let odd = |x: u32| x % 2 == 1;
    let negative = if p == 2 {
        if a.precision() < 3 || b.precision() < 3 {
            return Err(no_value("binary precision must be at least 3"));
        }
        let eps = |t: u64| (t % 4) / 2;
        let om = |t: u64| u32::from(matches!(t % 8, 3 | 5));
        let sum = u32::try_from(eps(u) * eps(v)).unwrap_or(0) + al * om(v) + be * om(u);
        odd(sum)
    } else {
        let eps = u32::try_from(((p - 1) / 2) % 2).unwrap_or(0);
        let sum = al * be * eps
            + be * u32::from(is_non_residue(u, p))
            + al * u32::from(is_non_residue(v, p));
        odd(sum)
    };
    Ok(if negative { -1 } else { 1 })
}

/// The representative of the square class of a nonzero value of `Q_p`.
///
/// For odd `p`: one of `1`, `n`, `p`, `n p`, with `n` the least non-residue. For `p = 2`:
/// one of `1`, `-1`, `5`, `-5`, `2`, `-2`, `10`, `-10`.
///
/// # Errors
/// `NoValue` for a zero, or for `p = 2` with relative precision below 3.
///
/// # Example
/// ```
/// let x = ricemath_padic::Padic::new(7, 1, 3, 2).unwrap();
/// assert_eq!(ricemath_padic::roots::square_class(&x), Ok(21));
/// ```
pub fn square_class(x: &Padic) -> Result<i128, Error> {
    if x.is_zero() {
        return Err(no_value("a zero has no square class"));
    }
    let p = x.prime();
    let odd_valuation = x.valuation() % 2 != 0;
    let u = x.unit();
    let (unit_class, factor) = if p == 2 {
        if x.precision() < 3 {
            return Err(no_value("binary precision must be at least 3"));
        }
        let class: i128 = match u % 8 {
            1 => 1,
            3 => -5,
            5 => 5,
            _ => -1,
        };
        (class, 2)
    } else {
        let class = if is_non_residue(u, p) {
            i128::from(least_non_residue(p))
        } else {
            1
        };
        (class, i128::from(p))
    };
    Ok(if odd_valuation {
        unit_class * factor
    } else {
        unit_class
    })
/// Whether a normal form value is a square in `Q_p`. Zeros give `true`;
/// nonzero values need even valuation and a square unit. No precision is changed.
///
/// # Usage
///
/// Use this predicate for any valid [`Padic`]; use [`sqrt`] to construct a root.
/// Zeros return `true`, including zeros with negative absolute precision.
/// Nonzero odd valuations return `false`; even valuations require a square unit.
/// At `p = 2`, an even valuation needs at least 3 relative binary digits to decide
/// whether `unit = 1 mod 8`. Insufficient precision is an error, not `false`.
///
/// # Errors
///
/// [`Error::NoValue`] for a nonzero binary input with even valuation and
/// relative precision below 3.
///
/// # Examples
///
/// ```
/// use ricemath_padic::{Padic, is_square};
/// let x = Padic::new(3, 1, 1, 4).unwrap();
/// assert_eq!(is_square(&x), Ok(false)); // Odd valuation.
/// ```
///
/// # See also
///
/// [`sqrt`] constructs the chosen root when it exists;
/// [`crate::Padic::valuation`] reads the exponent whose parity is tested.
pub fn is_square(x: &Padic) -> Result<bool, Error>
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

/// The least quadratic non-residue modulo an odd prime.
fn least_non_residue(p: u64) -> u64 {
    let mut n = 2;
    while pow_mod(n, (p - 1) / 2, p) != p - 1 {
        n += 1;
    }
    n
}

/// The parity of the Legendre symbol `(t / p)`: `true` when it is `-1`.
fn is_non_residue(t: u64, p: u64) -> bool {
    pow_mod(t % p, (p - 1) / 2, p) != 1
}

/// The Hilbert symbol `(a, b)_p` of two nonzero values of `Q_p`, `1` or `-1`.
///
/// With `a = p^al u` and `b = p^be v`: for odd `p` the symbol is
/// `(-1)^(al be (p-1)/2) (u/p)^be (v/p)^al`; for `p = 2` it is
/// `(-1)^(eps(u) eps(v) + al om(v) + be om(u))` with `eps(t) = (t-1)/2` and
/// `om(t) = (t^2-1)/8`, both taken mod 2.
///
/// # Errors
/// `InvalidInput` (`b`) when the primes differ; `NoValue` when a value is zero, or
/// when `p = 2` and a relative precision is below 3.
///
/// # Example
/// ```
/// let a = ricemath_padic::Padic::new(3, 0, 2, 1).unwrap();
/// let b = ricemath_padic::Padic::new(3, 1, 1, 1).unwrap();
/// assert_eq!(ricemath_padic::roots::hilbert_symbol(&a, &b), Ok(-1));
/// ```
pub fn hilbert_symbol(a: &Padic, b: &Padic) -> Result<i8, Error> {
    let p = a.prime();
    if b.prime() != p {
        return Err(invalid("b", "must have the same prime as a"));
    }
    if a.is_zero() || b.is_zero() {
        return Err(no_value("the Hilbert symbol of a zero is undefined"));
    }
    let (al, be) = (
        a.valuation().unsigned_abs() % 2,
        b.valuation().unsigned_abs() % 2,
    );
    let (u, v) = (a.unit(), b.unit());
    let odd = |x: u32| x % 2 == 1;
    let negative = if p == 2 {
        if a.precision() < 3 || b.precision() < 3 {
            return Err(no_value("binary precision must be at least 3"));
        }
        let eps = |t: u64| (t % 4) / 2;
        let om = |t: u64| u32::from(matches!(t % 8, 3 | 5));
        let sum = u32::try_from(eps(u) * eps(v)).unwrap_or(0) + al * om(v) + be * om(u);
        odd(sum)
    } else {
        let eps = u32::try_from(((p - 1) / 2) % 2).unwrap_or(0);
        let sum = al * be * eps
            + be * u32::from(is_non_residue(u, p))
            + al * u32::from(is_non_residue(v, p));
        odd(sum)
    };
    Ok(if negative { -1 } else { 1 })
}

/// The representative of the square class of a nonzero value of `Q_p`.
///
/// For odd `p`: one of `1`, `n`, `p`, `n p`, with `n` the least non-residue. For `p = 2`:
/// one of `1`, `-1`, `5`, `-5`, `2`, `-2`, `10`, `-10`.
///
/// # Errors
/// `NoValue` for a zero, or for `p = 2` with relative precision below 3.
///
/// # Example
/// ```
/// let x = ricemath_padic::Padic::new(7, 1, 3, 2).unwrap();
/// assert_eq!(ricemath_padic::roots::square_class(&x), Ok(21));
/// ```
pub fn square_class(x: &Padic) -> Result<i128, Error> {
    if x.is_zero() {
        return Err(no_value("a zero has no square class"));
    }
    let p = x.prime();
    let odd_valuation = x.valuation() % 2 != 0;
    let u = x.unit();
    let (unit_class, factor) = if p == 2 {
        if x.precision() < 3 {
            return Err(no_value("binary precision must be at least 3"));
        }
        let class: i128 = match u % 8 {
            1 => 1,
            3 => -5,
            5 => 5,
            _ => -1,
        };
        (class, 2)
    } else {
        let class = if is_non_residue(u, p) {
            i128::from(least_non_residue(p))
        } else {
            1
        };
        (class, i128::from(p))
    };
    Ok(if odd_valuation {
        unit_class * factor
    } else {
        unit_class
    })
/// The square root with the root choice stated above. Odd primes retain relative
/// precision; at 2 one digit is lost. A zero has absolute precision `ceil(a/2)`.
/// Inputs are valid normal form values of [`Padic`].
///
/// # Usage
///
/// Use this function to construct a root; use [`is_square`] if you only need a test.
/// Any valid `Padic` is accepted, including negative valuations and zeros.
/// A nonzero input needs even valuation and a square unit; at `p = 2`, at least
/// 3 relative binary digits and `unit = 1 mod 8` are required.
/// For odd `p`, the root has residue at most `(p - 1) / 2`; at 2 it is `1 mod 4`.
/// Do not expect both roots or unchanged binary precision: one binary digit is lost.
///
/// # Errors
///
/// [`Error::NoValue`] for a nonzero input with odd valuation, a nonsquare unit,
/// or, at `p = 2` with even valuation, relative precision below 3.
///
/// # Examples
///
/// ```
/// use ricemath_padic::{Padic, sqrt};
/// let x = Padic::new(5, 0, 4, 3).unwrap();
/// let root = sqrt(&x).unwrap();
/// assert_eq!((root.valuation(), root.unit(), root.precision()), (0, 2, 3));
/// ```
///
/// # See also
///
/// [`is_square`] tests existence without constructing a root;
/// [`crate::hensel_lift`] lifts a simple root of an integer polynomial.
pub fn sqrt(x: &Padic) -> Result<Padic, Error>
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

/// The least quadratic non-residue modulo an odd prime.
fn least_non_residue(p: u64) -> u64 {
    let mut n = 2;
    while pow_mod(n, (p - 1) / 2, p) != p - 1 {
        n += 1;
    }
    n
}

/// The parity of the Legendre symbol `(t / p)`: `true` when it is `-1`.
fn is_non_residue(t: u64, p: u64) -> bool {
    pow_mod(t % p, (p - 1) / 2, p) != 1
}

/// The Hilbert symbol `(a, b)_p` of two nonzero values of `Q_p`, `1` or `-1`.
///
/// With `a = p^al u` and `b = p^be v`: for odd `p` the symbol is
/// `(-1)^(al be (p-1)/2) (u/p)^be (v/p)^al`; for `p = 2` it is
/// `(-1)^(eps(u) eps(v) + al om(v) + be om(u))` with `eps(t) = (t-1)/2` and
/// `om(t) = (t^2-1)/8`, both taken mod 2.
///
/// # Errors
/// `InvalidInput` (`b`) when the primes differ; `NoValue` when a value is zero, or
/// when `p = 2` and a relative precision is below 3.
///
/// # Example
/// ```
/// let a = ricemath_padic::Padic::new(3, 0, 2, 1).unwrap();
/// let b = ricemath_padic::Padic::new(3, 1, 1, 1).unwrap();
/// assert_eq!(ricemath_padic::roots::hilbert_symbol(&a, &b), Ok(-1));
/// ```
pub fn hilbert_symbol(a: &Padic, b: &Padic) -> Result<i8, Error> {
    let p = a.prime();
    if b.prime() != p {
        return Err(invalid("b", "must have the same prime as a"));
    }
    if a.is_zero() || b.is_zero() {
        return Err(no_value("the Hilbert symbol of a zero is undefined"));
    }
    let (al, be) = (
        a.valuation().unsigned_abs() % 2,
        b.valuation().unsigned_abs() % 2,
    );
    let (u, v) = (a.unit(), b.unit());
    let odd = |x: u32| x % 2 == 1;
    let negative = if p == 2 {
        if a.precision() < 3 || b.precision() < 3 {
            return Err(no_value("binary precision must be at least 3"));
        }
        let eps = |t: u64| (t % 4) / 2;
        let om = |t: u64| u32::from(matches!(t % 8, 3 | 5));
        let sum = u32::try_from(eps(u) * eps(v)).unwrap_or(0) + al * om(v) + be * om(u);
        odd(sum)
    } else {
        let eps = u32::try_from(((p - 1) / 2) % 2).unwrap_or(0);
        let sum = al * be * eps
            + be * u32::from(is_non_residue(u, p))
            + al * u32::from(is_non_residue(v, p));
        odd(sum)
    };
    Ok(if negative { -1 } else { 1 })
}

/// The representative of the square class of a nonzero value of `Q_p`.
///
/// For odd `p`: one of `1`, `n`, `p`, `n p`, with `n` the least non-residue. For `p = 2`:
/// one of `1`, `-1`, `5`, `-5`, `2`, `-2`, `10`, `-10`.
///
/// # Errors
/// `NoValue` for a zero, or for `p = 2` with relative precision below 3.
///
/// # Example
/// ```
/// let x = ricemath_padic::Padic::new(7, 1, 3, 2).unwrap();
/// assert_eq!(ricemath_padic::roots::square_class(&x), Ok(21));
/// ```
pub fn square_class(x: &Padic) -> Result<i128, Error> {
    if x.is_zero() {
        return Err(no_value("a zero has no square class"));
    }
    let p = x.prime();
    let odd_valuation = x.valuation() % 2 != 0;
    let u = x.unit();
    let (unit_class, factor) = if p == 2 {
        if x.precision() < 3 {
            return Err(no_value("binary precision must be at least 3"));
        }
        let class: i128 = match u % 8 {
            1 => 1,
            3 => -5,
            5 => 5,
            _ => -1,
        };
        (class, 2)
    } else {
        let class = if is_non_residue(u, p) {
            i128::from(least_non_residue(p))
        } else {
            1
        };
        (class, i128::from(p))
    };
    Ok(if odd_valuation {
        unit_class * factor
    } else {
        unit_class
    })
}
