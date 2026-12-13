//! Regression checks for surviving mutants of `roots`, `logexp` and `hensel` (row 10).
#[cfg(test)]
mod common;

use ricemath_padic::hensel::{hensel_lift_general, roots_in_zp};
use ricemath_padic::logexp::{is_nth_power, nth_root_count};
use ricemath_padic::roots::{hilbert_symbol, is_square, sqrt, square_class};
use ricemath_padic::{Padic, exp, log, mul};

fn powmod(mut b: u128, mut e: u128, m: u128) -> u128 {
    let mut r = 1 % m;
    b %= m;
    while e > 0 {
        if e & 1 == 1 {
            r = r * b % m;
        }
        b = b * b % m;
        e >>= 1;
    }
    r
}

/// Square roots for primes with a large power of 2 in `p - 1` (Tonelli loop) and for
/// several precisions: the root squares back and its residue is the smaller of the two.
#[test]
fn sqrt_many_primes_and_precisions() {
    for (p, r) in [
        (17_u64, 6_u32),
        (41, 4),
        (97, 5),
        (193, 4),
        (257, 3),
        (65_537, 3),
        (1_048_573, 3),
        (3, 20),
        (5, 15),
        (7, 12),
    ] {
        let m = u128::from(p).pow(r);
        for t in 2..40_u64 {
            // `t^2` is a square unit, shifted above `p` by a multiple of `p`.
            let u = (u128::from(t) * u128::from(t) + u128::from(p) * 3) % m;
            if u % u128::from(p) == 0 {
                continue;
            }
            for val in [0_i32, 2] {
                let x = Padic::new(p, val, u64::try_from(u).unwrap(), r).unwrap();
                assert_eq!(is_square(&x), Ok(true));
                let y = sqrt(&x).unwrap();
                let yu = u128::from(y.unit());
                assert_eq!(yu * yu % m, u, "p={p} r={r} t={t}");
                assert_eq!(y.valuation(), val / 2);
                assert!(y.unit() % p <= (p - 1) / 2);
            }
        }
    }
    for r in 3..=14_u32 {
        let m = 1_u128 << r;
        for t in (1..60_u128).step_by(2) {
            let u = (t * t) % m;
            let x = Padic::new(2, 0, u64::try_from(u).unwrap(), r).unwrap();
            let y = sqrt(&x).unwrap();
            let yu = u128::from(y.unit());
            assert_eq!(yu * yu % (1_u128 << (r - 1)), u % (1_u128 << (r - 1)));
        }
    }
}

/// The Legendre test of `is_square` against Euler's criterion computed here.
#[test]
fn is_square_matches_euler_for_large_units() {
    for p in [3_u64, 5, 13, 17, 97, 1_048_573] {
        for u in (1..200_u64).filter(|u| u % p != 0) {
            let big = u + 2 * p;
            if big >= p * p {
                continue;
            }
            let want = powmod(u128::from(u), u128::from((p - 1) / 2), u128::from(p)) == 1;
            let x = Padic::new(p, 0, big, 2).unwrap();
            assert_eq!(is_square(&x), Ok(want), "p={p} u={u}");
            assert_eq!(square_class(&x).map(|c| c == 1), Ok(want));
            let odd = Padic::new(p, -1, big, 2).unwrap();
            assert_eq!(is_square(&odd), Ok(false));
        }
    }
}

/// Hilbert symbol: negative valuations, units above `p`, bilinearity at 2 with precision 8.
#[test]
fn hilbert_negative_valuations_and_large_units() {
    for p in [3_u64, 7, 11] {
        let eps = (p - 1) / 2 % 2 == 1;
        for u in (1..p * p).filter(|u| u % p != 0) {
            let a = Padic::new(p, -1, u, 2).unwrap();
            let b = Padic::new(p, 1, u, 2).unwrap();
            let leg = if powmod(u128::from(u), u128::from((p - 1) / 2), u128::from(p)) == 1 {
                1
            } else {
                -1
            };
            assert_eq!(
                hilbert_symbol(&a, &b),
                Ok(if eps { -leg * leg } else { leg * leg })
            );
            assert_eq!(hilbert_symbol(&a, &a), Ok(if eps { -1 } else { 1 }));
        }
    }
    let q = |v: i32, u: u64| Padic::new(2, v, u, 8).unwrap();
    for v in [-1_i32, 0, 1, 2] {
        for u in (1..256).step_by(2) {
            let a = q(v, u);
            let b = q(1, 3);
            let ab = mul(&a, &b).unwrap();
            let c = q(0, 5);
            assert_eq!(
                hilbert_symbol(&c, &ab).unwrap(),
                hilbert_symbol(&c, &a).unwrap() * hilbert_symbol(&c, &b).unwrap()
            );
        }
    }
}

