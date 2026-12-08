//! Regression boundaries for the seventh mutation audit (arith, gamma, convert, expansion, modular).

use ricemath_padic::{Error, from_integer, mul, pow};

#[test]
fn primes_with_three_or_more_factors_two_in_p_minus_one_are_accepted() {
    // Exact mathematics: 41, 73, 97, 113 and 193 are primes above the trial-division bases
    // (2 to 37), and p - 1 has at least three factors 2 (40 = 2^3 * 5, 72 = 2^3 * 9,
    // 96 = 2^5 * 3, 112 = 2^4 * 7, 192 = 2^6 * 3), so the Miller-Rabin odd part must be
    // exactly (p - 1) / 2^s for the prime check to accept them.
    for p in [41_u64, 73, 97, 113, 193] {
        let x = from_integer(p, 1, 2).unwrap();
        assert_eq!(
            (x.prime(), x.valuation(), x.unit(), x.precision()),
            (p, 0, 1, 2)
        );
    }
}

#[test]
fn composites_above_the_trial_bases_are_rejected_as_p() {
    // Exact mathematics: 41 * 43 = 1763 and 41^2 = 1681 have no factor at most 37.
    for p in [1763_u64, 1681] {
        assert!(matches!(
            from_integer(p, 1, 2),
            Err(Error::InvalidInput { name: "p", .. })
        ));
    }
}

#[test]
fn product_with_one_zero_operand_is_the_zero_at_the_sum_of_valuations() {
    // A zero O(5^3) times 2 (valuation 0) is the zero O(5^3); the order does not matter.
    let zero = from_integer(5, 0, 3).unwrap();
    let two = from_integer(5, 2, 3).unwrap();
    for product in [mul(&zero, &two).unwrap(), mul(&two, &zero).unwrap()] {
        assert!(product.is_zero());
        assert_eq!((product.valuation(), product.precision()), (3, 0));
    }
}

#[test]
fn power_zero_is_one_at_the_relative_precision() {
    // Exact mathematics: x^0 = 1 for every nonzero x; the limit e = 0 between the inverse
    // branch and the direct branch.
    let x = from_integer(7, 3, 4).unwrap();
    let one = pow(&x, 0).unwrap();
    assert_eq!((one.valuation(), one.unit(), one.precision()), (0, 1, 4));
}
