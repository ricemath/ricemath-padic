//! Exact general-root replay and independent algebraic identities (route P).
#[cfg(test)]
mod common;
use ricemath_padic::arith::{neg, pow};
use ricemath_padic::logexp::{is_nth_power, nth_root, nth_root_count};
use ricemath_padic::roots::sqrt;
use ricemath_padic::{Error, Padic};

fn value(p: u64, text: &str) -> Padic {
    let fields: Vec<_> = text.split(':').collect();
    Padic::new(
        p,
        fields[0].parse().unwrap(),
        fields[1].parse().unwrap(),
        fields[2].parse().unwrap(),
    )
    .unwrap()
}

#[test]
fn replay_exact_rows() {
    let mut count = 0;
    for line in include_str!("data/nth_root.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
        .skip(1)
    {
        let c: Vec<_> = line.split('\t').collect();
        let p = c[2].parse().unwrap();
        let x = value(p, c[3]);
        let n = c[4].parse().unwrap();
        let got = match c[0] {
            "nth_root" => {
                nth_root(&x, n).map(|y| format!("{}:{}:{}", y.valuation(), y.unit(), y.precision()))
            }
            "is_nth_power" => is_nth_power(&x, n).map(|b| u8::from(b).to_string()),
            "nth_root_count" => nth_root_count(p, n).map(|k| k.to_string()),
            _ => panic!("unknown function"),
        };
        match (c[5], got) {
            ("-", Ok(y)) => assert_eq!(y, c[6], "{line}"),
            ("NoValue", Err(Error::NoValue { .. })) => {}
            (error, Err(Error::InvalidInput { name, .. })) => {
                assert_eq!(error, format!("InvalidInput:{name}"));
            }
            (_, other) => panic!("{line}: {other:?}"),
        }
        count += 1;
    }
    assert!(count >= 60);
}

#[test]
fn root_identities_and_square_agreement() {
    for p in [2, 3, 5, 7, 101] {
        for v in [-6, -1, 0, 1, 6] {
            for u in [1, p + 1, p * p - 1] {
                let x = Padic::new(p, v, u, 6).unwrap();
                assert_eq!(nth_root(&x, 1).unwrap(), x);
                for n in [1, 2, 3, 4, 5, 6, 10] {
                    if n % p == 0 {
                        continue;
                    }
                    let root = nth_root(&x, n);
                    assert_eq!(is_nth_power(&x, n).unwrap(), root.is_ok());
                    if let Ok(y) = root {
                        assert_eq!(y.precision(), x.precision());
                        assert_eq!(pow(&y, i64::try_from(n).unwrap()).unwrap(), x);
                        if n == 2 {
                            let other = sqrt(&x).unwrap();
                            assert!(y == other || y == neg(&other));
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn extreme_exponents_and_input_errors() {
    for p in [2, 7] {
        let x = Padic::new(p, 0, p + 1, if p == 2 { 62 } else { 22 }).unwrap();
        let y = nth_root(&x, u64::MAX).unwrap();
        let z = pow(&y, i64::MAX).unwrap();
        assert_eq!(
            ricemath_padic::arith::mul(&pow(&z, 2).unwrap(), &y).unwrap(),
            x
        );
        for v in [-(1 << 30), 1 << 30] {
            let x = Padic::new(p, v, 1, 1).unwrap();
            assert_eq!(nth_root(&x, 1).unwrap(), x);
            assert!(!is_nth_power(&x, u64::MAX).unwrap());
        }
        assert!(matches!(
            is_nth_power(&Padic::zero(p, 0).unwrap(), 1),
            Err(Error::NoValue { .. })
        ));
    }
    for p in [0, 1, 4, 1_048_583] {
        assert!(matches!(
            nth_root_count(p, 0),
            Err(Error::InvalidInput { name: "p", .. })
        ));
    }
    for n in [0, 5] {
        let x = Padic::new(5, 0, 1, 1).unwrap();
        assert!(matches!(
            is_nth_power(&x, n),
            Err(Error::InvalidInput { name: "n", .. })
        ));
    }
}
