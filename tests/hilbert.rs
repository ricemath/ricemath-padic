//! Replay of tests/data/hilbert.tsv and the route P identities of the Hilbert symbol.
#[cfg(test)]
mod common;
use ricemath_padic::roots::{hilbert_symbol, is_square, square_class};
use ricemath_padic::{Padic, from_rational, mul, neg, sub};

const DATA: &str = include_str!("data/hilbert.tsv");

/// Reads the rows `(function, case, p, args, error, o, s, x)` of the data file.
fn rows() -> Vec<Vec<&'static str>> {
    let mut lines = DATA.lines().filter(|l| !l.starts_with('#'));
    let head: Vec<&str> = lines.next().expect("column line").split('\t').collect();
    assert_eq!(head.len(), 8);
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 8, "bad row {l:?}");
            f
        })
        .collect()
}

/// Replays one function; returns (rows, error rows).
fn replay(
    function: &str,
    f: impl Fn(u64, &[&str]) -> Result<String, ricemath_padic::Error>,
) -> (usize, usize) {
    let (mut n, mut errors, mut failures) = (0, 0, Vec::new());
    for r in rows().iter().filter(|r| r[0] == function) {
        n += 1;
        let p: u64 = r[2].parse().expect("prime");
        let args: Vec<&str> = r[3].split(';').collect();
        let got = f(p, &args);
        let at = format!("{function} {} p={p} args={}", r[1], r[3]);
        if r[4] != "-" {
            errors += 1;
            if !common::error_ok(r[4], &got) {
                failures.push(format!("{at}: expected {}, got {got:?}", r[4]));
            }
        } else if got.as_deref() != Ok(r[5]) {
            failures.push(format!("{at}: oracle {}, got {got:?}", r[5]));
        } else if r[6] != "-" && r[6] != r[5] || r[7] != "-" && r[7] != r[5] {
            failures.push(format!("{at}: routes disagree"));
        }
    }
    common::finish(&failures);
    (n, errors)
}

#[test]
fn replay_hilbert_symbol() {
    let (n, e) = replay("hilbert_symbol", |p, a| {
        hilbert_symbol(&common::padic(p, a[0]), &common::padic(p, a[1])).map(|s| s.to_string())
    });
    assert!(n > 200 && e >= 28, "{n} rows, {e} errors");
}

#[test]
fn replay_square_class() {
    let (n, e) = replay("square_class", |p, a| {
        square_class(&common::padic(p, a[0])).map(|s| s.to_string())
    });
    assert!(n > 100 && e >= 10, "{n} rows, {e} errors");
}

/// The test values `n / d` of the prime `p`, nonzero, to a precision fit for `p = 2`.
fn values(p: u64) -> Vec<Padic> {
    let mut out = Vec::new();
    for n in 1..=12_i128 {
        for d in 1..=5_i128 {
            out.push(from_rational(p, n, d, prec(p)).unwrap());
            out.push(from_rational(p, -n, d, prec(p)).unwrap());
        }
    }
    out
}

/// A precision with `p^prec` in range; at 2 it keeps three digits after `1 - a`.
fn prec(p: u64) -> u32 {
    if p == 2 { 12 } else { 4 }
}

const PRIMES: [u64; 5] = [2, 3, 5, 7, 101];

#[test]
fn symmetry_and_negation() {
    for p in PRIMES {
        let v = values(p);
        for a in &v {
            assert_eq!(hilbert_symbol(a, &neg(a)).unwrap(), 1, "(a, -a) p={p}");
            for b in &v {
                let s = hilbert_symbol(a, b).unwrap();
                assert_eq!(s, hilbert_symbol(b, a).unwrap(), "symmetry p={p}");
                assert!(s == 1 || s == -1);
            }
        }
    }
}

#[test]
fn a_and_one_minus_a() {
    for p in PRIMES {
        let one = from_rational(p, 1, 1, prec(p)).unwrap();
        for a in values(p) {
            let Ok(b) = sub(&one, &a) else { continue };
            if b.is_zero() || b.precision() < 3 {
                continue;
            }
            assert_eq!(hilbert_symbol(&a, &b).unwrap(), 1, "(a, 1-a) p={p} a={a:?}");
        }
    }
}

#[test]
fn bilinear_and_squares() {
    for p in PRIMES {
        let v = values(p);
        for a in v.iter().step_by(3) {
            for b in v.iter().step_by(4) {
                for c in v.iter().step_by(5) {
                    let ab = mul(a, b).unwrap();
                    let left = hilbert_symbol(&ab, c).unwrap();
                    let right = hilbert_symbol(a, c).unwrap() * hilbert_symbol(b, c).unwrap();
                    assert_eq!(left, right, "bilinear p={p}");
                }
            }
        }
        for b in v.iter().filter(|b| is_square(b).unwrap()) {
            for a in &v {
                assert_eq!(hilbert_symbol(a, b).unwrap(), 1, "square p={p}");
            }
        }
    }
}

#[test]
fn square_class_is_a_class() {
    for p in PRIMES {
        for a in &values(p) {
            let class = square_class(a).unwrap();
            let rep = from_rational(p, class, 1, prec(p)).unwrap();
            // x and its class differ by a square: x * rep is a square.
            assert!(is_square(&mul(a, &rep).unwrap()).unwrap(), "p={p} a={a:?}");
        }
    }
}
