//! Replay and independent identities for square roots and Teichmuller lifts.
#[cfg(test)]
mod common;
use ricemath_padic::roots::{is_square, sqrt, teichmuller};
use ricemath_padic::{Error, Padic, from_rational};

#[test]
fn replay_roots() {
    let r = common::replay("sqrt", |p, a| {
        sqrt(&common::padic(p, &a[0])).map(common::show)
    });
    assert_eq!((r.rows, r.error_rows), (206, 67));
    let r = common::replay("is_square", |p, a| {
        is_square(&common::padic(p, &a[0])).map(common::one)
    });
    assert_eq!((r.rows, r.error_rows), (206, 8));
    let r = common::replay("teichmuller", |p, a| {
        teichmuller(
            p,
            common::uint(&a[0]),
            u32::try_from(common::uint(&a[1])).unwrap(),
        )
        .map(common::show)
    });
    assert_eq!((r.rows, r.error_rows), (138, 31));
}

fn product(a: u64, b: u64, m: u64) -> u64 {
    u64::try_from(u128::from(a) * u128::from(b) % u128::from(m)).unwrap()
}

#[test]
fn square_identities() {
    for p in [2_u64, 3, 5, 101] {
        for n in 1..=40_i128 {
            let y = from_rational(p, n, 3, 8).unwrap();
            let m = p.pow(y.precision());
            let x = Padic::new(
                p,
                2 * y.valuation(),
                product(y.unit(), y.unit(), m),
                y.precision(),
            )
            .unwrap();
            let root = sqrt(&x).unwrap();
            let modulus = p.pow(root.precision());
            assert_eq!(2 * root.valuation(), x.valuation());
            assert_eq!(
                product(root.unit(), root.unit(), modulus),
                x.unit() % modulus
            );
            assert_eq!(is_square(&x), Ok(true));
            assert_eq!(root.precision(), x.precision() - u32::from(p == 2));
            if p == 2 {
                assert_eq!(root.unit() % 4, 1);
            } else {
                assert!(root.unit() % p <= (p - 1) / 2);
            }
            let odd = Padic::new(p, 2 * y.valuation() + 1, x.unit(), x.precision()).unwrap();
            assert_eq!(is_square(&odd), Ok(false));
            assert!(matches!(sqrt(&odd), Err(Error::NoValue { .. })));
        }
    }
}

#[test]
fn teichmuller_identities() {
    for p in [5_u64, 7, 13] {
        let m = p.pow(6);
        for a in 0..p {
            let t = teichmuller(p, a, 6).unwrap();
            assert_eq!(t.unit() % p, a);
            if a == 0 {
                assert!(t.is_zero());
                continue;
            }
            let power = (0..p - 1).fold(1, |v, _| product(v, t.unit(), m));
            assert_eq!(power, 1);
        }
    }
    let a = teichmuller(7, 3, 6).unwrap();
    let b = teichmuller(7, 5, 6).unwrap();
    assert_eq!(
        product(a.unit(), b.unit(), 7_u64.pow(6)),
        teichmuller(7, 1, 6).unwrap().unit()
    );
}

#[test]
fn low_binary_precision_and_zero() {
    let x = Padic::new(2, 0, 1, 2).unwrap();
    assert!(matches!(sqrt(&x), Err(Error::NoValue { .. })));
    assert!(matches!(is_square(&x), Err(Error::NoValue { .. })));
    for a in -5_i32..=5 {
        let z = Padic::zero(3, a).unwrap();
        assert_eq!(sqrt(&z), Padic::zero(3, a.div_euclid(2) + a.rem_euclid(2)));
        assert_eq!(is_square(&z), Ok(true));
    }
}
