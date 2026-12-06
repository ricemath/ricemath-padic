//! Regression boundaries for the third arithmetic and Hensel mutation audit.
#[cfg(test)]
mod common;

use ricemath_padic::hensel::{hensel_lift, hensel_lift_general};
use ricemath_padic::{Error, Padic, add, from_integer, mul, pow, to_rational};

#[test]
fn reconstruction_requires_a_nonzero_uniqueness_bound() {
    // Modulo 2 the specified bound is floor(sqrt((2 - 1)/2)) = 0.
    // No fraction with a positive denominator can lie within that bound.
    let one_digit = Padic::new(2, 0, 1, 1).unwrap();
    assert!(matches!(
        to_rational(&one_digit),
        Err(Error::NoValue { .. })
    ));
    assert_eq!(to_rational(&Padic::new(2, 0, 1, 2).unwrap()), Ok((1, 1)));
}

#[test]
fn addition_reduces_carries_and_discards_unknown_digits() {
    let a = Padic::new(2, 0, (1 << 62) - 1, 62).unwrap();
    let b = Padic::new(2, 0, 3, 62).unwrap();
    assert_eq!(add(&a, &b), Ok(Padic::new(2, 1, 1, 61).unwrap()));
    let low = from_integer(5, 2, 2).unwrap();
    let high = Padic::new(5, 2, 3, 2).unwrap();
    let zero = Padic::zero(5, 2).unwrap();
    assert_eq!(add(&low, &high), Ok(low));
    assert_eq!(add(&low, &zero), Ok(low));
    assert_eq!(add(&zero, &low), Ok(low));
    assert_eq!(mul(&low, &zero), Ok(zero));
    assert_eq!(mul(&zero, &low), Ok(zero));
    assert_eq!(pow(&low, 0), Ok(from_integer(5, 1, 2).unwrap()));
}

#[test]
fn hensel_exact_roots_at_doubling_boundaries() {
    // x - 6 has exactly the root 6; x^2 - 9 has the chosen root 3 in Z_2.
    for prec in [1, 2, 4, 8] {
        let modulus = 5_i128.pow(prec);
        assert_eq!(
            hensel_lift(5, &[-6, 1], 1, prec),
            Ok(from_integer(5, 6 % modulus, prec).unwrap())
        );
        let root = hensel_lift_general(2, &[-9, 0, 1], 3, 2, prec).unwrap();
        let expected = if prec == 1 { 1 } else { 3 };
        assert_eq!(root, from_integer(2, expected, prec).unwrap());
    }
}
