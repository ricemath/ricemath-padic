//! Regression checks for surviving roots, series, and precision mutants.
#[cfg(test)]
mod common;

use ricemath_padic::{Padic, exp, from_digits, from_integer, log, sqrt, to_rational};

#[test]
fn signed_integer_units_are_opposites() {
    // Given 2 and -2, their residues modulo 125 must be additive opposites.
    assert_eq!(from_integer(5, 2, 3), Padic::new(5, 0, 2, 3));
    assert_eq!(from_integer(5, -2, 3), Padic::new(5, 0, 123, 3));
}

#[test]
fn digits_accept_both_valuation_limits() {
    // A nonzero leading digit does not move either inclusive valuation limit.
    for val in [-(1 << 30), 1 << 30] {
        assert_eq!(from_digits(3, val, &[1]), Padic::new(3, val, 1, 1));
    }
}

#[test]
fn reconstruction_includes_the_integer_bound() {
    // Modulus 9 has reconstruction bound 2, so both endpoints are included.
    for n in [-2, 2] {
        assert_eq!(to_rational(&from_integer(3, n, 2).unwrap()), Ok((n, 1)));
    }
}

#[test]
fn binary_logarithm_ignores_sign() {
    // Modulo 16, log(5) = 4 - 16/2 = 12; all later terms vanish.
    let expected = Padic::new(2, 2, 3, 2).unwrap();
    for unit in [5, 11] {
        assert_eq!(log(&Padic::new(2, 0, unit, 4).unwrap()), Ok(expected));
    }
}

#[test]
fn exponential_at_small_absolute_precision() {
    // Modulo 8, exp(4) = 1 + 4; every higher term vanishes.
    assert_eq!(
        exp(&Padic::new(2, 2, 1, 1).unwrap()),
        Padic::new(2, 0, 5, 3)
    );
}

#[test]
fn odd_square_root_uses_the_small_residue() {
    // 2^2 = 4 modulo 5, and the selected residue is 2 rather than 3.
    assert_eq!(
        sqrt(&Padic::new(5, 0, 4, 1).unwrap()),
        Padic::new(5, 0, 2, 1)
    );
}

#[test]
fn binary_hilbert_symbol_reduces_large_units_before_multiplying() {
    // Odd units congruent to 3 modulo 4 have symbol -1 at valuation zero.
    let a = Padic::new(2, 0, (1 << 34) + 3, 35).unwrap();
    let b = Padic::new(2, 0, 3, 35).unwrap();
    assert_eq!(ricemath_padic::roots::hilbert_symbol(&a, &b), Ok(-1));
}
