//! Digit expansions and rational reconstruction of p-adic values.
//!
//! Status: implemented. Row `DIGITS-AND-RATIONAL-RECONSTRUCTION` writes this module and its
//! test file `tests/expansion.rs`, and sets `status: implemented` in
//! `spec/expansion.yaml`.
//!
//! Functions to write (keep the signatures exactly):
//!
//! ```text
//! pub fn digits(x: &Padic, out: &mut [u64]) -> Result<usize, Error>
//! pub fn from_digits(p: u64, val: i32, digits: &[u64]) -> Result<Padic, Error>
//! pub fn to_rational(x: &Padic) -> Result<(i128, i128), Error>
//! ```
//!
//! `digits`: writes the `r` base-p digits `d_0 .. d_(r-1)` of the unit `u` (lowest first,
//! `u = sum d_i p^i`, so `x = p^v sum d_i p^i`) into `out` and returns `r`; a zero writes
//! nothing and returns 0. `InvalidInput` `out` when `out.len() < r`.
//!
//! `from_digits`: the value `p^val * sum d_i p^i` known modulo `p^(val + digits.len())`,
//! through `Padic::normalized` (leading zero digits move into the valuation; all digits 0
//! give the zero `O(p^(val + len))`). Checks in order: `p` a prime (`InvalidInput` `p`);
//! `|val| <= MAX_VALUATION` (`InvalidInput` `val`); `digits` not empty, each digit `< p`,
//! and `p^len <= 2^62` (`InvalidInput` `digits`).
//!
//! `to_rational`: rational reconstruction. A zero gives `(0, 1)`. Else with `m = p^r` and
//! `N = floor(sqrt((m - 1) / 2))`, find `a / b` with `a = u b mod m`, `|a| <= N`,
//! `0 < b <= N`, `gcd(a, b) = 1` (it is unique when it exists): run the extended Euclidean
//! algorithm on `(m, u)` (remainders `r_i`, cofactors `t_i` with `r_i = t_i u mod m`) and
//! stop at the first remainder `r_i <= N`; then `a = r_i`, `b = t_i`, both negated when
//! `b < 0`. `NoValue` when `b = 0`, `b > N` or `gcd(a, b) > 1`. Then multiply by `p^v`:
//! `(a p^v, b)` for `v >= 0`, `(a, b p^(-v))` for `v < 0`, with checked `i128` arithmetic
//! (`NoValue` on overflow). Use the integer square root (no float).

use crate::arith;
use crate::error::{Error, invalid, no_value};
use crate::modular::{check_prime, prime_power};
use crate::padic::{MAX_VALUATION, Padic};

/// Writes the unit's base-p digits, lowest first, including all known trailing zeros.
/// Returns the relative precision; a zero writes nothing. Other output entries stay unchanged.
///
/// # Usage
/// Use it to read the base-`p` digits of the unit; use [`to_rational`] for a fraction.
/// `out` needs at least `x.precision()` entries (at most 62). The power `p^v` is not in the
/// digits: read it from `x.valuation()`.
/// A common mistake is to read the first digit as the units digit of `x` when `v != 0`.
///
/// # Errors
/// - `InvalidInput` named `out`: `out` is shorter than the relative precision of `x`.
///
/// # Examples
/// ```
/// use ricemath_padic::{digits, from_integer};
///
/// fn main() -> Result<(), ricemath_padic::Error> {
///     let mut out = [0; 62];
///     let n = digits(&from_integer(5, 7, 3)?, &mut out)?;
///     assert_eq!(out[..n], [2, 1, 0]); // 7 = 2 + 1 * 5
///     Ok(())
/// }
/// ```
///
/// # See also
/// - [`from_digits`]: the inverse, from digits to a value.
/// - [`to_rational`]: a fraction in place of digits.
/// - [`from_integer`](crate::from_integer): a value from an integer.
/// - Reading: [P-adic number](https://en.wikipedia.org/wiki/P-adic_number) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/expansion.md#digits`.
pub fn digits(x: &Padic, out: &mut [u64]) -> Result<usize, Error> {
    let count = usize::try_from(x.precision())
        .map_err(|_| invalid("out", "cannot hold the relative precision"))?;
    if out.len() < count {
        return Err(invalid("out", "must hold all known digits"));
    }
    let mut unit = x.unit();
    for digit in out.iter_mut().take(count) {
        *digit = unit % x.prime();
        unit /= x.prime();
    }
    Ok(count)
}

