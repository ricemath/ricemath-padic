//! Exact Newton polygon replay and independent root valuation identities.
#[cfg(test)]
mod common;
use ricemath_padic::hensel::{newton_polygon, root_valuations};

#[test]
fn replay_newton() {
    let mut rows = 0;
    for line in include_str!("data/newton.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
    {
        let a: Vec<_> = line.split('\t').collect();
        let p = a[2].parse().unwrap();
        let coeffs: Vec<i64> = a[3]
            .split(';')
            .filter(|s| *s != "-")
            .map(|s| s.parse().unwrap())
            .collect();
        let size = a[4].parse().unwrap();
        let result = if a[0] == "newton_polygon" {
            let mut out = vec![(0, 0); size];
            newton_polygon(p, &coeffs, &mut out).map(|n| {
                out[..n]
                    .iter()
                    .map(|(x, y)| format!("{x}:{y}"))
                    .collect::<Vec<_>>()
                    .join(";")
            })
        } else {
            assert_eq!(a[0], "root_valuations");
            let mut out = vec![(0, 0, 0); size];
            root_valuations(p, &coeffs, &mut out).map(|n| {
                out[..n]
                    .iter()
                    .map(|(x, y, z)| format!("{x}:{y}:{z}"))
                    .collect::<Vec<_>>()
                    .join(";")
            })
        };
        if a[5] == "-" {
            assert_eq!(result.unwrap(), a[6], "{line}");
        } else {
            assert!(common::error_ok(a[5], &result), "{line}: {result:?}");
        }
        rows += 1;
    }
    assert!(rows >= 300);
}

fn values(p: u64, c: &[i64]) -> Vec<(i64, u64, u32)> {
    let mut out = vec![(0, 0, 0); c.len()];
    let n = root_valuations(p, c, &mut out).unwrap();
    out.truncate(n);
    out
}

#[test]
fn products_scaling_and_zero_roots() {
    for p in [2_u32, 3, 5, 7] {
        for exponents in [vec![0, 1, 2], vec![1, 1, 3], vec![0, 0, 0], vec![2]] {
            let mut c = vec![1];
            for k in &exponents {
                let mut next = vec![0; c.len() + 1];
                for (i, a) in c.iter().enumerate() {
                    next[i] -= a * i64::from(p.pow(*k));
                    next[i + 1] += a;
                }
                c = next;
            }
            let expected: Vec<_> = exponents.iter().map(|k| i64::from(*k)).collect();
            let roots = values(u64::from(p), &c);
            let expanded: Vec<_> = roots
                .iter()
                .flat_map(|(n, d, count)| {
                    assert_eq!(*d, 1);
                    vec![*n; usize::try_from(*count).unwrap()]
                })
                .collect();
            assert_eq!(expanded, expected);
            let scaled: Vec<_> = c.iter().map(|a| a * i64::from(p)).collect();
            assert_eq!(values(u64::from(p), &scaled), roots);
            let shifted: Vec<_> = c
                .iter()
                .enumerate()
                .map(|(i, a)| a * i64::from(p.pow(u32::try_from(i).unwrap())))
                .collect();
            let wanted: Vec<_> = roots.iter().map(|(n, d, k)| (n - 1, *d, *k)).collect();
            assert_eq!(values(u64::from(p), &shifted), wanted);
            let mut zeros = vec![0, 0];
            zeros.extend(&c);
            zeros.extend([0, 0]);
            assert_eq!(values(u64::from(p), &zeros), roots);
            assert_eq!(
                roots.iter().map(|r| r.2).sum::<u32>(),
                u32::try_from(c.len() - 1).unwrap()
            );
        }
    }
}
