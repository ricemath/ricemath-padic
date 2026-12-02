//! Exact principal-unit replay and algebraic identities (route P).
#[cfg(test)]
mod common;

use ricemath_padic::arith::{add, mul, pow, sub};
use ricemath_padic::convert::{from_integer, from_rational};
use ricemath_padic::logexp::{exp, log, principal_root, principal_unit, unit_power};
use ricemath_padic::roots::teichmuller;
use ricemath_padic::{Error, Padic};

#[test]
fn principal_unit_identities() {
    for p in [2, 3, 5, 7, 101] {
        for n in 1..20 {
            if n % p == 0 {
                continue;
            }
            let x = from_integer(p, i128::from(n), 6).unwrap();
            let u = principal_unit(&x).unwrap();
            assert_eq!(u.precision(), x.precision());
            assert_eq!(log(&u), log(&x));
            if p != 2 {
                let w = teichmuller(p, n % p, 6).unwrap();
                assert_eq!(mul(&u, &w).unwrap(), x);
            }
        }
    }
}

fn value(p: u64, text: &str) -> Padic {
    let (text, q) = text
        .split_once('@')
        .map_or((text, p), |(s, q)| (s, q.parse().unwrap()));
    let mut parts = text.split(':');
    Padic::new(
        q,
        parts.next().unwrap().parse().unwrap(),
        parts.next().unwrap().parse().unwrap(),
        parts.next().unwrap().parse().unwrap(),
    )
    .unwrap()
}

#[test]
fn replay_exact_rows() {
    let mut count = 0;
    for line in include_str!("data/unit_power.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
    {
        let c: Vec<_> = line.split('\t').collect();
        let p = c[2].parse().unwrap();
        let x = value(p, c[3]);
        let got = match c[0] {
            "principal_unit" => principal_unit(&x),
            "unit_power" => unit_power(&x, &value(p, c[4])),
            "principal_root" => principal_root(&x, c[4].parse().unwrap()),
            _ => panic!("unknown function"),
        };
        match (c[5], got) {
            ("-", Ok(y)) => assert_eq!(y, value(p, c[6]), "{line}"),
            ("NoValue", Err(Error::NoValue { .. })) => {}
            (error, Err(Error::InvalidInput { name, .. })) => {
                assert_eq!(error, format!("InvalidInput:{name}"));
            }
            (_, other) => panic!("{line}: {other:?}"),
        }
        count += 1;
    }
    assert!(count >= 300);
}

#[test]
fn powers_roots_and_series() {
    for p in [2_u64, 3, 5, 7, 101] {
        for s in 1..=4 {
            let scale = i128::from(p).pow(if p == 2 { s + 1 } else { s });
            let x = from_integer(p, 1 + scale, 8).unwrap();
            for numerator in [-7, -1, 0, 1, 9] {
                let a = from_rational(p, numerator, i128::from(p + 1), 4).unwrap();
                let b = from_integer(p, 3, 5).unwrap();
                let y = unit_power(&x, &a).unwrap();
                let product = mul(&y, &unit_power(&x, &b).unwrap()).unwrap();
                assert!(
                    sub(&unit_power(&x, &add(&a, &b).unwrap()).unwrap(), &product)
                        .unwrap()
                        .is_zero()
                );
                let series = exp(&mul(&a, &log(&x).unwrap()).unwrap()).unwrap();
                assert!(series.absolute_precision() >= y.absolute_precision());
                assert!(sub(&y, &series).unwrap().is_zero());
            }
            for n in [1_u64, 2, 3, 5, 12, u64::MAX] {
                if n % p != 0 {
                    let root = principal_root(&x, n).unwrap();
                    assert_eq!(root.precision(), x.precision());
                    if let Ok(e) = i64::try_from(n) {
                        assert_eq!(pow(&root, e).unwrap(), x);
                    } else {
                        let a = from_integer(p, i128::from(n), 8).unwrap();
                        assert_eq!(unit_power(&root, &a).unwrap(), x);
                    }
                }
            }
        }
    }
}

#[test]
fn exponent_uncertainty_and_extreme_valuations() {
    for p in [2_u64, 3, 5] {
        let s = if p == 2 { 2 } else { 1 };
        let x = from_integer(p, 1 + i128::from(p).pow(s), 10).unwrap();
        for a in [Padic::zero(p, 0).unwrap(), Padic::zero(p, 2).unwrap()] {
            let y = unit_power(&x, &a).unwrap();
            assert_eq!(
                (y.unit(), y.precision()),
                (1, u32::try_from(a.valuation()).unwrap() + s)
            );
        }
        let a = Padic::new(p, 1 << 30, 1, 1).unwrap();
        assert_eq!(
            unit_power(&x, &a).unwrap(),
            Padic::new(p, 0, 1, 10).unwrap()
        );
        let one = Padic::new(p, 0, 1, 10).unwrap();
        assert_eq!(unit_power(&one, &Padic::zero(p, 0).unwrap()).unwrap(), one);
    }
}
