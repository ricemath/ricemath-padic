//! Exact replay and independent identities for the logarithm and exponential.
#[cfg(test)]
mod common;

use ricemath_padic::convert::from_integer;
use ricemath_padic::logexp::{exp, log};
use ricemath_padic::{Error, Padic};

#[test]
fn replay_log() {
    let r = common::replay("log", |p, a| {
        log(&common::padic(p, &a[0])).map(common::show)
    });
    assert_eq!((r.rows, r.error_rows), (99, 8));
}

#[test]
fn replay_exp() {
    let r = common::replay("exp", |p, a| {
        exp(&common::padic(p, &a[0])).map(common::show)
    });
    assert_eq!((r.rows, r.error_rows), (112, 23));
}

fn residue(x: Padic, digits: u32) -> i128 {
    assert!(x.absolute_precision() >= i64::from(digits));
    if x.is_zero() {
        return 0;
    }
    assert!(x.valuation() >= 0);
    let modulus = i128::from(x.prime()).pow(digits);
    (i128::from(x.unit()) * i128::from(x.prime()).pow(u32::try_from(x.valuation()).unwrap()))
        % modulus
}

#[test]
fn logarithm_product() {
    for p in [2_u64, 3, 5] {
        let modulus = i128::from(p).pow(8);
        for n in 1..=20 {
            let a = i128::from(p) * n + 1;
            let b = i128::from(p) * (n + 3) - 1;
            let left = log(&from_integer(p, a * b, 8).unwrap()).unwrap();
            let la = log(&from_integer(p, a, 8).unwrap()).unwrap();
            let lb = log(&from_integer(p, b, 8).unwrap()).unwrap();
            assert_eq!(
                residue(left, 8),
                (residue(la, 8) + residue(lb, 8)) % modulus
            );
        }
    }
}

#[test]
fn exponential_sum() {
    for p in [2_u64, 3, 5] {
        let scale = i128::from(p).pow(if p == 2 { 2 } else { 1 });
        for n in 1..=10 {
            let a = scale * n;
            let b = scale * (2 * n + 1);
            let ea = exp(&from_integer(p, a, 8).unwrap()).unwrap();
            let eb = exp(&from_integer(p, b, 8).unwrap()).unwrap();
            let sum = exp(&from_integer(p, a + b, 8).unwrap()).unwrap();
            let digits = u32::try_from(
                ea.absolute_precision()
                    .min(eb.absolute_precision())
                    .min(sum.absolute_precision()),
            )
            .unwrap();
            let modulus = i128::from(p).pow(digits);
            assert_eq!(
                residue(sum, digits),
                residue(ea, digits) * residue(eb, digits) % modulus
            );
        }
    }
}

#[test]
fn logarithm_exponential() {
    for p in [3_u64, 5] {
        for n in 1..=10 {
            let x = from_integer(p, i128::from(p) * n, 8).unwrap();
            let actual = log(&exp(&x).unwrap()).unwrap();
            assert_eq!(actual, x);
        }
    }
}

fn power(mut base: u64, mut exponent: u64, modulus: u64) -> u64 {
    let mut result = 1;
    while exponent > 0 {
        if exponent % 2 == 1 {
            result = result * base % modulus;
        }
        base = base * base % modulus;
        exponent /= 2;
    }
    result
}

#[test]
fn teichmuller_logarithm() {
    for p in [2_u64, 3, 5] {
        let modulus = p.pow(8);
        for a in 1..p {
            let mut u = a;
            for _ in 0..8 {
                u = power(u, p, modulus);
            }
            assert_eq!(power(u, p - 1, modulus), 1);
            assert_eq!(
                log(&Padic::new(p, 0, u, 8).unwrap()),
                Ok(Padic::zero(p, 8).unwrap())
            );
        }
    }
}

#[test]
fn exponential_disc_boundary() {
    for unit in [1, 3, 5, 7] {
        assert!(matches!(
            exp(&Padic::new(2, 1, unit, 8).unwrap()),
            Err(Error::NoValue { .. })
        ));
    }
}
