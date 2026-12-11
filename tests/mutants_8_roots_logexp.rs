//! Regression checks for surviving mutants of `roots`, `logexp` and `hensel` (row 8).
#[cfg(test)]
mod common;

use ricemath_padic::logexp::{is_nth_power, nth_root_count};
use ricemath_padic::roots::{hilbert_symbol, is_square, sqrt, square_class};
use ricemath_padic::{Error, Padic, add, exp, log, mul};

fn legendre_is_square(t: u64, p: u64) -> bool {
    (1..p).any(|s| (s * s) % p == t % p)
}

/// Odd `p`: a value is a square exactly when its residue is and its valuation is even; the
/// root squares back to the value and has the smaller residue of the two roots.
#[test]
fn sqrt_odd_squares_back_with_canonical_sign() {
    for p in [3_u64, 5, 7, 11, 13] {
        for r in 1..=3_u32 {
            let m = p.pow(r);
            for u in (1..m).filter(|u| u % p != 0) {
                for val in [0_i32, 2, 1] {
                    let x = Padic::new(p, val, u, r).unwrap();
                    let sq = legendre_is_square(u, p) && val % 2 == 0;
                    assert_eq!(is_square(&x), Ok(sq), "p={p} r={r} u={u} v={val}");
                    match sqrt(&x) {
                        Ok(y) => {
                            assert!(sq);
                            assert_eq!(y.valuation(), val / 2);
                            assert_eq!(y.precision(), r);
                            let yu = u128::from(y.unit());
                            assert_eq!(yu * yu % u128::from(m), u128::from(u));
                            assert!(y.unit() % p <= (p - 1) / 2);
                        }
                        Err(e) => {
                            assert!(!sq);
                            assert!(matches!(e, Error::NoValue { .. }));
                        }
                    }
                }
            }
        }
    }
}

/// `p = 2`: a unit is a square exactly when it is 1 modulo 8; the root has one digit less.
#[test]
fn sqrt_binary_squares_back() {
    for r in 3..=7_u32 {
        let m = 1_u128 << r;
        for u in (1..(1_u64 << r)).step_by(2) {
            let x = Padic::new(2, 0, u, r).unwrap();
            assert_eq!(is_square(&x), Ok(u % 8 == 1));
            if u % 8 == 1 {
                let y = sqrt(&x).unwrap();
                assert_eq!(y.precision(), r - 1);
                let yu = u128::from(y.unit());
                assert_eq!(yu * yu % m, u128::from(u), "r={r} u={u}");
            }
        }
    }
}

/// The square class of a non-residue unit is the least non-residue, for small and large primes.
#[test]
fn square_class_gives_least_non_residue() {
    for p in [3_u64, 5, 7, 11, 13, 17, 41, 73, 1_048_573] {
        let mut n = 2_u64;
        loop {
            let mut e = 1_u128;
            let (mut b, mut k) = (u128::from(n), (p - 1) / 2);
            while k > 0 {
                if k & 1 == 1 {
                    e = e * b % u128::from(p);
                }
                b = b * b % u128::from(p);
                k >>= 1;
            }
            if e != 1 {
                break;
            }
            n += 1;
        }
        let x = Padic::new(p, 0, n + p, 2).unwrap();
        assert_eq!(square_class(&x), Ok(i128::from(n)), "p={p}");
        let y = Padic::new(p, 0, 1 + p, 2).unwrap();
        assert_eq!(square_class(&y), Ok(1));
    }
}

/// Hilbert symbol at odd `p`: `(p, u)` is the Legendre symbol, `(a, b)` is bilinear;
/// units use precision 2 so that the unit exceeds `p`.
#[test]
fn hilbert_odd_prime_laws() {
    for p in [3_u64, 5, 7, 11] {
        let pp = Padic::new(p, 1, 1, 2).unwrap();
        let mut all = vec![pp];
        for u in (1..p * p).filter(|u| u % p != 0) {
            let a = Padic::new(p, 0, u, 2).unwrap();
            let s = if legendre_is_square(u, p) { 1 } else { -1 };
            assert_eq!(hilbert_symbol(&pp, &a), Ok(s));
            assert_eq!(hilbert_symbol(&a, &pp), Ok(s));
            assert_eq!(hilbert_symbol(&a, &a), Ok(1));
            all.push(a);
        }
        let m1 = Padic::new(p, 0, p * p - 1, 2).unwrap();
        let s = if legendre_is_square(p - 1, p) { 1 } else { -1 };
        assert_eq!(hilbert_symbol(&pp, &pp), Ok(s));
        assert_eq!(hilbert_symbol(&pp, &m1), Ok(s));
        let p3 = Padic::new(p, 3, 1, 2).unwrap();
        let p2 = Padic::new(p, 2, 1, 2).unwrap();
        assert_eq!(hilbert_symbol(&p2, &pp), Ok(1));
        assert_eq!(hilbert_symbol(&p3, &p3), Ok(s));
        for a in all.iter().take(12) {
            for b in all.iter().take(12) {
                let ab = mul(a, b).unwrap();
                for c in all.iter().take(6) {
                    let l = hilbert_symbol(c, &ab).unwrap();
                    let r = hilbert_symbol(c, a).unwrap() * hilbert_symbol(c, b).unwrap();
                    assert_eq!(l, r, "p={p}");
                }
            }
        }
    }
}

