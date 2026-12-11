//! Boundary checks that pin the code facts behind the equivalent mutants of the ninth audit.

use ricemath_padic::{Error, add, binomial_padic, factorial_unit, from_integer, mul, pow};

#[test]
fn sum_with_a_zero_operand_keeps_the_nonzero_digits_up_to_the_zero_precision() {
    // Exact mathematics: 7 + O(5^3) = 7 modulo 125, a unit known to 3 digits.
    let zero = from_integer(5, 0, 3).unwrap();
    let seven = from_integer(5, 7, 6).unwrap();
    for s in [add(&zero, &seven).unwrap(), add(&seven, &zero).unwrap()] {
        assert_eq!((s.valuation(), s.unit(), s.precision()), (0, 7, 3));
    }
}

#[test]
fn sum_cut_exactly_at_the_valuation_of_a_term_drops_that_term() {
    // Exact mathematics: 1 + O(5^3) plus 125 gives 1 modulo 125.
    let a = from_integer(5, 1, 3).unwrap();
    let b = from_integer(5, 125, 4).unwrap();
    let s = add(&a, &b).unwrap();
    assert_eq!((s.valuation(), s.unit(), s.precision()), (0, 1, 3));
}

#[test]
fn product_of_zero_and_a_unit_is_zero_and_power_zero_is_one() {
    let zero = from_integer(7, 0, 2).unwrap();
    let three = from_integer(7, 3, 5).unwrap();
    assert!(mul(&zero, &three).unwrap().is_zero());
    let one = pow(&three, 0).unwrap();
    assert_eq!((one.valuation(), one.unit(), one.precision()), (0, 1, 5));
}

#[test]
fn prime_two_to_the_twenty_is_not_accepted_by_the_factorial_unit() {
    assert!(matches!(
        factorial_unit(1 << 20, 5, 1),
        Err(Error::InvalidInput { name: "p", .. })
    ));
}

#[test]
fn binomial_of_the_largest_argument_has_a_small_valuation_and_a_value() {
    // Exact mathematics: C(2^64 - 1, 1) = 2^64 - 1 is odd, so it is a unit at p = 2;
    // modulo 2^3 it is 7.
    let b = binomial_padic(2, u64::MAX, 1, 3).unwrap();
    assert_eq!((b.valuation(), b.unit()), (0, 7));
}
