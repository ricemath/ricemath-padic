//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a value is the same text on each computer. The gate runs this test on each processor of its
//! steps, so the file also proves the same results on both. After a wanted change run it with `WRITE_PINS=1`.

use core::fmt::Debug;
use ricemath_padic::*;
use std::collections::BTreeMap;

// not here: int128_from_i64: C header helper for a 128-bit integer, not a function of the crate
// not here: int128_from_u64: C header helper for a 128-bit integer, not a function of the crate
// not here: error_kind: C header function that reads an error code, not a function of the crate
// not here: error_kind_name: C header function that gives the text of an error code
// not here: version: gives a text; `VERSION` is checked in src/lib.rs
// not here: prime: accessor that returns a stored field; it is in the calls of `Padic::new`
// not here: unit: accessor that returns a stored field; it is in the calls of `Padic::new`
// not here: precision: accessor that returns a stored field; it is in the calls of `Padic::new`
// not here: is_zero: accessor that returns a stored flag; it is in the calls of `Padic::zero`

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Runs a call that fills `out`, and returns both.
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}

/// A value from a fraction.
fn q(p: u64, num: i128, den: i128, prec: u32) -> Padic {
    from_rational(p, num, den, prec).unwrap()
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

fn valuation_calls() -> Vec<(&'static str, String)> {
    pins! {
        valuation(7, 2_058);
        valuation(2, -96);
        rational_valuation(5, 250, -33);
        rational_valuation(3, 7, 54);
        factorial_valuation(7, 1_000);
        factorial_valuation(2, 123_456_789);
        binomial_valuation(5, 1_234, 567);
        binomial_valuation(3, 99_999, 4_321);
        padic_abs(7, 2_058, 45);
        padic_abs(2, -12, 35);
    }
    .to_vec()
}

fn arithmetic_calls() -> Vec<(&'static str, String)> {
    pins! {
        Padic::new(7, -1, 417, 4);
        Padic::zero(7, -3);
        Padic::zero(5, 2).map(|z| (z.prime(), z.valuation(), z.unit(), z.precision(), z.is_zero(), z.absolute_precision()));
        from_integer(7, -12_345, 6);
        from_rational(5, 22, -35, 9);
        from_rational(2, 355, 113, 30);
        add(&q(7, 3, 49, 8), &q(7, -11, 5, 8));
        sub(&q(5, 17, 125, 6), &q(5, 4, 7, 6));
        mul(&q(3, 13, 9, 10), &q(3, -22, 5, 10));
        div(&q(7, 100, 3, 7), &q(7, 22, 49, 7));
        neg(&q(11, 31, 77, 5));
        inverse(&q(13, 29, 11, 6));
        pow(&q(5, 12, 7, 8), 13);
        pow(&q(5, 12, 7, 8), -9);
    }
    .to_vec()
}

fn expansion_calls() -> Vec<(&'static str, String)> {
    pins! {
        with(&[0_u64; 8], |out| digits(&q(7, 1_234, 5, 8), out));
        from_digits(5, -2, &[3, 1, 4, 1, 2]);
        to_rational(&q(7, 22, 15, 12));
        to_rational(&q(3, -50, 7, 20));
        with(&[Padic::zero(5, 0).unwrap(); 4], |out| mahler_coefficients(&[q(5, 3, 1, 6), q(5, 14, 3, 6), q(5, 2, 7, 6), q(5, 9, 4, 6)], out));
        with(&[Padic::zero(5, 0).unwrap(); 4], |out| mahler_values(&[q(5, 3, 1, 6), q(5, 14, 3, 6), q(5, 2, 7, 6), q(5, 9, 4, 6)], out));
    }
    .to_vec()
}

fn gamma_calls() -> Vec<(&'static str, String)> {
    pins! {
        morita_gamma(&q(5, 1_234, 1, 6));
        morita_gamma(&q(7, 3, 5, 5));
        factorial_unit(7, 100, 5);
        factorial_unit(2, 77, 20);
        factorial_padic(5, 120, 6);
        factorial_padic(3, 31, 12);
        binomial_padic(7, 100, 37, 5);
        binomial_padic(2, 93, 40, 12);
    }
    .to_vec()
}

fn hensel_calls() -> Vec<(&'static str, String)> {
    pins! {
        with(&[0_u64; 7], |out| roots_mod_p(7, &[-2, 0, 1], out));
        with(&[0_u64; 11], |out| roots_mod_p(11, &[-3, 1, 0, 1], out));
        hensel_lift(7, &[-2, 0, 1], 3, 10);
        hensel_lift(5, &[-11, 0, 0, 1], 3, 8);
        hensel_lift_general(2, &[-17, 0, 1], 1, 3, 12);
        hensel_lift_general(3, &[-7, 0, 1], 1, 2, 9);
        with(&[Padic::zero(7, 0).unwrap(); 4], |out| simple_roots(7, &[-2, 0, 1], 6, out));
        with(&[(0_u32, 0_u32); 5], |out| newton_polygon(5, &[25, -30, 1, 0, 5], out));
        with(&[(0_i64, 0_u64, 0_u32); 5], |out| root_valuations(5, &[25, -30, 1, 0, 5], out));
        with(&[Padic::zero(5, 0).unwrap(); 5], |out| roots_in_zp(5, &[-6, 5, 1], 7, out));
    }
    .to_vec()
}

fn logexp_calls() -> Vec<(&'static str, String)> {
    pins! {
        log(&q(7, 1_072, 1, 8));
        exp(&q(7, 49 * 3, 1, 8));
        principal_unit(&q(5, 13, 1, 8));
        unit_power(&q(7, 8, 1, 7), &q(7, -1_235, 1, 7));
        principal_root(&q(5, 6, 1, 7), 3);
        nth_root_count(7, 6);
        nth_root_count(5, 10);
        is_nth_power(&q(7, 2, 1, 6), 3);
        nth_root(&q(7, 6, 1, 6), 2);
        nth_root(&q(11, 5_764, 1, 5), 3);
    }
    .to_vec()
}

fn roots_calls() -> Vec<(&'static str, String)> {
    pins! {
        sqrt(&q(7, 2, 1, 8));
        sqrt(&q(2, 17, 1, 20));
        is_square(&q(7, 3, 1, 5));
        is_square(&q(5, 44, 1, 5));
        teichmuller(7, 3, 9);
        teichmuller(13, 5, 6);
        hilbert_symbol(&q(7, 3, 1, 5), &q(7, 14, 1, 5));
        hilbert_symbol(&q(2, 5, 1, 5), &q(2, -7, 1, 5));
        square_class(&q(7, 98, 3, 6));
        square_class(&q(2, -23, 8, 8));
        form_discriminant(&[q(7, 2, 1, 5), q(7, 3, 1, 5), q(7, 14, 1, 5)]);
        hasse_invariant(&[q(7, 2, 1, 5), q(7, 3, 1, 5), q(7, 14, 1, 5)]);
        is_isotropic(&[q(7, 2, 1, 5), q(7, 3, 1, 5), q(7, 14, 1, 5)]);
        is_isotropic(&[q(5, 1, 1, 5), q(5, 1, 1, 5), q(5, 1, 1, 5), q(5, 1, 1, 5)]);
    }
    .to_vec()
}

fn calls() -> String {
    let all = [
        valuation_calls(),
        arithmetic_calls(),
        expansion_calls(),
        gamma_calls(),
        hensel_calls(),
        logexp_calls(),
        roots_calls(),
    ];
    let mut out = String::new();
    for (call, result) in all.concat() {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1)\t2\n", "f(1)\t2\ng(1)\t3\n"),
        [""; 0]
    );
    for new in ["f(1)\t3\n", ""] {
        assert!(changes("f(1)\t2\n", new)[0].starts_with("f(1): was 2"));
    }
}
