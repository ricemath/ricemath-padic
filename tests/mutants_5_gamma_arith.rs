//! Regression boundaries for the fifth mutation audit (gamma, arith, convert).

use ricemath_padic::gamma::binomial_padic;
use ricemath_padic::{Error, add, from_integer};

#[test]
fn binomial_with_k_equal_to_n_is_one() {
    // Exact mathematics: C(n, n) = 1 for every n >= 0, so the valuation is 0 and the unit is 1.
    // The limit `k <= n` is reached exactly, so `k > n` must not reject it.
    for (p, n, prec) in [(2, 0, 1), (3, 5, 3), (5, 25, 2), (7, 1, 4), (2, 64, 5)] {
        let b = binomial_padic(p, n, n, prec).unwrap();
        assert_eq!((b.valuation(), b.unit(), b.precision()), (0, 1, prec));
    }
}

#[test]
fn binomial_with_k_above_n_is_rejected_as_k() {
    // One step past the limit: k = n + 1 is the first rejected value.
    assert!(matches!(
        binomial_padic(3, 5, 6, 3),
        Err(Error::InvalidInput { name: "k", .. })
    ));
}

#[test]
fn addition_drops_an_operand_at_the_absolute_precision_limit() {
    // 1 + O(5^2) plus 25 = 5^2 (known to 5^4): the second term lies exactly at the
    // absolute precision limit 2, so the sum is 1 + O(5^2).
    let a = from_integer(5, 1, 2).unwrap();
    let b = from_integer(5, 25, 2).unwrap();
    let s = add(&a, &b).unwrap();
    assert_eq!((s.valuation(), s.unit(), s.precision()), (0, 1, 2));
}
