//! The p-adic value type [`Padic`] (design points C1 and C2).

use crate::error::{Error, invalid, no_value};
use crate::modular::{check_prime, prime_power};

/// The largest modulus `p^prec` of a value: `2^62`. Products of two residues fit `u128`.
pub const MAX_MODULUS: u64 = 1 << 62;

/// The largest `|v|` of a valuation (and of the absolute precision of a zero): `2^30`.
pub const MAX_VALUATION: i32 = 1 << 30;

/// A p-adic number known to a finite precision, in normal form.
///
/// A nonzero value is `p^v * u + O(p^(v + r))`: the valuation `v`, the unit `u` with
/// `0 < u < p^r` and `p` not dividing `u`, and the relative precision `r >= 1` with
/// `p^r <= MAX_MODULUS`. A zero is `O(p^a)`: it is known to be `0 mod p^a`; it has `u = 0`,
/// `r = 0` and stores `a` as its valuation. `|v| <= MAX_VALUATION` in both cases.
///
/// The normal form is unique, so `==` compares two values digit by digit and precision
/// by precision. The type is `Copy` and needs no allocation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Padic {
    p: u64,
    val: i32,
    unit: u64,
    prec: u32,
}

impl Padic {
    /// The value `p^val * unit + O(p^(val + prec))`, or the zero `O(p^val)` when `unit` and
    /// `prec` are both 0.
    ///
    /// # Usage
    ///
    /// Use this constructor when you already have a normalized unit and valuation.
    /// For an integer or fraction, use [`crate::from_integer`] or [`crate::from_rational`].
    /// `p` is any prime in `u64`; `val` is an exponent with `|val| <= MAX_VALUATION`.
    /// For nonzero values, `prec >= 1` counts relative base-`p` digits, `p^prec <= 2^62`,
    /// and `0 < unit < p^prec` with `unit` not divisible by `p`.
    /// Do not pass an unnormalized residue or confuse `prec` with absolute precision
    /// `val + prec`. For a zero, use [`Self::zero`] or set both `unit` and `prec` to 0.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (checked in this order): `p` is not a prime;
    /// `|val| > MAX_VALUATION`; `prec` is 0 with a nonzero `unit`, not 0 with `unit` 0,
    /// or `p^prec > MAX_MODULUS`; `unit >= p^prec` or `p` divides a nonzero `unit`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_padic::Padic;
    /// let x = Padic::new(5, -1, 417, 4).unwrap(); // 417 / 5 + O(5^3)
    /// assert_eq!((x.valuation(), x.unit(), x.precision()), (-1, 417, 4));
    /// assert!(Padic::new(5, 0, 10, 4).is_err()); // 5 divides 10
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::zero`] constructs a zero with an absolute precision;
    /// [`crate::from_rational`] normalizes a fraction;
    /// [`Self::absolute_precision`] reports the exponent of the error term.
    /// - Reading: [P-adic number](https://en.wikipedia.org/wiki/P-adic_number) on English Wikipedia.
    ///
    /// # References
    ///
    /// Method: `docs/methods/padic.md#Padic::new`.
    pub fn new(p: u64, val: i32, unit: u64, prec: u32) -> Result<Self, Error> {
        check_prime("p", p)?;
        if val.unsigned_abs() > MAX_VALUATION.unsigned_abs() {
            return Err(invalid(
                "val",
                "must be at most MAX_VALUATION in absolute value",
            ));
        }
        if unit == 0 {
            if prec != 0 {
                return Err(invalid("prec", "must be 0 for a zero"));
            }
            return Ok(Self { p, val, unit, prec });
        }
        let m = match prime_power(p, prec) {
            Some(m) if prec >= 1 => m,
            _ => return Err(invalid("prec", "must be at least 1 with p^prec <= 2^62")),
        };
        if unit >= m || unit % p == 0 {
            return Err(invalid(
                "unit",
                "must be below p^prec and not divisible by p",
            ));
        }
        Ok(Self { p, val, unit, prec })
    }

