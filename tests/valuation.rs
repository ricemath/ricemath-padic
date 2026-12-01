//! Tests of the valuations (seed): the replay of every fixture row with the routes O and X,
//! and the route P identities.

#[cfg(test)]
mod common;

use common::{int, one, pair, uint};
use ricemath_padic::valuation::{
    binomial_valuation, factorial_valuation, padic_abs, rational_valuation, valuation,
};

#[test]
fn replay() {
    let r = common::replay("valuation", |p, a| valuation(p, int(&a[0])).map(one));
    assert_eq!((r.rows, r.error_rows, r.x_rows), (93, 12, 81));
    let r = common::replay("rational_valuation", |p, a| {
        rational_valuation(p, int(&a[0]), int(&a[1])).map(one)
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (44, 11, 33));
    let r = common::replay("factorial_valuation", |p, a| {
        factorial_valuation(p, uint(&a[0])).map(one)
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (62, 1, 42));
    let r = common::replay("binomial_valuation", |p, a| {
        binomial_valuation(p, uint(&a[0]), uint(&a[1])).map(one)
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (55, 8, 32));
    let r = common::replay("padic_abs", |p, a| {
        padic_abs(p, int(&a[0]), int(&a[1])).map(pair)
    });
    assert_eq!((r.rows, r.error_rows), (44, 6));
}

/// Route P: `v(ab) = v(a) + v(b)`, `v(a + b) >= min(v(a), v(b))` with equality when they
/// differ, and the product formula `|x|_p |x|_q ... |x| = 1` on small rationals.
#[test]
fn valuation_identities() {
    let ps = [2_u64, 3, 5, 7];
    for p in ps {
        for a in 1..60_i128 {
            for b in [1_i128, 6, 25, 98, 1024] {
                let (va, vb) = (valuation(p, a).unwrap(), valuation(p, b).unwrap());
                assert_eq!(valuation(p, a * b), Ok(va + vb));
                let vs = valuation(p, a + b).unwrap();
                assert!(vs >= va.min(vb));
                if va != vb {
                    assert_eq!(vs, va.min(vb));
                }
            }
        }
    }
    // 2^a 3^b 5^c 7^d / 1: the p-adic norms times the real norm give 1.
    for (num, den) in [(360_i128, 7_i128), (-2_i128, 1225), (49, 30)] {
        let mut n = 1_u128;
        let mut d = 1_u128;
        for p in ps {
            let (a, b) = padic_abs(p, num, den).unwrap();
            n *= a;
            d *= b;
        }
        assert_eq!(n * num.unsigned_abs(), d * den.unsigned_abs());
    }
}

/// Route P: Legendre and Kummer agree with small exact factorials, and
/// `v(C(n, k)) = v(C(n, n - k))`.
#[test]
fn factorial_and_binomial() {
    let mut f = 1_u128;
    for n in 1..=30_u64 {
        f *= u128::from(n);
        for p in [2_u64, 3, 5, 7, 11, 13] {
            let want = (0..128_u32)
                .take_while(|&i| f % u128::from(p).pow(i + 1) == 0)
                .count();
            assert_eq!(factorial_valuation(p, n), Ok(u64::try_from(want).unwrap()));
            for k in 0..=n {
                assert_eq!(binomial_valuation(p, n, k), binomial_valuation(p, n, n - k));
            }
        }
    }
    assert_eq!(factorial_valuation(2, u64::MAX), Ok(u64::MAX - 64));
}
