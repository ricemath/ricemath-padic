//! Observable boundaries for the arithmetic and gamma mutation audit.

#[cfg(test)]
mod common;

use ricemath_padic::gamma::binomial_padic;
use ricemath_padic::{Error, Padic, from_integer};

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
