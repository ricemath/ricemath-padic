//! SVERIF checks: fresh oracle points and the dod.md statements that had no test yet.

#[cfg(test)]
mod common;

use common::{error_ok, fields, int, one, padic, pair, show, uint};
use ricemath_padic::arith::{add, div, inverse, mul, neg, pow, sub};
use ricemath_padic::convert::{from_integer, from_rational};
use ricemath_padic::gamma::morita_gamma;
use ricemath_padic::logexp::{exp, log};
use ricemath_padic::roots::{is_square, sqrt, teichmuller};
use ricemath_padic::valuation::{
    binomial_valuation, factorial_valuation, padic_abs, rational_valuation, valuation,
};
use ricemath_padic::{Error, Padic};
use ricemath_padic::{expansion, hensel, logexp, roots};

fn small(field: &str) -> u32 {
    u32::try_from(uint(field)).expect("precision")
}

type Out = Result<Vec<String>, Error>;

fn integer_list(text: &str) -> Vec<i64> {
    if text == "-" {
        return Vec::new();
    }
    text.split(',')
        .map(|x| x.parse().expect("coefficient"))
        .collect()
}

fn value_list(p: u64, text: &str) -> Vec<Padic> {
    if text == "-" {
        return Vec::new();
    }
    text.split(',').map(|x| padic(p, x)).collect()
}

fn show_values(xs: &[Padic]) -> Vec<String> {
    xs.iter().flat_map(|x| show(*x)).collect()
}

fn call(name: &str, p: u64, a: &[String]) -> Out {
    let x = |i: usize| padic(p, &a[i]);
    match name {
        "valuation" => valuation(p, int(&a[0])).map(one),
        "rational_valuation" => rational_valuation(p, int(&a[0]), int(&a[1])).map(one),
        "factorial_valuation" => factorial_valuation(p, uint(&a[0])).map(one),
        "binomial_valuation" => binomial_valuation(p, uint(&a[0]), uint(&a[1])).map(one),
        "padic_abs" => padic_abs(p, int(&a[0]), int(&a[1])).map(pair),
        "from_integer" => from_integer(p, int(&a[0]), small(&a[1])).map(show),
        "from_rational" => from_rational(p, int(&a[0]), int(&a[1]), small(&a[2])).map(show),
        "add" => add(&x(0), &x(1)).map(show),
        "sub" => sub(&x(0), &x(1)).map(show),
        "mul" => mul(&x(0), &x(1)).map(show),
        "div" => div(&x(0), &x(1)).map(show),
        "neg" => Ok(show(neg(&x(0)))),
        "inverse" => inverse(&x(0)).map(show),
        "pow" => pow(&x(0), i64::try_from(int(&a[1])).expect("exponent")).map(show),
        "sqrt" => sqrt(&x(0)).map(show),
        "is_square" => is_square(&x(0)).map(one),
        "log" => log(&x(0)).map(show),
        "exp" => exp(&x(0)).map(show),
        "morita_gamma" => morita_gamma(&x(0)).map(show),
        "teichmuller" => teichmuller(p, uint(&a[0]), small(&a[1])).map(show),
        "roots_mod_p" => {
            let mut out = vec![0; usize::try_from(uint(&a[1])).unwrap()];
            hensel::roots_mod_p(p, &integer_list(&a[0]), &mut out)
                .map(|n| out[..n].iter().map(ToString::to_string).collect())
        }
        "hensel_lift" => {
            hensel::hensel_lift(p, &integer_list(&a[0]), uint(&a[1]), small(&a[2])).map(show)
        }
        "hensel_lift_general" => hensel::hensel_lift_general(
            p,
            &integer_list(&a[0]),
            uint(&a[1]),
            small(&a[2]),
            small(&a[3]),
        )
        .map(show),
        "simple_roots" => {
            let mut out = vec![Padic::zero(p, 0)?; usize::try_from(uint(&a[2])).unwrap()];
            hensel::simple_roots(p, &integer_list(&a[0]), small(&a[1]), &mut out)
                .map(|n| show_values(&out[..n]))
        }
        "mahler_coefficients" | "mahler_values" => {
            let mut out = vec![Padic::zero(p, 0)?; usize::try_from(uint(&a[1])).unwrap()];
            let f = if name == "mahler_coefficients" {
                expansion::mahler_coefficients
            } else {
                expansion::mahler_values
            };
            f(&value_list(p, &a[0]), &mut out).map(|n| show_values(&out[..n]))
        }
        "nth_root" => logexp::nth_root(&x(0), uint(&a[1])).map(show),
        "is_nth_power" => logexp::is_nth_power(&x(0), uint(&a[1])).map(one),
        "nth_root_count" => logexp::nth_root_count(p, uint(&a[0])).map(one),
        "form_discriminant" => roots::form_discriminant(&value_list(p, &a[0])).map(one),
        "hasse_invariant" => roots::hasse_invariant(&value_list(p, &a[0])).map(one),
        "is_isotropic" => roots::is_isotropic(&value_list(p, &a[0])).map(one),
        other => panic!("unknown function {other}"),
    }
}

