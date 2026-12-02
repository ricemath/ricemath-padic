//! Exact quadratic-form replay and route P identities.
#[cfg(test)]
mod common;
use ricemath_padic::roots::{form_discriminant, hasse_invariant, is_isotropic};
use ricemath_padic::{Padic, from_integer, mul, neg};

#[test]
fn replay_quadratic_forms() {
    let mut count = 0;
    for line in include_str!("data/quadratic_form.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let fields: Vec<_> = line.split('\t').collect();
        let [function, p, args, error, oracle, independent] = fields.as_slice() else {
            panic!("bad row {line}");
        };
        let p = p.parse().unwrap();
        let diag: Vec<_> = args
            .split(';')
            .filter(|s| !s.is_empty())
            .map(|s| {
                let v: Vec<_> = s.split(',').collect();
                Padic::new(
                    v[0].parse().unwrap_or(p),
                    v[1].parse().unwrap(),
                    v[2].parse().unwrap(),
                    v[3].parse().unwrap(),
                )
                .unwrap()
            })
            .collect();
        let got = match *function {
            "form_discriminant" => form_discriminant(&diag).map(|v| v.to_string()),
            "hasse_invariant" => hasse_invariant(&diag).map(|v| v.to_string()),
            "is_isotropic" => is_isotropic(&diag).map(|v| v.to_string()),
            _ => panic!("unknown function"),
        };
        if *error == "-" {
            assert_eq!(oracle, independent, "routes: {line}");
            assert_eq!(got.as_deref(), Ok(*oracle), "{line}");
        } else {
            assert!(common::error_ok(error, &got), "{line}: {got:?}");
        }
        count += 1;
    }
    assert!(count >= 60);
}

#[test]
fn square_factors_permutations_and_isotropic_families() {
    for p in [2, 3, 5, 7] {
        let value = |a| from_integer(p, a, 8).unwrap();
        for a in [-7, -1, 1, 2, 3, 5, 9] {
            for n in 1..=8 {
                let mut diag: Vec<_> = (0..n).map(|i| value(a + 10 * i)).collect();
                let expected = (
                    form_discriminant(&diag),
                    hasse_invariant(&diag),
                    is_isotropic(&diag),
                );
                diag[0] = mul(&diag[0], &value(i128::from(p * p * 9))).unwrap();
                diag.reverse();
                assert_eq!(
                    expected,
                    (
                        form_discriminant(&diag),
                        hasse_invariant(&diag),
                        is_isotropic(&diag)
                    )
                );
                if n >= 5 {
                    assert_eq!(is_isotropic(&diag), Ok(true));
                }
            }
            let x = value(a);
            assert_eq!(is_isotropic(&[x, neg(&x)]), Ok(true));
        }
    }
}