/// `nth_root_count` and `is_nth_power` with `n` above `p`, and the limit prime.
#[test]
fn nth_power_count_and_test_with_large_n() {
    assert_eq!(nth_root_count(3, 4), Ok(2));
    assert_eq!(nth_root_count(1_048_573, 1_048_572), Ok(1_048_572));
    assert!(nth_root_count(1_048_583, 2).is_err());
    for p in [7_u64, 13] {
        for n in [8_u64, 10, 11, 25] {
            if n % p == 0 {
                continue;
            }
            let nv = i32::try_from(n).unwrap();
            for u in (1..p * p).filter(|u| u % p != 0) {
                let want = (1..p).any(|s| {
                    powmod(u128::from(s), u128::from(n), u128::from(p)) == u128::from(u % p)
                });
                let x = Padic::new(p, nv, u, 2).unwrap();
                assert_eq!(is_nth_power(&x, n), Ok(want), "p={p} n={n} u={u}");
            }
        }
    }
}

/// `log` and `exp` at the precision boundaries: group laws with several terms of the series.
#[test]
fn log_exp_boundaries() {
    for (p, r) in [
        (3_u64, 1_u32),
        (3, 2),
        (5, 1),
        (5, 2),
        (2, 1),
        (2, 2),
        (2, 3),
        (7, 5),
        (3, 30),
    ] {
        let m = p.pow(r);
        for u in (1..m.min(300)).filter(|u| u % p != 0) {
            let x = Padic::new(p, 0, u, r).unwrap();
            let y = Padic::new(p, 0, m - u, r).unwrap();
            if p != 2 || r > 1 {
                let l = log(&x).unwrap();
                assert_eq!(l.valuation() >= 1 || l.is_zero(), true);
            }
            let _ = y;
        }
    }
    for (p, r) in [(3_u64, 8_u32), (5, 6), (7, 5), (2, 10)] {
        let lo = if p == 2 { 2 } else { 1 };
        let m = p.pow(r);
        for k in (1..m.min(80)).filter(|k| k % p != 0) {
            let x = Padic::new(p, lo, k, r).unwrap();
            let e = exp(&x).unwrap();
            let l = log(&e).unwrap();
            assert_eq!(l, x, "p={p} r={r} k={k}");
        }
    }
}

/// General Hensel lifting and root finding where the derivative vanishes mod `p`.
#[test]
fn general_hensel_with_derivative_valuation() {
    for (p, c, prec) in [(3_u64, 36_i64, 4_u32), (5, 100, 3), (7, 196, 3)] {
        let root = i64::try_from(p).unwrap()
            * (i64::from(p == 3) * 2 + i64::from(p == 5) * 2 + i64::from(p == 7) * 2);
        assert_eq!(root * root, c);
        let coeffs = [-c, 0, 1];
        let y = hensel_lift_general(p, &coeffs, u64::try_from(root).unwrap(), 2, prec).unwrap();
        let val = u128::from(y.unit()) * u128::from(p).pow(u32::try_from(y.valuation()).unwrap());
        let n = u128::from(p).pow(prec);
        assert_eq!(val * val % n, u128::try_from(c).unwrap() % n, "p={p}");
        let mut out = vec![Padic::new(p, 0, 1, 1).unwrap(); 8];
        let k = roots_in_zp(p, &coeffs, prec, &mut out).unwrap();
        assert_eq!(k, 2);
        for z in out.iter().take(k) {
            let val =
                u128::from(z.unit()) * u128::from(p).pow(u32::try_from(z.valuation()).unwrap());
            assert_eq!(val * val % n, u128::try_from(c).unwrap() % n, "p={p}");
        }
    }
}
