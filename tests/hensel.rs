//! Exact replay and independent polynomial identities for Hensel lifting.
#[cfg(test)]
mod common;

use ricemath_padic::hensel::{hensel_lift, roots_mod_p, simple_roots};
use ricemath_padic::{Error, Padic};

fn coeffs(a: &[String]) -> Vec<i64> {
    a.iter()
        .map(|t| i64::try_from(common::int(t)).unwrap())
        .collect()
}
fn len(t: &str) -> usize {
    usize::try_from(common::uint(t)).unwrap()
}

#[test]
fn replay_roots() {
    let r = common::replay("roots_mod_p", |p, a| {
        let mut out = vec![0; len(&a[0])];
        let n = roots_mod_p(p, &coeffs(&a[1..]), &mut out)?;
        Ok(out[..n].iter().map(u64::to_string).collect())
    });
    assert_eq!((r.rows, r.error_rows), (91, 20));
}
#[test]
fn replay_lifts() {
    let r = common::replay("hensel_lift", |p, a| {
        hensel_lift(
            p,
            &coeffs(&a[2..]),
            common::uint(&a[0]),
            u32::try_from(common::uint(&a[1])).unwrap(),
        )
        .map(common::show)
    });
    assert_eq!((r.rows, r.error_rows), (444, 269));
}
#[test]
fn replay_simple() {
    let r = common::replay("simple_roots", |p, a| {
        let mut out = vec![Padic::zero(2, 0).unwrap(); len(&a[1])];
        let n = simple_roots(
            p,
            &coeffs(&a[2..]),
            u32::try_from(common::uint(&a[0])).unwrap(),
            &mut out,
        )?;
        Ok(out[..n].iter().flat_map(|x| common::show(*x)).collect())
    });
    assert_eq!((r.rows, r.error_rows), (223, 13));
}
fn representative(x: Padic) -> i128 {
    i128::from(x.unit()) * i128::from(x.prime()).pow(u32::try_from(x.valuation()).unwrap())
}
#[test]
fn polynomial_roots_and_precision() {
    for (p, c) in [
        (7, vec![-2, 0, 1]),
        (17, vec![-2, 0, 1]),
        (5, vec![1, 0, 1]),
        (13, vec![1, 0, 1]),
        (5, vec![-1, -1, 0, 1]),
    ] {
        let mut out = [Padic::zero(2, 0).unwrap(); 3];
        let n = simple_roots(p, &c, 6, &mut out).unwrap();
        assert!(n > 0);
        for x in &out[..n] {
            let m = i128::from(p).pow(6);
            let t = representative(*x);
            let value = c
                .iter()
                .rev()
                .fold(0, |v, c| (v * t + i128::from(*c)).rem_euclid(m));
            assert_eq!(value, 0);
            assert_eq!(x.absolute_precision(), 6);
            let a = u64::try_from(t % i128::from(p)).unwrap();
            let low = hensel_lift(p, &c, a, 3).unwrap();
            let high = hensel_lift(p, &c, a, 8).unwrap();
            assert_eq!(
                representative(low),
                representative(high) % i128::from(p).pow(3)
            );
        }
    }
}
#[test]
fn unity_and_rejections() {
    let mut out = [Padic::zero(2, 0).unwrap(); 6];
    assert_eq!(
        simple_roots(7, &[-1, 0, 0, 0, 0, 0, 1], 5, &mut out).unwrap(),
        6
    );
    assert!(matches!(
        hensel_lift(7, &[1, -2, 1], 1, 5),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        roots_mod_p(1_048_583, &[-1, 1], &mut [0]),
        Err(Error::InvalidInput { name: "p", .. })
    ));
}
