//! Generated exact replay and independent identities for general Hensel lifting.
#[cfg(test)]
mod common;

use ricemath_padic::hensel::{hensel_lift, hensel_lift_general};
use ricemath_padic::{Error, Padic};

fn representative(x: Padic) -> u64 {
    x.unit() * x.prime().pow(u32::try_from(x.valuation()).unwrap())
}

#[test]
fn replay_general_hensel() {
    let mut count = 0;
    for line in include_str!("data/general_hensel.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
    {
        let fields: Vec<_> = line.split('\t').collect();
        let [_, _, p, coefficients, a0, k, prec, error, expected] = fields[..] else {
            panic!("bad generated row");
        };
        let coefficients: Vec<i64> = coefficients
            .split(';')
            .filter(|s| *s != "-")
            .map(|s| s.parse().unwrap())
            .collect();
        let p: u64 = p.parse().unwrap();
        let prec: u32 = prec.parse().unwrap();
        let actual = hensel_lift_general(
            p,
            &coefficients,
            a0.parse().unwrap(),
            k.parse().unwrap(),
            prec,
        );
        match actual {
            Ok(x) => {
                assert_eq!(error, "-", "{line}");
                assert_eq!(representative(x).to_string(), expected, "{line}");
                assert_eq!(x.absolute_precision(), i64::from(prec));
                let modulus = i128::from(p).pow(prec);
                let value = coefficients.iter().rev().fold(0_i128, |v, c| {
                    (v * i128::from(representative(x)) + i128::from(*c)).rem_euclid(modulus)
                });
                assert_eq!(value, 0, "{line}");
            }
            Err(Error::InvalidInput { name, .. }) => {
                assert_eq!(error, format!("InvalidInput:{name}"), "{line}");
            }
            Err(Error::NoValue { .. }) => assert_eq!(error, "NoValue", "{line}"),
            Err(other) => panic!("unexpected error: {other}"),
        }
        count += 1;
    }
    assert!(count >= 250);
}

#[test]
fn simple_lifts_agree_and_precision_truncates() {
    for p in [2, 3, 5, 7] {
        for a0 in 0..p {
            let coefficients = [-i64::try_from(a0).unwrap(), 1];
            for prec in 1..8 {
                assert_eq!(
                    hensel_lift_general(p, &coefficients, a0, 1, prec),
                    hensel_lift(p, &coefficients, a0, prec)
                );
            }
        }
    }
    for prec in 1..20 {
        let low = hensel_lift_general(2, &[-17, 0, 1], 1, 1, prec).unwrap();
        let high = hensel_lift_general(2, &[-17, 0, 1], 1, 1, prec + 1).unwrap();
        assert_eq!(representative(low), representative(high) % 2_u64.pow(prec));
    }
    for (p, coefficients, a0) in [(7, vec![-2, 0, 1], 3), (5, vec![1, 0, 1], 2)] {
        for prec in 1..10 {
            assert_eq!(
                hensel_lift_general(p, &coefficients, a0, 1, prec),
                hensel_lift(p, &coefficients, a0, prec)
            );
        }
    }
}