/// Hilbert symbol at 2: bilinear, symmetric, and the known values
/// `(-1,-1) = -1`, `(2, 5) = -1`, `(2, 7) = 1`, `(-1, 2) = 1`.
#[test]
fn hilbert_binary_laws() {
    let q = |v: i32, u: u64| Padic::new(2, v, u, 5).unwrap();
    assert_eq!(hilbert_symbol(&q(0, 31), &q(0, 31)), Ok(-1));
    assert_eq!(hilbert_symbol(&q(1, 1), &q(0, 5)), Ok(-1));
    assert_eq!(hilbert_symbol(&q(1, 1), &q(0, 7)), Ok(1));
    assert_eq!(hilbert_symbol(&q(0, 31), &q(1, 1)), Ok(1));
    let mut all = vec![];
    for v in 0..2 {
        for u in (1..32).step_by(2) {
            all.push(q(v, u));
        }
    }
    for a in &all {
        for b in &all {
            assert_eq!(hilbert_symbol(a, b), hilbert_symbol(b, a));
            let ab = mul(a, b).unwrap();
            for c in all.iter().step_by(3) {
                let l = hilbert_symbol(c, &ab).unwrap();
                let r = hilbert_symbol(c, a).unwrap() * hilbert_symbol(c, b).unwrap();
                assert_eq!(l, r);
            }
        }
    }
}

/// `nth_root_count` is `gcd(n, p - 1)`, also when `n` exceeds `p`, and it rejects a prime above `2^20`.
#[test]
fn nth_root_count_is_gcd() {
    assert_eq!(nth_root_count(7, 3), Ok(3));
    assert_eq!(nth_root_count(7, 4), Ok(2));
    assert_eq!(nth_root_count(7, 9), Ok(3));
    assert_eq!(nth_root_count(13, 6), Ok(6));
    assert_eq!(nth_root_count(13, 8), Ok(4));
    assert_eq!(nth_root_count(1_048_573, 3), Ok(3));
    assert!(nth_root_count(1_048_583, 3).is_err());
    assert!(nth_root_count(7, 0).is_err());
    assert!(nth_root_count(7, 7).is_err());
    assert!(nth_root_count(7, 14).is_err());
}

/// `is_nth_power` agrees with brute force over residues, with units that exceed `p`.
#[test]
fn is_nth_power_matches_brute_force() {
    for p in [5_u64, 7, 13] {
        for n in [2_u64, 3, 4, 6, 9] {
            let nv = i32::try_from(n).unwrap();
            for u in (1..p * p).filter(|u| u % p != 0) {
                let want = (1..p).any(|s| (0..n).fold(1, |acc, _| acc * s % p) == u % p);
                let x = Padic::new(p, 0, u, 2).unwrap();
                assert_eq!(is_nth_power(&x, n), Ok(want), "p={p} n={n} u={u}");
                let y = Padic::new(p, nv, u, 2).unwrap();
                assert_eq!(is_nth_power(&y, n), Ok(want));
                let z = Padic::new(p, nv + 1, u, 2).unwrap();
                assert_eq!(is_nth_power(&z, n), Ok(false));
            }
        }
    }
}

/// `log` is a group map: `log(xy) = log x + log y` on principal units; `exp` of `p`-multiples
/// is a group map from addition to multiplication.
#[test]
fn log_exp_group_laws() {
    for (p, r) in [(3_u64, 4_u32), (5, 3), (7, 3), (2, 6)] {
        let m = p.pow(r);
        let xs: Vec<Padic> = (1..m)
            .filter(|u| u % p == 1 % p && (p != 2 || u % 4 == 1))
            .map(|u| Padic::new(p, 0, u, r).unwrap())
            .collect();
        for x in xs.iter().take(10) {
            let l = log(x).unwrap();
            for y in xs.iter().take(10) {
                let lhs = log(&mul(x, y).unwrap()).unwrap();
                let rhs = add(&l, &log(y).unwrap()).unwrap();
                assert_eq!(lhs, rhs, "p={p} x={x:?} y={y:?}");
            }
        }
        let shift = if p == 2 { 2 } else { 1 };
        let vs: Vec<Padic> = (1..m.min(40))
            .filter(|k| k % p != 0)
            .map(|k| Padic::new(p, shift, k, r).unwrap())
            .collect();
        for a in vs.iter().take(8) {
            for b in vs.iter().take(8) {
                let s = add(a, b).unwrap();
                if let (Ok(ea), Ok(eb), Ok(es)) = (exp(a), exp(b), exp(&s)) {
                    assert_eq!(es, mul(&ea, &eb).unwrap(), "p={p} a={a:?} b={b:?}");
                }
            }
        }
    }
}
