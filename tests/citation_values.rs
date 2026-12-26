//! Checks of the starting equations used in the derivations of docs/methods and of the printed lemma.
#[cfg(test)]
mod common;

use ricemath_padic::hensel::{hensel_lift, hensel_lift_general, newton_polygon, root_valuations};
use ricemath_padic::logexp::{exp, log, nth_root_count};
use ricemath_padic::roots::{is_square, sqrt, teichmuller};
use ricemath_padic::{
    Padic, binomial_padic, factorial_unit, from_integer, from_rational, inverse,
    mahler_coefficients, morita_gamma, mul, pow, sub, to_rational,
};

/// The integer `unit` of a unit `x` is checked against `f` modulo `p^prec`.
fn residue_zero(x: &Padic, f: impl Fn(u128) -> i128) -> bool {
    let m = u128::from(x.prime()).pow(x.precision());
    let r = f(u128::from(x.unit())).rem_euclid(i128::try_from(m).unwrap());
    r == 0
}

// Conrad, Hensel's lemma, Theorem 2.1: f(a) = 0 mod p, f'(a) != 0 mod p gives a root of f in Z_p that is a mod p.
#[test]
fn hensel_lemma_root_of_t2_minus_2_mod_7() {
    // 3^2 = 2 mod 7 and f'(3) = 6 is not 0 mod 7.
    let r = hensel_lift(7, &[-2, 0, 1], 3, 6).unwrap();
    assert_eq!(r.valuation(), 0);
    assert_eq!(r.unit() % 7, 3);
    assert!(residue_zero(&r, |t| {
        let t = i128::try_from(t).unwrap();
        t * t - 2
    }));
}

/// Conrad, Section 4: |f(a)| < |f'(a)|^2 gives a root near a. Here f = t^2 - 17, a = 1, p = 2: v(f(a)) = 4 > 2 v(f'(a)) = 2.
#[test]
fn stronger_lemma_root_of_t2_minus_17_in_z2() {
    let r = hensel_lift_general(2, &[-17, 0, 1], 1, 3, 12).unwrap();
    assert_eq!(r.valuation(), 0);
    assert!(residue_zero(&r, |t| {
        let t = i128::try_from(t).unwrap();
        t * t - 17
    }));
}

// Derivation of sqrt and is_square for p = 2: (1 + 2k)^2 = 1 + 8 (k (k + 1) / 2).
#[test]
fn odd_squares_are_one_mod_eight_and_the_test_agrees() {
    for k in 0..40_u64 {
        let n = (1 + 2 * k) * (1 + 2 * k);
        assert_eq!(n, 1 + 8 * (k * (k + 1) / 2));
    }
    for (n, want) in [
        (17_i128, true),
        (9, true),
        (5, false),
        (3, false),
        (7, false),
    ] {
        assert_eq!(
            is_square(&from_integer(2, n, 8).unwrap()).unwrap(),
            want,
            "n = {n}"
        );
    }
    let s = sqrt(&from_integer(7, 2, 6).unwrap()).unwrap();
    assert!(residue_zero(&s, |t| {
        let t = i128::try_from(t).unwrap();
        t * t - 2
    }));
}

// The number of n-th roots of 1 in Z_p is gcd(n, p - 1).
#[test]
fn root_of_unity_count_is_gcd() {
    assert_eq!(nth_root_count(7, 3).unwrap(), 3);
    assert_eq!(nth_root_count(7, 4).unwrap(), 2);
    assert_eq!(nth_root_count(7, 5).unwrap(), 1);
}

/// Teichmuller: w^p = w, and w = a mod p.
#[test]
fn teichmuller_fixed_by_p_th_power() {
    let w = teichmuller(7, 3, 6).unwrap();
    assert_eq!(w.unit() % 7, 3);
    let wp = pow(&w, 7).unwrap();
    assert_eq!((wp.valuation(), wp.unit()), (w.valuation(), w.unit()));
}

