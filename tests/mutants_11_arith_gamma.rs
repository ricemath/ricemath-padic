//! Observable boundaries for the arithmetic and gamma mutation audit.

#[cfg(test)]
mod common;

use ricemath_padic::gamma::{binomial_padic, factorial_unit, morita_gamma};
use ricemath_padic::{Error, Padic, add, from_integer, mul, pow, to_rational};

#[test]
fn binomial_equal_arguments_are_one_including_zero() {
    // Given k == n, when computing C(n, k), then the result is exactly one
    // at the requested precision, including the empty choice C(0, 0).
    for p in [2, 3, 5] {
        for n in [0, 1, 6, 20] {
            assert_eq!(binomial_padic(p, n, n, 3), from_integer(p, 1, 3));
        }
    }
}

#[test]
fn carmichael_number_is_rejected_as_a_prime() {
    // 252601 = 41 * 61 * 101, and each factor minus one divides 252600.
    // Given this composite, when constructing a value, then prime validation
    // rejects it even though Fermat tests with bases 2 through 37 all pass.
    assert_eq!(41_u64 * 61 * 101, 252_601);
    assert!(matches!(
        Padic::new(252_601, 0, 1, 1),
        Err(Error::InvalidInput { name: "p", .. })
    ));
}

#[test]
fn addition_discards_terms_at_and_above_absolute_precision() {
    // Given precision three, when a term starts at or above digit three,
    // then it contributes no known digits; test both operand orders.
    let one = from_integer(5, 1, 3).unwrap();
    for other in [
        Padic::zero(5, 3).unwrap(),
        from_integer(5, 125, 3).unwrap(),
        from_integer(5, 625, 3).unwrap(),
    ] {
        assert_eq!(add(&one, &other), Ok(one));
        assert_eq!(add(&other, &one), Ok(one));
    }
    // Given two maximal units, when adding, then carry reduction gives -2.
    let minus_one = from_integer(2, -1, 62).unwrap();
    assert_eq!(
        add(&minus_one, &minus_one),
        Ok(Padic::new(2, 1, (1_u64 << 61) - 1, 61).unwrap())
    );
}

#[test]
fn zero_product_and_zero_power_preserve_precision() {
    // Given O(5^3) and a value of valuation -2, when multiplying in
    // either order, then the result is O(5); a nonzero zeroth power is 1.
    let zero = Padic::zero(5, 3).unwrap();
    let x = Padic::new(5, -2, 2, 4).unwrap();
    assert_eq!(mul(&zero, &x), Padic::zero(5, 1));
    assert_eq!(mul(&x, &zero), Padic::zero(5, 1));
    assert_eq!(pow(&x, 0), from_integer(5, 1, 4));
}

#[test]
fn reconstruction_handles_both_cofactor_signs_at_the_bound() {
    // Modulo 5 the reconstruction bound is one; both 1 and -1 qualify.
    // Given either sign, when reconstructing, then it returns that integer.
    for n in [-1, 1] {
        assert_eq!(to_rational(&from_integer(5, n, 1).unwrap()), Ok((n, 1)));
    }
}

#[test]
fn gamma_prime_limit_and_binomial_valuation_extreme() {
    // Given the composite 2^20, when calling factorial_unit, then prime
    // validation wins; the nearest admissible power-of-two prime is 2.
    assert!(matches!(
        factorial_unit(1 << 20, 0, 1),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    let zero = Padic::zero(2, 20).unwrap();
    assert_eq!(morita_gamma(&zero), from_integer(2, 1, 20));
    // C(2^63, 1) = 2^63 has valuation 63, far below the overflow bound.
    assert_eq!(
        binomial_padic(2, 1_u64 << 63, 1, 3),
        Ok(Padic::new(2, 63, 1, 3).unwrap())
    );
}
