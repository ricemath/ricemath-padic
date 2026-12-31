//! Edge inputs: the smallest and the largest numbers, 0 and -1 in each argument of each plain function, extreme
//! `Padic` values, and wrong lengths. The result is an error or a value, never a panic. The message names the function.
//! This library has whole numbers and exact values only, so no float (NaN, infinity, -0.0) is an input or a result.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_padic::*;
use std::panic::catch_unwind;

// not here: int128_from_i64: C header helper for a 128-bit integer, not a function of the crate
// not here: int128_from_u64: C header helper for a 128-bit integer, not a function of the crate
// not here: error_kind: C header function that reads an error code, not a function of the crate
// not here: error_kind_name: C header function that gives the text of an error code
// not here: version: gives a text, no number to test
// not here: prime: accessor with no argument; the stored field is tested in tests/plain_api.rs
// not here: unit: accessor with no argument; the stored field is tested in tests/plain_api.rs
// not here: precision: accessor with no argument; the stored field is tested in tests/plain_api.rs
// not here: is_zero: accessor with no argument; the stored flag is tested in tests/plain_api.rs

const PRIMES: [u64; 8] = [7, 2, 0, 1, 4, u64::MAX, 2_305_843_009_213_693_951, 5];
const U64S: [u64; 5] = [0, 1, 3, u64::MAX, 100];
const SMALL: [u64; 5] = [0, 1, 3, 40, 100];
const PRECS: [u32; 5] = [0, 1, 5, u32::MAX, 62];
const VALS: [i32; 5] = [0, -1, i32::MIN, i32::MAX, 5];
const I128S: [i128; 6] = [0, -1, 1, i128::MIN, i128::MAX, 98];
const I64S: [i64; 5] = [0, -1, 3, i64::MIN, i64::MAX];
const LENS: [usize; 3] = [0, 1, 9];
const COEFFS: [&[i64]; 7] = [
    &[],
    &[0],
    &[1],
    &[-2, 0, 1],
    &[i64::MIN, 1],
    &[i64::MAX, -1, 0, i64::MAX],
    &[1; 40],
];