    /// The zero `O(p^absolute_precision)`.
    ///
    /// # Usage
    ///
    /// Use this constructor for a value known to vanish modulo `p^absolute_precision`.
    /// `p` is any prime in `u64`; `absolute_precision` is a base-`p` exponent in
    /// `-MAX_VALUATION..=MAX_VALUATION`, including negative exponents.
    /// This is a finite-precision zero, not a claim of exact zero. Its relative precision
    /// is 0; do not pass a relative digit count here. Use [`Self::new`] for nonzero units.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`]: `p` is not a prime, or
    /// `|absolute_precision| > MAX_VALUATION`, checked in that order.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_padic::Padic;
    /// let z = Padic::zero(7, -3).unwrap(); // O(7^-3)
    /// assert!(z.is_zero());
    /// assert_eq!(z.absolute_precision(), -3);
    /// assert_eq!(z.precision(), 0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::new`] constructs a normalized nonzero value or zero;
    /// [`Self::absolute_precision`] reads the error exponent;
    /// [`Self::is_zero`] tests the stored zero representation.
    /// - Reading: [P-adic number](https://en.wikipedia.org/wiki/P-adic_number) on English Wikipedia.
    ///
    /// # References
    ///
    /// Method: `docs/methods/padic.md#Padic::zero`.
    pub fn zero(p: u64, absolute_precision: i32) -> Result<Self, Error> {
        Self::new(p, absolute_precision, 0, 0).map_err(|e| match e {
            Error::InvalidInput {
                name: "val",
                reason,
            } => Error::InvalidInput {
                name: "absolute_precision",
                reason,
            },
            other => other,
        })
    }

    /// The normal form of `p^val * residue` known modulo `p^(val + prec)`: the factors `p`
    /// of `residue` move into the valuation, and a residue `0 mod p^prec` gives the zero
    /// `O(p^(val + prec))`.
    ///
    /// The caller has checked `p` (a prime) and `prec` (`p^prec <= MAX_MODULUS`); rows call
    /// this to build every result. `NoValue` when the valuation leaves the range.
    pub(crate) fn normalized(p: u64, val: i64, residue: u64, prec: u32) -> Result<Self, Error> {
        let m = prime_power(p, prec).ok_or_else(|| no_value("p^prec is above 2^62"))?;
        let (mut val, mut unit, mut prec) = (val, residue % m, prec);
        if unit == 0 {
            val += i64::from(prec);
            prec = 0;
        } else {
            while unit % p == 0 {
                unit /= p;
                val += 1;
                prec -= 1;
            }
        }
        let val = i32::try_from(val)
            .ok()
            .filter(|v| v.unsigned_abs() <= MAX_VALUATION.unsigned_abs())
            .ok_or_else(|| no_value("the valuation is outside +-MAX_VALUATION"))?;
        Ok(Self { p, val, unit, prec })
    }

    /// The prime `p`.
    ///
    /// # Usage
    ///
    /// Use this method to read the base of any valid [`Padic`], zero or not.
    ///
    /// # Examples
    ///
    /// ```
    /// let x = ricemath_padic::Padic::new(7, 1, 3, 2).unwrap();
    /// assert_eq!(x.prime(), 7);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::valuation`], [`Self::unit`] and [`Self::precision`] read the other parts.
    ///
    /// # References
    ///
    /// Method: `docs/methods/padic.md#Padic accessors`.
    #[must_use]
    pub const fn prime(&self) -> u64 {
        self.p
    }

    /// The valuation `v` (for a zero `O(p^a)`: `a`).
    ///
    /// # Usage
    ///
    /// Use this method to read the exponent of `p`. Check [`Self::is_zero`] first when the
    /// difference matters: for a zero the result is the exponent of the error term.
    ///
    /// # Examples
    ///
    /// ```
    /// let x = ricemath_padic::Padic::new(7, -1, 3, 2).unwrap();
    /// assert_eq!(x.valuation(), -1);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::absolute_precision`] reads `v + r`; [`crate::valuation()`] takes an integer.
    ///
    /// # References
    ///
    /// Method: `docs/methods/padic.md#Padic accessors`.
    #[must_use]
    pub const fn valuation(&self) -> i32 {
        self.val
    }

    /// The unit `u` (0 for a zero).
    ///
    /// # Usage
    ///
    /// Use this method to read the unit residue modulo `p^r`; the power `p^v` is not in it.
    ///
    /// # Examples
    ///
    /// ```
    /// let x = ricemath_padic::Padic::new(7, 1, 3, 2).unwrap();
    /// assert_eq!(x.unit(), 3);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::valuation`] reads the exponent; [`Self::precision`] reads `r`.
    ///
    /// # References
    ///
    /// Method: `docs/methods/padic.md#Padic accessors`.
    #[must_use]
    pub const fn unit(&self) -> u64 {
        self.unit
    }

    /// The relative precision `r` (0 for a zero).
    ///
    /// # Usage
    ///
    /// Use this method to read how many base-`p` digits of the unit are known.
    ///
    /// # Examples
    ///
    /// ```
    /// let x = ricemath_padic::Padic::new(7, 1, 3, 2).unwrap();
    /// assert_eq!(x.precision(), 2);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::absolute_precision`] reads the exponent of the error term.
    ///
    /// # References
    ///
    /// Method: `docs/methods/padic.md#Padic accessors`.
    #[must_use]
    pub const fn precision(&self) -> u32 {
        self.prec
    }

