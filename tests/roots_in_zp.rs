//! Exact generated replay and independent identities for all integral roots.
#[cfg(test)]
mod common;

use ricemath_padic::hensel::{root_valuations, roots_in_zp, simple_roots};
use ricemath_padic::{Error, Padic};

fn representative(x: Padic) -> u64 {
    x.unit() * x.prime().pow(u32::try_from(x.valuation()).unwrap())
}

#[test]
fn replay_roots_in_zp_and_properties() {
    let mut rows = 0;
    for line in include_str!("data/roots_in_zp.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
    {
        let fields: Vec<_> = line.split('\t').collect();
        let [_, _, p, coefficients, prec, capacity, error, expected] = fields[..] else {
            panic!("bad generated row");
        };
        let p: u64 = p.parse().unwrap();
        let prec: u32 = prec.parse().unwrap();
        let coefficients: Vec<i64> = coefficients
            .split(';')
            .filter(|s| *s != "-")
            .map(|s| s.parse().unwrap())
            .collect();
        let mut out = vec![Padic::zero(2, 0).unwrap(); capacity.parse().unwrap()];
        match roots_in_zp(p, &coefficients, prec, &mut out) {
            Ok(n) => {
                assert_eq!(error, "-", "{line}");
                let actual: Vec<_> = out[..n].iter().copied().map(representative).collect();
                let expected: Vec<u64> = expected
                    .split(';')
                    .filter(|s| *s != "-")
                    .map(|s| s.parse().unwrap())
                    .collect();
                assert_eq!(actual, expected, "{line}");
                for root in &out[..n] {
                    assert_eq!(root.absolute_precision(), i64::from(prec));
                    let modulus = i128::from(p).pow(prec);
                    let value = coefficients.iter().rev().fold(0_i128, |v, c| {
                        (v * i128::from(representative(*root)) + i128::from(*c)).rem_euclid(modulus)
                    });
                    assert_eq!(value, 0, "{line}");
                }
                let mut simple = vec![Padic::zero(p, 0).unwrap(); coefficients.len()];
                let count = simple_roots(p, &coefficients, prec, &mut simple).unwrap();
                assert!(
                    simple[..count].iter().all(|x| out[..n].contains(x)),
                    "{line}"
                );
                let mut slopes = vec![(0, 0, 0); coefficients.len()];
                let count = root_valuations(p, &coefficients, &mut slopes).unwrap();
                let finite: u32 = slopes[..count]
                    .iter()
                    .filter(|(num, _, _)| *num >= 0)
                    .map(|(_, _, multiplicity)| *multiplicity)
                    .sum();
                // The polygon omits zero roots, whose valuation is infinite.
                let zeros = coefficients.iter().take_while(|c| **c == 0).count();
                assert!(n <= usize::try_from(finite).unwrap() + zeros, "{line}");
            }
            Err(Error::InvalidInput { name, .. }) => {
                assert_eq!(error, format!("InvalidInput:{name}"), "{line}")
            }
            Err(Error::NoValue { .. }) => assert_eq!(error, "NoValue", "{line}"),
            Err(other) => panic!("unexpected error: {other}"),
        }
        rows += 1;
    }
    assert!(rows >= 60);
}