/// Constructs `p^val * sum digits[i] p^i`, known modulo `p^(val + digits.len())`.
/// Initial zero digits increase the valuation; an all-zero slice gives a precision zero.
///
/// # Usage
/// Use it when you have base-`p` digits, lowest first; for an integer or a fraction use
/// [`from_rational`](crate::from_rational). `p` is a prime, `|val| <= MAX_VALUATION`, and
/// `digits` has 1 or more entries below `p` with `p^len <= 2^62`.
/// `val` is the power of `p` of the first digit. A common mistake is to give the highest
/// digit first.
///
/// # Errors
/// - `InvalidInput` named `p`: `p` is not a prime (checked first).
/// - `InvalidInput` named `val`: `|val| > MAX_VALUATION`.
/// - `InvalidInput` named `digits`: empty, an entry `>= p`, or `p^len > 2^62`.
/// - `NoValue`: normalization moves the valuation above `MAX_VALUATION`.
///
/// # Examples
/// ```
/// use ricemath_padic::from_digits;
///
/// fn main() -> Result<(), ricemath_padic::Error> {
///     let x = from_digits(5, -1, &[0, 2, 1])?; // (0 + 2 * 5 + 1 * 25) / 5
///     assert_eq!((x.valuation(), x.unit(), x.precision()), (0, 7, 2));
///     Ok(())
/// }
/// ```
///
/// # See also
/// - [`digits`]: the inverse, the digits of the unit.
/// - [`from_integer`](crate::from_integer): from an integer and a precision.
/// - [`from_rational`](crate::from_rational): from a fraction and a precision.
/// - Reading: [Positional notation](https://en.wikipedia.org/wiki/Positional_notation) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/expansion.md#from_digits`.
pub fn from_digits(p: u64, val: i32, digits: &[u64]) -> Result<Padic, Error> {
    check_prime("p", p)?;
    if val.unsigned_abs() > MAX_VALUATION.unsigned_abs() {
        return Err(invalid("val", "must be within +-MAX_VALUATION"));
    }
    let prec = u32::try_from(digits.len()).map_err(|_| invalid("digits", "too many digits"))?;
    if digits.is_empty() || digits.iter().any(|&d| d >= p) || prime_power(p, prec).is_none() {
        return Err(invalid(
            "digits",
            "must be nonempty, below p, with p^len <= 2^62",
        ));
    }
    let residue = digits.iter().rev().fold(0, |acc, &d| acc * p + d);
    Padic::normalized(p, i64::from(val), residue, prec)
}

