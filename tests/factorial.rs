//! Exact factorial data and independent gamma and binomial identities.
#[cfg(test)]
mod common;

use ricemath_padic::gamma::{binomial_padic, factorial_padic, factorial_unit, morita_gamma};
use ricemath_padic::{Padic, arith, from_integer};

#[test]
fn replay_factorial() {
    let mut count = 0;
    for line in include_str!("data/factorial.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
        .skip(1)
    {
        let fields: Vec<_> = line.split('\t').collect();
        let [name, p, n, k, prec, error, value] = fields.as_slice() else {
            panic!("bad row: {line}");
        };
        let (p, n, k, prec) = (
            p.parse().unwrap(),
            n.parse().unwrap(),
            k.parse().unwrap(),
            prec.parse().unwrap(),
        );
        let got = match *name {
            "factorial_unit" => factorial_unit(p, n, prec),
            "factorial_padic" => factorial_padic(p, n, prec),
            "binomial_padic" => binomial_padic(p, n, k, prec),
            _ => panic!("unknown function: {name}"),
        };
        if *error == "-" {
            assert_eq!(common::show(got.unwrap()).join(";"), *value, "{line}");
        } else {
            assert!(common::error_ok(error, &got), "{line}: {got:?}");
        }
        count += 1;
    }
    assert!(count >= 300);
}

#[test]
fn gamma_blocks() {
    for (p, prec) in [(2_u64, 1_u32), (2, 2), (2, 3), (3, 3), (5, 3), (7, 2)] {
        for n in 0..p.pow(prec) {
            let u = factorial_unit(p, n, prec).unwrap();
            let lower = factorial_unit(p, n / p, prec).unwrap();
            let w = arith::div(&u, &lower).unwrap();
            let g = morita_gamma(&from_integer(p, i128::from(n + 1), prec).unwrap()).unwrap();
            let modulus = p.pow(prec.min(g.precision()));
            let expected = if n % 2 == 0 {
                modulus - g.unit() % modulus
            } else {
                g.unit()
            };
            assert_eq!(w.unit() % modulus, expected % modulus, "p={p} n={n}");
        }
    }
}

#[test]
fn binomial_identities() {
    for p in [2, 3, 5, 7, 101] {
        for n in [0, 1, 2, 10, 31, 100, 1000, 1_000_000] {
            for k in [0, n / 2, n] {
                let b = binomial_padic(p, n, k, 2).unwrap();
                assert_eq!(b, binomial_padic(p, n, n - k, 2).unwrap());
                let a = factorial_padic(p, k, 2).unwrap();
                let c = factorial_padic(p, n - k, 2).unwrap();
                let product = arith::mul(&arith::mul(&b, &a).unwrap(), &c).unwrap();
                assert_eq!(product, factorial_padic(p, n, 2).unwrap());
            }
        }
    }
    // A binomial can exist even when each factorial exceeds the valuation cap.
    assert_eq!(
        binomial_padic(2, u64::MAX, 0, 20).unwrap(),
        Padic::new(2, 0, 1, 20).unwrap()
    );
}
