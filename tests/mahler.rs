//! Exact replay of tests/data/mahler.tsv and the identities of the Mahler functions (route P).
#[cfg(test)]
mod common;

use ricemath_padic::arith::{add, sub};
use ricemath_padic::convert::from_integer;
use ricemath_padic::expansion::{mahler_coefficients, mahler_values};
use ricemath_padic::{Error, Padic};

const DATA: &str = include_str!("data/mahler.tsv");

type Mahler = fn(&[Padic], &mut [Padic]) -> Result<usize, Error>;

fn replay(name: &str, f: Mahler) -> usize {
    let mut failures = Vec::new();
    let mut rows = 0;
    for line in DATA.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        assert_eq!(c.len(), 7, "bad row {line:?}");
        if c[0] != name {
            continue;
        }
        rows += 1;
        let p = common::uint(c[2]);
        let out_len = usize::try_from(common::uint(c[3])).unwrap();
        let input: Vec<Padic> = common::fields(c[4])
            .iter()
            .map(|x| common::padic(p, x))
            .collect();
        let mut out = vec![Padic::zero(p, 0).unwrap(); out_len];
        let got = f(&input, &mut out);
        if c[5] != "-" {
            if !common::error_ok(c[5], &got) {
                failures.push(format!("{} {}: want {}, got {got:?}", c[0], c[1], c[5]));
            }
            continue;
        }
        let text: Vec<String> = match got {
            Ok(n) => out
                .iter()
                .take(n)
                .flat_map(|x| common::show(*x))
                .collect::<Vec<String>>(),
            Err(e) => vec![format!("{e:?}")],
        };
        if text.join(";") != c[6] {
            failures.push(format!("{} {} p={p}: want {}", c[0], c[1], c[6]));
        }
    }
    common::finish(&failures);
    rows
}

#[test]
fn replay_coefficients() {
    assert!(replay("mahler_coefficients", mahler_coefficients) >= 100);
}

#[test]
fn replay_values() {
    assert!(replay("mahler_values", mahler_values) >= 100);
}

fn ints(p: u64, ys: &[i128], prec: u32) -> Vec<Padic> {
    ys.iter()
        .map(|&y| from_integer(p, y, prec).unwrap())
        .collect()
}

fn poly(coef: &[i128], j: i128) -> i128 {
    coef.iter().rev().fold(0, |acc, &c| acc * j + c)
}

#[test]
fn roundtrip() {
    for p in [2, 3, 5, 7, 101] {
        for n in [1usize, 2, 5, 17, 40, 64] {
            let ys: Vec<i128> = (0..n)
                .map(|j| i128::try_from(j * j * 7 + j).unwrap() - 11)
                .collect();
            let f = ints(p, &ys, 8);
            let mut a = vec![f[0]; n];
            let mut back = vec![f[0]; n];
            assert_eq!(mahler_coefficients(&f, &mut a), Ok(n));
            assert_eq!(mahler_values(&a, &mut back), Ok(n));
            for (x, y) in back.iter().zip(&f) {
                // equal as known values: the difference is zero (precision may drop)
                assert!(sub(x, y).unwrap().is_zero(), "p={p} n={n}");
            }
        }
    }
}

#[test]
fn degree_bounds_coefficients() {
    for p in [3, 5, 101] {
        for coef in [
            vec![4],
            vec![1, -2],
            vec![3, 0, 5],
            vec![-1, 2, 3, 4, 5, -6],
        ] {
            let d = coef.len() - 1;
            let ys: Vec<i128> = (0..20).map(|j| poly(&coef, j)).collect();
            let f = ints(p, &ys, 8);
            let mut a = f.clone();
            assert_eq!(mahler_coefficients(&f, &mut a), Ok(20));
            for (k, x) in a.iter().enumerate() {
                if k > d {
                    assert!(x.is_zero(), "p={p} d={d} k={k}");
                }
            }
        }
    }
}

#[test]
fn binomial_gives_unit_vector() {
    for p in [2, 7] {
        for m in 0..12usize {
            let ys: Vec<i128> = (0..16usize)
                .map(|j| {
                    let mut c = 1i128;
                    // C(j, m) by the multiplicative rule; a zero factor gives 0 for j < m
                    for i in 0..m {
                        let top = i128::try_from(j).unwrap() - i128::try_from(i).unwrap();
                        c = c * top / i128::try_from(i + 1).unwrap();
                    }
                    c
                })
                .collect();
            let f = ints(p, &ys, 10);
            let mut a = f.clone();
            assert_eq!(mahler_coefficients(&f, &mut a), Ok(16));
            for (k, x) in a.iter().enumerate() {
                assert_eq!(x.is_zero(), k != m, "p={p} m={m} k={k}");
                if k == m {
                    assert_eq!((x.valuation(), x.unit()), (0, 1));
                }
            }
        }
    }
}

#[test]
fn linearity() {
    let p = 5;
    let g: Vec<i128> = (0..12).map(|j| j * j - 3).collect();
    let h: Vec<i128> = (0..12).map(|j| 5 * j + 2).collect();
    let s: Vec<i128> = g.iter().zip(&h).map(|(x, y)| x + y).collect();
    let (fg, fh, fs) = (ints(p, &g, 9), ints(p, &h, 9), ints(p, &s, 9));
    let mut ag = fg.clone();
    let mut ah = fh.clone();
    let mut asum = fs.clone();
    mahler_coefficients(&fg, &mut ag).unwrap();
    mahler_coefficients(&fh, &mut ah).unwrap();
    mahler_coefficients(&fs, &mut asum).unwrap();
    for ((x, y), z) in ag.iter().zip(&ah).zip(&asum) {
        assert_eq!(add(x, y).unwrap(), *z);
    }
}