/// Reconstructs the unique reduced fraction of the unit with numerator magnitude and
/// positive denominator at most `floor(sqrt((p^r - 1)/2))`, then multiplies by `p^v`.
/// Uses all known relative precision; a zero of any precision returns `(0, 1)`.
///
/// # Usage
/// Use it to recover a small fraction from a value; use [`digits`] for the digits.
/// The bound `floor(sqrt((p^r - 1)/2))` applies to the unit's fraction, before `p^v`.
/// A common mistake is to give too little precision: a fraction above the bound gives
/// `NoValue`, or a different small fraction with the same residue.
///
/// # Errors
/// - `NoValue`: no reduced fraction of the unit is within the bound, or the numerator or
///   denominator times `p^|v|` does not fit `i128`.
///
/// # Examples
/// ```
/// use ricemath_padic::{from_rational, to_rational};
///
/// fn main() -> Result<(), ricemath_padic::Error> {
///     let x = from_rational(7, -2, 3, 5)?;
///     assert_eq!(to_rational(&x)?, (-2, 3));
///     Ok(())
/// }
/// ```
///
/// # See also
/// - [`from_rational`](crate::from_rational): the inverse, from a fraction to a value.
/// - [`digits`]: the base-`p` digits of the unit.
/// - Reading: [Rational reconstruction](https://en.wikipedia.org/wiki/Rational_reconstruction_(mathematics)) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/expansion.md#to_rational`.
/// Open gap: no source text was read; the books of the spec were not on the machine (AGENTS.md section 5).
/// 
/// - Wang, P. S., A p-adic algorithm for univariate partial fractions (1981). Role: see-also. Locator: missing. Read: none.
/// - Cohen, H., A Course in Computational Algebraic Number Theory (1993). Role: see-also. Locator: missing. Read: none.
pub fn to_rational(x: &Padic) -> Result<(i128, i128), Error> {
    if x.is_zero() {
        return Ok((0, 1));
    }
    let m = prime_power(x.prime(), x.precision())
        .ok_or_else(|| no_value("modulus exceeds the supported range"))?;
    let bound = i128::from(integer_sqrt((m - 1) / 2));
    let (mut old_r, mut r) = (i128::from(m), i128::from(x.unit()));
    let (mut old_t, mut t) = (0, 1);
    while r > bound {
        let q = old_r / r;
        (old_r, r) = (r, old_r - q * r);
        (old_t, t) = (t, old_t - q * t);
    }
    if t < 0 {
        r = -r;
        t = -t;
    }
    let (mut a, mut b) = (r.abs(), t);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    if t == 0 || t > bound || a != 1 {
        return Err(no_value(
            "no reduced fraction within the reconstruction bound",
        ));
    }
    let factor = i128::from(x.prime())
        .checked_pow(x.valuation().unsigned_abs())
        .ok_or_else(|| no_value("prime power does not fit i128"))?;
    if x.valuation() >= 0 {
        r = r
            .checked_mul(factor)
            .ok_or_else(|| no_value("numerator does not fit i128"))?;
    } else {
        t = t
            .checked_mul(factor)
            .ok_or_else(|| no_value("denominator does not fit i128"))?;
    }
    Ok((r, t))
}

/// Checks the shared input rules and copies the first `n` entries into `out`; returns `n`.
fn load(input: &[Padic], out: &mut [Padic], what: &'static str) -> Result<usize, Error> {
    let n = input.len();
    let first = input
        .first()
        .ok_or_else(|| invalid(what, "needs 1 to 64 values"))?;
    if n > 64 || input.iter().any(|x| x.prime() != first.prime()) {
        return Err(invalid(what, "needs 1 to 64 values of one prime"));
    }
    if out.len() < n {
        return Err(invalid("out", "must hold one entry per input value"));
    }
    for (slot, x) in out.iter_mut().zip(input) {
        *slot = *x;
    }
    Ok(n)
}

/// One step of a difference table: `out[j] = out[j] op out[j - 1]`.
fn step(out: &mut [Padic], j: usize, subtract: bool) -> Result<(), Error> {
    let below = j
        .checked_sub(1)
        .and_then(|i| out.get(i))
        .copied()
        .ok_or_else(|| invalid("out", "index outside the table"))?;
    let slot = out
        .get_mut(j)
        .ok_or_else(|| invalid("out", "index outside the table"))?;
    *slot = if subtract {
        arith::sub(slot, &below)?
    } else {
        arith::add(slot, &below)?
    };
    Ok(())
}