/// Replays the fresh points of the functions chosen by `keep`; returns the failures.
fn replay_fresh(keep: &dyn Fn(&str) -> bool) -> (usize, Vec<String>) {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = std::fs::read_to_string(path).expect("fresh_points.tsv");
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert!(lines.next().is_some_and(|h| h.starts_with("function\t")));
    let (mut n, mut bad) = (0, Vec::new());
    for l in lines {
        let f: Vec<&str> = l.split('\t').collect();
        assert_eq!(f.len(), 7, "bad row {l:?}");
        if !keep(f[0]) {
            continue;
        }
        n += 1;
        let got = call(f[0], uint(f[2]), &fields(f[3]));
        if f[4] != "-" {
            if !error_ok(f[4], &got) {
                bad.push(format!(
                    "{} p={} {}: want {}, got {got:?}",
                    f[0], f[2], f[3], f[4]
                ));
            }
        } else if got.as_ref().ok() != Some(&fields(f[5])) {
            bad.push(format!(
                "{} p={} {}: oracle {}, got {got:?}",
                f[0], f[2], f[3], f[5]
            ));
        }
    }
    (n, bad)
}

#[test]
fn fresh_points_header_and_no_fixture_row() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    ))
    .expect("fresh_points.tsv");
    assert!(text.starts_with("# generator: tools/sverif/fresh_points.py "));
    assert!(text.lines().next().unwrap().contains(" mpmath "));
    let fx = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/exact.tsv"
    ))
    .expect("exact.tsv");
    let key = |l: &str| {
        let f: Vec<&str> = l.split('\t').collect();
        (f[0].to_string(), f[2].to_string(), f[3].to_string())
    };
    let old: std::collections::HashSet<_> = fx
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(key)
        .collect();
    for l in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        assert!(!old.contains(&key(l)), "fixture row repeated: {l}");
    }
}

#[test]
fn fresh_valuation_and_convert() {
    let names = [
        "valuation",
        "rational_valuation",
        "factorial_valuation",
        "binomial_valuation",
        "padic_abs",
        "from_integer",
        "from_rational",
    ];
    let (n, bad) = replay_fresh(&|f| names.contains(&f));
    assert!(n > 150);
    assert!(
        bad.is_empty(),
        "{} failures:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

#[test]
fn fresh_arith() {
    let names = ["add", "sub", "mul", "div", "neg", "inverse", "pow"];
    let (n, bad) = replay_fresh(&|f| names.contains(&f));
    assert!(n > 150);
    assert!(
        bad.is_empty(),
        "{} failures:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

#[test]
fn fresh_roots_logexp_gamma() {
    let names = [
        "sqrt",
        "is_square",
        "log",
        "exp",
        "morita_gamma",
        "teichmuller",
    ];
    let (n, bad) = replay_fresh(&|f| names.contains(&f));
    assert!(n > 100);
    assert!(
        bad.is_empty(),
        "{} failures:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

/// D1.3: `neg` cannot fail; the other arithmetic functions refuse values of two primes.
#[test]
fn arith_prime_mismatch_is_an_error() {
    let a = padic(3, "0:1:2");
    let b = padic(5, "0:1:2");
    assert!(add(&a, &b).is_err() && mul(&a, &b).is_err() && div(&a, &b).is_err());
    assert_eq!(neg(&neg(&a)), a);
}

/// Special values: the zero has no inverse and no valuation.
#[test]
fn special_values() {
    assert!(matches!(valuation(7, 0), Err(Error::NoValue { .. })));
    assert!(inverse(&padic(7, "3:0:0")).is_err());
    assert!(matches!(valuation(4, 5), Err(Error::InvalidInput { .. })));
}

/// Given newly drawn families, replay each named API, including successful rows.
#[test]
fn fresh_extended_families() {
    for name in [
        "roots_mod_p",
        "hensel_lift",
        "simple_roots",
        "hensel_lift_general",
        "mahler_coefficients",
        "mahler_values",
        "nth_root",
        "is_nth_power",
        "nth_root_count",
        "form_discriminant",
        "hasse_invariant",
        "is_isotropic",
    ] {
        let (n, bad) = replay_fresh(&|f| f == name);
        assert!(n >= 8, "missing fresh coverage for {name}: {n}");
        assert!(bad.is_empty(), "{name}: {}", bad.join("\n"));
    }
}
