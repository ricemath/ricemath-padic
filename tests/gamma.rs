//! Exact fixture replay and independent identities for Morita gamma.

#[cfg(test)]
mod common;

use ricemath_padic::convert::from_integer;
use ricemath_padic::gamma::morita_gamma;
use ricemath_padic::{Error, Padic};

#[test]
fn replay() {
    let r = common::replay("morita_gamma", |p, a| {
        morita_gamma(&common::padic(p, &a[0])).map(common::show)
    });
    assert_eq!((r.rows, r.error_rows), (119, 17));
}

#[test]
fn functional_equation() {
    for p in [3_u64, 5, 7] {
        let m = p.pow(4);
        for n in 1..200_i128 {
            let x = from_integer(p, n, 4).unwrap();
            let next = from_integer(p, n + 1, 4).unwrap();
            let g = morita_gamma(&x).unwrap();
            let h = morita_gamma(&next).unwrap();
            let factor = if n % i128::from(p) == 0 {
                1
            } else {
                u64::try_from(n).unwrap()
            };
            assert_eq!(
                h.unit() % m,
                (m - factor * g.unit() % m) % m,
                "p={p}, n={n}"
            );
            assert_eq!(h.valuation(), 0);
            assert!(h.precision() >= 4);
        }
    }
}

#[test]
fn endpoints_and_reflection() {
    for p in [3_u64, 5, 7] {
        let m = p.pow(4);
        for (n, expected) in [(0, 1), (1, m - 1)] {
            let g = morita_gamma(&from_integer(p, n, 4).unwrap()).unwrap();
            assert_eq!(g, Padic::new(p, 0, expected, 4).unwrap());
        }
    }
    for p in [5_u64, 7] {
        let m = p.pow(4);
        for n in -10..10_i128 {
            let g = morita_gamma(&from_integer(p, n, 4).unwrap()).unwrap();
            let h = morita_gamma(&from_integer(p, 1 - n, 4).unwrap()).unwrap();
            // The least positive representative modulo p fixes the reflection sign.
            let a = (n - 1).rem_euclid(i128::from(p)) + 1;
            let expected = if a % 2 == 0 { 1 } else { m - 1 };
            assert_eq!(g.unit() * h.unit() % m, expected, "p={p}, n={n}");
        }
    }
}

#[test]
fn precision_and_input_boundaries() {
    let x = from_integer(2, 3, 2).unwrap();
    assert_eq!(morita_gamma(&x).unwrap().precision(), 1);
    for x in [
        Padic::new(1_048_583, -1, 1, 1).unwrap(),
        Padic::zero(1_048_583, 0).unwrap(),
    ] {
        assert!(matches!(
            morita_gamma(&x),
            Err(Error::InvalidInput { name: "x", .. })
        ));
    }
    for x in [Padic::new(5, -1, 1, 4).unwrap(), Padic::zero(5, 0).unwrap()] {
        assert!(matches!(morita_gamma(&x), Err(Error::NoValue { .. })));
    }
    // A large valuation must reduce directly to zero, without forming p^v.
    let x = Padic::new(5, 1 << 30, 1, 1).unwrap();
    let g = morita_gamma(&x).unwrap();
    assert_eq!((g.valuation(), g.unit(), g.precision()), (0, 1, 8));
}
