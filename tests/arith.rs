//! Arithmetic replay and independent field identities.
#[cfg(test)]
mod common;
use ricemath_padic::arith::{add, sub, neg, mul, div, inverse, pow};
use ricemath_padic::{Padic, Error, from_rational};

#[test]
fn replay() {
    let r = common::replay("add", |p, a| add(&common::padic(p, &a[0]), &common::padic(p, &a[1])).map(common::show));
    assert_eq!((r.rows, r.error_rows), (140, 1));
    let r = common::replay("sub", |p, a| sub(&common::padic(p, &a[0]), &common::padic(p, &a[1])).map(common::show));
    assert_eq!((r.rows, r.error_rows), (140, 1));
    let r = common::replay("neg", |p, a| Ok(common::show(neg(&common::padic(p, &a[0])))));
    assert_eq!((r.rows, r.error_rows), (112, 0));
    let r = common::replay("mul", |p, a| mul(&common::padic(p, &a[0]), &common::padic(p, &a[1])).map(common::show));
    assert_eq!((r.rows, r.error_rows), (140, 3));
    let r = common::replay("div", |p, a| div(&common::padic(p, &a[0]), &common::padic(p, &a[1])).map(common::show));
    assert_eq!((r.rows, r.error_rows), (140, 16));
    let r = common::replay("inverse", |p, a| inverse(&common::padic(p, &a[0])).map(common::show));
    assert_eq!((r.rows, r.error_rows), (112, 16));
    let r = common::replay("pow", |p, a| pow(&common::padic(p, &a[0]), i64::try_from(common::int(&a[1])).unwrap()).map(common::show));
    assert_eq!((r.rows, r.error_rows), (672, 264));
}

#[test]
fn field_identities() {
    for p in [2, 3, 5] {
        for n in -10..10 {
            let a = from_rational(p, n, 6, 7).unwrap();
            let z = add(&a, &neg(&a)).unwrap();
            assert!(z.is_zero());
            assert_eq!(z.absolute_precision(), a.absolute_precision());
            for k in 1..5 {
                let b = from_rational(p, k, 10, 5).unwrap();
                assert_eq!(add(&a, &b), add(&b, &a));
                let got = mul(&div(&a, &b).unwrap(), &b).unwrap();
                let want = if a.is_zero() { a } else {
                    from_rational(p, n, 6, 5).unwrap()
                };
                assert_eq!(got, want);
            }
            if a.is_zero() { continue; }
            assert_eq!(inverse(&inverse(&a).unwrap()).unwrap(), a);
            for m in -3..4 {
                for k in -3..4 {
                    assert_eq!(mul(&pow(&a, m).unwrap(), &pow(&a, k).unwrap()),
                               pow(&a, m + k));
                }
            }
        }
    }
}

#[test]
fn bounds_and_prime_checks() {
    let a = Padic::new(3, (1 << 30) - 1, 1, 2).unwrap();
    assert!(matches!(mul(&a, &a), Err(Error::NoValue { .. })));
    let b = Padic::zero(5, 0).unwrap();
    for op in [add, sub, mul, div] {
        assert!(matches!(op(&a, &b), Err(Error::InvalidInput { name: "b", .. })));
    }
}
