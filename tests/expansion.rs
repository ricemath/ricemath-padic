//! Exact replay and independent identities for digit expansions.
#[cfg(test)]
mod common;

use ricemath_padic::convert::{from_integer, from_rational};
use ricemath_padic::expansion::{digits, from_digits, to_rational};
use ricemath_padic::{Error, Padic};

#[test]
fn replay() {
    let r = common::replay("digits", |p, a| {
        let mut out = vec![0_u64; usize::try_from(common::uint(&a[1])).unwrap()];
        let n = digits(&common::padic(p, &a[0]), &mut out)?;
        Ok(out[..n].iter().map(u64::to_string).collect())
    });
    assert_eq!((r.rows, r.error_rows), (121, 51));
    let r = common::replay("from_digits", |p, a| {
        let ds: Vec<u64> = a[1..].iter().map(|t| common::uint(t)).collect();
        from_digits(p, i32::try_from(common::int(&a[0])).unwrap(), &ds).map(common::show)
    });
    assert_eq!((r.rows, r.error_rows), (107, 27));
    let r = common::replay("to_rational", |p, a| {
        to_rational(&common::padic(p, &a[0])).map(common::pair)
    });
    assert_eq!((r.rows, r.error_rows), (128, 22));
}

#[test]
fn digit_roundtrip() {
    for p in [2, 3, 7, 101] {
        for n in 1..=30 {
            let x = from_integer(p, n, 6).unwrap();
            let mut out = [0; 62];
            let count = digits(&x, &mut out).unwrap();
            assert_eq!(from_digits(p, x.valuation(), &out[..count]), Ok(x));
        }
    }
}

fn gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a.abs()
}

#[test]
fn rational_roundtrip() {
    for p in [3, 7, 101] {
        for a in -50..=50 {
            for b in 1..=50 {
                if gcd(a, b) != 1 || b % i128::from(p) == 0 {
                    continue;
                }
                let x = from_rational(p, a, b, if p == 101 { 4 } else { 10 }).unwrap();
                assert_eq!(to_rational(&x), Ok((a, b)), "{p}: {a}/{b}");
                let (num, den) = to_rational(&x).unwrap();
                if !x.is_zero() {
                    assert_eq!(from_rational(p, num, den, x.precision()), Ok(x));
                }
            }
        }
    }
}

#[test]
fn zero_and_overflow() {
    assert_eq!(to_rational(&Padic::zero(3, 4).unwrap()), Ok((0, 1)));
    assert!(matches!(
        to_rational(&Padic::new(2, 130, 1, 10).unwrap()),
        Err(Error::NoValue { .. })
    ));
}
