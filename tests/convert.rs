//! Tests of the conversions (seed): the replay of every fixture row with the routes O and X,
//! and the route P checks.

#[cfg(test)]
mod common;

use common::{int, show, uint};
use ricemath_padic::convert::{from_integer, from_rational};
use ricemath_padic::{Error, MAX_MODULUS, Padic};

fn prec(field: &str) -> u32 {
    u32::try_from(uint(field)).unwrap()
}

#[test]
fn replay() {
    let r = common::replay("from_integer", |p, a| {
        from_integer(p, int(&a[0]), prec(&a[1])).map(show)
    });
    assert_eq!((r.rows, r.error_rows), (286, 38));
    let r = common::replay("from_rational", |p, a| {
        from_rational(p, int(&a[0]), int(&a[1]), prec(&a[2])).map(show)
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (281, 35, 246));
}

/// The integer value of a nonzero result: `p^v u` as `i128` (v >= 0, small values only).
fn back(x: &Padic) -> i128 {
    i128::from(x.prime()).pow(x.valuation().unsigned_abs()) * i128::from(x.unit())
}

/// Route P: `num / p^a = (den / p^b) u` modulo `p^r` and `v = a - b`, the residue of a positive
/// integer below `p^r` is the integer itself, and a negative integer is `p^r - |n|`.
#[test]
fn defining_relations() {
    for p in [2_u64, 3, 5, 7, 101] {
        for num in -40_i128..40 {
            for den in [1_i128, 3, -4, 9, 10] {
                let x = from_rational(p, num, den, 6).unwrap();
                if num == 0 {
                    assert!(x.is_zero() && x.absolute_precision() == 6);
                    continue;
                }
                let (a, n1) = strip(p, num);
                let (b, d1) = strip(p, den);
                assert_eq!(x.valuation(), a - b, "{p} {num}/{den}");
                let m = i128::from(p).pow(6);
                assert_eq!(
                    (n1 - d1 * i128::from(x.unit())).rem_euclid(m),
                    0,
                    "{p} {num}/{den}"
                );
            }
        }
        for n in 1..200_i128 {
            let x = from_integer(p, n, 20.min(max_prec(p))).unwrap();
            assert_eq!(back(&x), n);
        }
    }
    let x = from_integer(7, -1, 3).unwrap();
    assert_eq!(x.unit(), 342);
    assert!(matches!(
        from_rational(4, 1, 0, 0),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        from_rational(5, 1, 0, 0),
        Err(Error::InvalidInput { name: "den", .. })
    ));
}

/// `(v, n / p^v)` for `n != 0`.
fn strip(p: u64, n: i128) -> (i32, i128) {
    let q = i128::from(p);
    let (mut v, mut n) = (0, n);
    while n % q == 0 {
        n /= q;
        v += 1;
    }
    (v, n)
}

fn max_prec(p: u64) -> u32 {
    (1..64)
        .take_while(|&n| u128::from(p).pow(n) <= u128::from(MAX_MODULUS))
        .last()
        .unwrap_or(0)
}
