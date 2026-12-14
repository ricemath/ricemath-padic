//! Boundary checks that pin the code facts behind the equivalent mutants of the eleventh audit.

use ricemath_padic::{add, binomial_padic, factorial_unit, from_integer, morita_gamma, mul, pow};

#[test]
fn sum_that_wraps_the_modulus_is_reduced() {
    // Exact mathematics: 3 + 4 = 7 = 2 modulo 5, known to one digit.
    let a = from_integer(5, 3, 1).unwrap();
    let b = from_integer(5, 4, 1).unwrap();
    let s = add(&a, &b).unwrap();
    assert_eq!((s.valuation(), s.unit(), s.precision()), (0, 2, 1));
}

#[test]
fn product_with_a_zero_operand_is_a_zero_of_precision_zero() {
    let zero = from_integer(7, 0, 3).unwrap();
    let three = from_integer(7, 3, 5).unwrap();
    for z in [mul(&zero, &three).unwrap(), mul(&three, &zero).unwrap()] {
        assert!(z.is_zero());
        assert_eq!((z.unit(), z.precision()), (0, 0));
    }
}

#[test]
fn power_zero_of_a_unit_is_one_at_the_same_precision() {
    let x = from_integer(5, 7, 4).unwrap();
    let one = pow(&x, 0).unwrap();
    assert_eq!((one.valuation(), one.unit(), one.precision()), (0, 1, 4));
}

#[test]
fn the_bound_two_to_the_twenty_is_rejected_as_a_non_prime() {
    // 2^20 is not a prime, so the prime check answers before the size check can differ.
    assert!(factorial_unit(1 << 20, 3, 1).is_err());
    assert!(binomial_padic(1 << 20, 3, 1, 1).is_err());
    let x = from_integer(5, 1, 2).unwrap();
    assert!(morita_gamma(&x).is_ok());
}

#[test]
fn binomial_of_a_small_case_is_exact() {
    // C(4,2) = 6 = 1 modulo 5.
    let c = binomial_padic(5, 4, 2, 2).unwrap();
    assert_eq!((c.valuation(), c.unit() % 5), (0, 1));
}