/// Inverse and power: valuations add, the unit is inverted. x = 7^2 * 3.
#[test]
fn inverse_and_power_valuations() {
    let x = from_integer(7, 49 * 3, 6).unwrap();
    assert_eq!(pow(&x, 3).unwrap().valuation(), 6);
    let y = from_integer(7, 3, 6).unwrap();
    let one = mul(&y, &inverse(&y).unwrap()).unwrap();
    assert_eq!((one.valuation(), one.unit()), (0, 1));
    assert_eq!(inverse(&x).unwrap().valuation(), -2);
}

/// log(exp(x)) = x for v(x) >= 1, p odd (the equality of formal power series).
#[test]
fn log_of_exp_is_identity() {
    let x = from_integer(7, 7 * 3, 6).unwrap();
    let back = log(&exp(&x).unwrap()).unwrap();
    let d = sub(&back, &x).unwrap();
    assert!(d.is_zero() || d.valuation() >= 5, "difference {d:?}");
}

/// Unit part of n! modulo p^prec, from Legendre: n! with the factors of p removed. 20! = 2432902008176640000.
#[test]
fn factorial_unit_matches_stripped_factorial() {
    let mut f: u128 = (1..=20).product();
    while f % 7 == 0 {
        f /= 7;
    }
    let u = factorial_unit(7, 20, 4).unwrap();
    assert_eq!(u128::from(u.unit()), f % 2401);
}

// Binomial: C(n, k) = n! / (k! (n - k)!). C(14, 3) = 364 = 7 * 52 has v_7 = 1 (v(14!) - v(3!) - v(11!) = 2 - 0 - 1).
#[test]
fn binomial_valuation_and_unit() {
    let b = binomial_padic(7, 14, 3, 3).unwrap();
    assert_eq!(b.valuation(), 1);
    let c: u128 = 364 / 7;
    assert_eq!(u128::from(b.unit()), c % 343);
}

// Morita: Gamma_p(n) = (-1)^n product of j < n with p not dividing j.
#[test]
fn morita_gamma_from_definition() {
    let n: u64 = 10;
    let m: i128 = 343;
    let mut prod: i128 = 1;
    for j in 1..n {
        if j % 7 != 0 {
            prod = prod * i128::from(j) % m;
        }
    }
    if n % 2 == 1 {
        prod = -prod;
    }
    let g = morita_gamma(&from_integer(7, i128::from(n), 3).unwrap()).unwrap();
    assert_eq!(i128::from(g.unit()), prod.rem_euclid(m));
}

/// Newton polygon of (t - 1)(t - 7) = t^2 - 8 t + 7: the root valuations are 0 and 1.
#[test]
fn polygon_of_t_minus_1_times_t_minus_7() {
    let mut pts = [(0_u32, 0_u32); 3];
    let n = newton_polygon(7, &[7, -8, 1], &mut pts).unwrap();
    assert_eq!(&pts[..n], &[(0, 1), (1, 0), (2, 0)]);
    let mut v = [(0_i64, 0_u64, 0_u32); 3];
    let n = root_valuations(7, &[7, -8, 1], &mut v).unwrap();
    let mut got = v[..n].to_vec();
    got.sort_unstable();
    assert_eq!(got, [(0, 1, 1), (1, 1, 1)]);
}

/// Rational reconstruction: 3/5 mod 7^6 is recovered, since 3 and 5 are below sqrt((7^6 - 1)/2) = 242.
#[test]
fn rational_reconstruction_round_trip() {
    let x = from_rational(7, 3, 5, 6).unwrap();
    assert_eq!(to_rational(&x).unwrap(), (3, 5));
}

// Mahler: for f(n) = n^2 the coefficients are a_k = (D^k f)(0): 0, 1, 2, 0.
#[test]
fn mahler_coefficients_of_squares() {
    let vals: Vec<Padic> = (0..4_i128)
        .map(|n| from_integer(7, n * n, 6).unwrap())
        .collect();
    let mut out = vals.clone();
    assert_eq!(mahler_coefficients(&vals, &mut out).unwrap(), 4);
    assert!(out[0].is_zero() && out[3].is_zero());
    assert_eq!(to_rational(&out[1]).unwrap(), (1, 1));
    assert_eq!(to_rational(&out[2]).unwrap(), (2, 1));
}