    /// The absolute precision `v + r`: the value is known modulo `p^(v + r)`.
    ///
    /// # Usage
    ///
    /// Use this method to read the base-`p` exponent of the error term of any valid [`Padic`].
    /// Use [`Self::precision`] for the relative digit count instead.
    /// For nonzero values, `|v| <= MAX_VALUATION`, `r >= 1`, and `p^r <= 2^62`;
    /// for a zero, `r = 0` and this method returns its stored exponent `v`.
    /// A negative exponent is valid. Do not interpret this result as a count of unit digits.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_padic::Padic;
    /// let x = Padic::new(7, -2, 48, 2).unwrap(); // 48 / 7^2 + O(7^0)
    /// assert_eq!(x.absolute_precision(), 0);
    /// assert_eq!(x.precision(), 2);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::precision`] reads relative precision;
    /// [`Self::valuation`] reads the valuation or zero exponent;
    /// [`Self::zero`] constructs a zero at a chosen absolute precision.
    /// - Reading: [Significant figures](https://en.wikipedia.org/wiki/Significant_figures) on English Wikipedia.
    ///
    /// # References
    ///
    /// Method: `docs/methods/padic.md#Padic::absolute_precision`.
    #[must_use]
    pub fn absolute_precision(&self) -> i64 {
        i64::from(self.val) + i64::from(self.prec)
    }

    /// Whether the value is a zero `O(p^a)`.
    ///
    /// # Usage
    ///
    /// Use this method before an operation that has no result for a zero. A `true` result
    /// means zero to the stored precision, not an exact zero.
    ///
    /// # Examples
    ///
    /// ```
    /// assert!(ricemath_padic::Padic::zero(7, 3).unwrap().is_zero());
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::zero`] constructs a zero.
    ///
    /// # References
    ///
    /// Method: `docs/methods/padic.md#Padic accessors`.
    #[must_use]
    pub const fn is_zero(&self) -> bool {
        self.unit == 0
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, MAX_VALUATION, Padic};

    fn name(r: Result<Padic, Error>) -> &'static str {
        match r {
            Err(Error::InvalidInput { name, .. }) => name,
            _ => "ok",
        }
    }

    #[test]
    fn new_checks_in_order() {
        assert_eq!(name(Padic::new(4, 0, 1, 1)), "p");
        assert_eq!(name(Padic::new(4, MAX_VALUATION + 1, 0, 9)), "p");
        assert_eq!(name(Padic::new(5, MAX_VALUATION + 1, 1, 1)), "val");
        assert_eq!(name(Padic::new(5, -MAX_VALUATION, 1, 1)), "ok");
        assert_eq!(name(Padic::new(5, 0, 0, 1)), "prec");
        assert_eq!(name(Padic::new(5, 0, 1, 0)), "prec");
        assert_eq!(name(Padic::new(2, 0, 1, 63)), "prec");
        assert_eq!(name(Padic::new(2, 0, 1, 62)), "ok");
        assert_eq!(name(Padic::new(5, 0, 25, 2)), "unit");
        assert_eq!(name(Padic::new(5, 0, 10, 3)), "unit");
        assert_eq!(
            name(Padic::zero(5, MAX_VALUATION + 1)),
            "absolute_precision"
        );
        assert_eq!(name(Padic::zero(6, 1)), "p");
    }

    #[test]
    fn accessors_and_normal_form() {
        let x = Padic::new(7, -2, 48, 2).unwrap();
        assert_eq!(
            (x.prime(), x.valuation(), x.unit(), x.precision()),
            (7, -2, 48, 2)
        );
        assert_eq!(x.absolute_precision(), 0);
        assert!(!x.is_zero());
        let z = Padic::zero(7, -3).unwrap();
        assert!(z.is_zero() && z.absolute_precision() == -3);
        // 3 * 5^2 known modulo 5^(1 + 4): unit 3, valuation 3, relative precision 2.
        assert_eq!(
            Padic::normalized(5, 1, 75, 4),
            Ok(Padic::new(5, 3, 3, 2).unwrap())
        );
        assert_eq!(Padic::normalized(5, 1, 625, 4), Ok(z_at(5, 5)));
        assert_eq!(
            Padic::normalized(5, 1, 626, 4),
            Ok(Padic::new(5, 1, 1, 4).unwrap())
        );
        assert!(matches!(
            Padic::normalized(5, i64::from(MAX_VALUATION), 5, 4),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            Padic::normalized(2, 0, 1, 63),
            Err(Error::NoValue { .. })
        ));
    }

    fn z_at(p: u64, a: i32) -> Padic {
        Padic::zero(p, a).unwrap()
    }
}