/// Runs the call; a panic gives the name of the function and the inputs.
fn run<R: Debug, E: Debug>(name: &str, a: &[String], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Calls with the product of the candidates of each argument (the first candidate is a good one).
macro_rules! edge {
    ($name:literal; [$($done:ident),*]; $call:expr;) => {
        run($name, &[$(format!("{:?}", $done)),*], || $call)
    };
    ($name:literal; [$($done:ident),*]; $call:expr; $a:ident in $l:expr $(, $ra:ident in $rl:expr)*) => {
        for $a in $l {
            edge!($name; [$($done,)* $a]; $call; $($ra in $rl),*)
        }
    };
}

/// Extreme and ordinary `Padic` values of the primes 7 and 5.
fn padics() -> Vec<Padic> {
    let mut all = Vec::new();
    for p in [7_u64, 5] {
        all.extend([
            Padic::zero(p, 0),
            Padic::zero(p, -MAX_VALUATION),
            Padic::zero(p, MAX_VALUATION),
            Padic::zero(p, i32::MAX),
            Padic::new(p, MAX_VALUATION, 1, 1),
            Padic::new(p, -MAX_VALUATION, p - 1, 1),
            Padic::new(p, 0, 1, 1),
            from_rational(p, -1, 1, 3),
            from_rational(p, 3, p.into(), 5),
            from_rational(p, i128::MAX, 3, 20),
            from_integer(p, i128::MIN, 2),
            from_integer(p, 1 + i128::from(p), 4),
        ]);
    }
    all.into_iter().filter_map(Result::ok).collect()
}

/// Slices of `Padic` values: empty, short, long, and with two primes.
fn padic_lists() -> Vec<Vec<Padic>> {
    let all = padics();
    let n = all.len();
    vec![
        vec![],
        all.iter().take(1).copied().collect(),
        all.iter().take(4).copied().collect(),
        all.iter().skip(4).take(4).copied().collect(),
        all.iter().skip(n - 3).copied().collect(),
        all.iter().take(n.min(30)).copied().collect(),
    ]
}

#[test]
fn valuation_functions() {
    edge!("valuation"; []; valuation(p, n); p in PRIMES, n in I128S);
    edge!("rational_valuation"; []; rational_valuation(p, n, d); p in PRIMES, n in I128S, d in I128S);
    edge!("factorial_valuation"; []; factorial_valuation(p, n); p in PRIMES, n in U64S);
    edge!("binomial_valuation"; []; binomial_valuation(p, n, k); p in PRIMES, n in U64S, k in U64S);
    edge!("padic_abs"; []; padic_abs(p, n, d); p in PRIMES, n in I128S, d in I128S);
}

#[test]
fn construction_and_conversion() {
    edge!("Padic::new"; []; Padic::new(p, v, u, r); p in PRIMES, v in VALS, u in U64S, r in PRECS);
    edge!("Padic::zero"; []; Padic::zero(p, v); p in PRIMES, v in VALS);
    edge!("absolute_precision"; []; Ok::<_, Error>(x.absolute_precision()); x in padics());
    edge!("from_integer"; []; from_integer(p, n, r); p in PRIMES, n in I128S, r in PRECS);
    edge!("from_rational"; []; from_rational(p, n, d, r); p in PRIMES, n in I128S, d in I128S, r in PRECS);
}

#[test]
fn arithmetic_functions() {
    edge!("add"; []; add(&a, &b); a in padics(), b in padics());
    edge!("sub"; []; sub(&a, &b); a in padics(), b in padics());
    edge!("mul"; []; mul(&a, &b); a in padics(), b in padics());
    edge!("div"; []; div(&a, &b); a in padics(), b in padics());
    edge!("neg"; []; Ok::<_, Error>(neg(&a)); a in padics());
    edge!("inverse"; []; inverse(&a); a in padics());
    edge!("pow"; []; pow(&a, e); a in padics(), e in I64S);
}

#[test]
fn expansion_functions() {
    edge!("digits"; []; { let mut out = vec![0; n]; digits(&x, &mut out) }; x in padics(), n in LENS);
    edge!("from_digits"; []; from_digits(p, v, &d); p in PRIMES, v in VALS, d in [vec![], vec![0], vec![1, 2], vec![u64::MAX], vec![3; 70]]);
    edge!("to_rational"; []; to_rational(&x); x in padics());
    edge!("mahler_coefficients"; []; { let mut out = vec![Padic::zero(7, 0).unwrap(); n]; mahler_coefficients(&v, &mut out) }; v in padic_lists(), n in LENS);
    edge!("mahler_values"; []; { let mut out = vec![Padic::zero(7, 0).unwrap(); n]; mahler_values(&v, &mut out) }; v in padic_lists(), n in LENS);
}

#[test]
fn gamma_functions() {
    edge!("morita_gamma"; []; morita_gamma(&x); x in padics());
    edge!("factorial_unit"; []; factorial_unit(p, n, r); p in PRIMES, n in SMALL, r in PRECS);
    edge!("factorial_padic"; []; factorial_padic(p, n, r); p in PRIMES, n in SMALL, r in PRECS);
    edge!("binomial_padic"; []; binomial_padic(p, n, k, r); p in PRIMES, n in SMALL, k in SMALL, r in PRECS);
}

#[test]
fn hensel_functions() {
    edge!("roots_mod_p"; []; { let mut out = vec![0; n]; roots_mod_p(p, c, &mut out) }; p in PRIMES, c in COEFFS, n in LENS);
    edge!("hensel_lift"; []; hensel_lift(p, c, a, r); p in PRIMES, c in COEFFS, a in U64S, r in PRECS);
    edge!("hensel_lift_general"; []; hensel_lift_general(p, c, a, k, r); p in PRIMES, c in COEFFS, a in U64S, k in PRECS, r in PRECS);
}

#[test]
fn hensel_root_functions() {
    edge!("simple_roots"; []; { let mut out = vec![Padic::zero(7, 0).unwrap(); n]; simple_roots(p, c, r, &mut out) }; p in PRIMES, c in COEFFS, r in PRECS, n in LENS);
    edge!("newton_polygon"; []; { let mut out = vec![(0, 0); n]; newton_polygon(p, c, &mut out) }; p in PRIMES, c in COEFFS, n in LENS);
    edge!("root_valuations"; []; { let mut out = vec![(0, 0, 0); n]; root_valuations(p, c, &mut out) }; p in PRIMES, c in COEFFS, n in LENS);
    edge!("roots_in_zp"; []; { let mut out = vec![Padic::zero(7, 0).unwrap(); n]; roots_in_zp(p, c, r, &mut out) }; p in PRIMES, c in COEFFS, r in PRECS, n in LENS);
}

#[test]
fn logexp_functions() {
    edge!("log"; []; log(&x); x in padics());
    edge!("exp"; []; exp(&x); x in padics());
    edge!("principal_unit"; []; principal_unit(&x); x in padics());
    edge!("unit_power"; []; unit_power(&x, &a); x in padics(), a in padics());
    edge!("principal_root"; []; principal_root(&x, n); x in padics(), n in U64S);
    edge!("nth_root_count"; []; nth_root_count(p, n); p in PRIMES, n in U64S);
    edge!("is_nth_power"; []; is_nth_power(&x, n); x in padics(), n in U64S);
    edge!("nth_root"; []; nth_root(&x, n); x in padics(), n in U64S);
}

#[test]
fn root_and_form_functions() {
    edge!("sqrt"; []; sqrt(&x); x in padics());
    edge!("is_square"; []; is_square(&x); x in padics());
    edge!("teichmuller"; []; teichmuller(p, a, r); p in PRIMES, a in U64S, r in PRECS);
    edge!("hilbert_symbol"; []; hilbert_symbol(&a, &b); a in padics(), b in padics());
    edge!("square_class"; []; square_class(&x); x in padics());
    edge!("form_discriminant"; []; form_discriminant(&d); d in padic_lists());
    edge!("hasse_invariant"; []; hasse_invariant(&d); d in padic_lists());
    edge!("is_isotropic"; []; is_isotropic(&d); d in padic_lists());
}

#[test]
fn empty_and_short_lists_are_errors_or_values() {
    let x = Padic::zero(7, 0).unwrap();
    run("digits", &[], || digits(&x, &mut []));
    run("mahler_values", &[], || mahler_values(&[], &mut []));
    run("mahler_coefficients", &[], || {
        mahler_coefficients(&[x, x], &mut [x])
    });
    run("form_discriminant", &[], || form_discriminant(&[]));
    run("roots_mod_p", &[], || roots_mod_p(7, &[], &mut []));
    run("newton_polygon", &[], || newton_polygon(7, &[1], &mut []));
}