/// Mahler coefficients `a_k = Delta^k f(0)` of the values `f(0), ..., f(n - 1)`, for `k < n`.
///
/// Copies `values` into `out` and takes forward differences in place: for `k = 1..n-1`,
/// `j` from `n-1` down to `k`, `out[j] = out[j] - out[j-1]` with the capped precision model of
/// `arith`. Returns `n`; entries of `out` past `n` stay unchanged.
///
/// # Usage
///
/// Use this function on samples `f(0), f(1), ...` taken in order, with an `out` buffer of at
/// least the same length.
///
/// # See also
///
/// [`mahler_values`] is the inverse; [`crate::arith::sub`] gives the precision of each step.
///
/// # Errors
///
/// Checks in order: `values` must hold 1 to 64 values of one prime (`InvalidInput` named
/// `values`); `out.len() >= n` (`InvalidInput` named `out`). An arithmetic overflow gives
/// `NoValue`.
///
/// # Examples
///
/// ```
/// use ricemath_padic::{Padic, expansion::mahler_coefficients};
/// // f(j) = j^2 at j = 0, 1, 2 modulo 5^3: a = 0, 1, 2
/// let f: Vec<Padic> = [0u64, 1, 4]
///     .iter()
///     .map(|&n| ricemath_padic::convert::from_integer(5, i128::from(n), 3).unwrap())
///     .collect();
/// let mut a = f.clone();
/// assert_eq!(mahler_coefficients(&f, &mut a), Ok(3));
/// assert_eq!(a.get(2).map(Padic::unit), Some(2));
/// ```
/// - Reading: [Mahler's theorem](https://en.wikipedia.org/wiki/Mahler%27s_theorem) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/expansion.md#mahler_coefficients`.
/// Open gap: no source text was read; the books of the spec were not on the machine (AGENTS.md section 5).
/// 
/// - Wang, P. S., A p-adic algorithm for univariate partial fractions (1981). Role: see-also. Locator: missing. Read: none.
/// - Cohen, H., A Course in Computational Algebraic Number Theory (1993). Role: see-also. Locator: missing. Read: none.
pub fn mahler_coefficients(values: &[Padic], out: &mut [Padic]) -> Result<usize, Error> {
    let n = load(values, out, "values")?;
    for k in 1..n {
        for j in (k..n).rev() {
            step(out, j, true)?;
        }
    }
    Ok(n)
}

/// The values `f(j) = sum_k C(j, k) a_k`, `j < n`, from Mahler coefficients (the inverse).
///
/// Copies `coeffs` into `out` and sums in place: for `k = n-1` down to `1`, `j = k..n-1`,
/// `out[j] = out[j] + out[j-1]` with the capped precision model of `arith`. Returns `n`.
///
/// # Usage
///
/// Use this function to get the samples back from coefficients `a_0, a_1, ...`, with an `out`
/// buffer of at least the same length.
///
/// # See also
///
/// [`mahler_coefficients`] is the inverse; [`crate::arith::add`] gives the precision of each
/// step.
///
/// # Errors
///
/// Checks in order: `coeffs` must hold 1 to 64 values of one prime (`InvalidInput` named
/// `coeffs`); `out.len() >= n` (`InvalidInput` named `out`). An arithmetic overflow gives
/// `NoValue`.
///
/// # Examples
///
/// ```
/// use ricemath_padic::{Padic, expansion::mahler_values};
/// // a = 0, 1, 2 gives f(j) = j + 2 C(j, 2) = j^2
/// let a: Vec<Padic> = [0u64, 1, 2]
///     .iter()
///     .map(|&n| ricemath_padic::convert::from_integer(5, i128::from(n), 3).unwrap())
///     .collect();
/// let mut f = a.clone();
/// assert_eq!(mahler_values(&a, &mut f), Ok(3));
/// assert_eq!(f.get(2).map(Padic::unit), Some(4));
/// ```
/// - Reading: [Mahler's theorem](https://en.wikipedia.org/wiki/Mahler%27s_theorem) on English Wikipedia.
///
/// # References
///
/// Method: `docs/methods/expansion.md#mahler_values`.
pub fn mahler_values(coeffs: &[Padic], out: &mut [Padic]) -> Result<usize, Error> {
    let n = load(coeffs, out, "coeffs")?;
    for k in (1..n).rev() {
        for j in k..n {
            step(out, j, false)?;
        }
    }
    Ok(n)
}

/// Integer Newton iteration, starting above the square root.
fn integer_sqrt(n: u64) -> u64 {
    if n == 0 {
        return 0;
    }
    let mut root = n;
    loop {
        let next = root.midpoint(n / root);
        if next >= root {
            return root;
        }
        root = next;
    }
}
