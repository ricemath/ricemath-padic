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
use ricemath_padic::{expansion, gamma, hensel, logexp, roots};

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
        other => call_more(other, p, a),
    }
}

/// The later families of `call`.
fn call_more(name: &str, p: u64, a: &[String]) -> Out {
    let x = |i: usize| padic(p, &a[i]);
    match name {
        "digits" => {
            let mut out = vec![0; usize::try_from(uint(&a[1])).unwrap()];
            expansion::digits(&x(0), &mut out)
                .map(|n| out[..n].iter().map(ToString::to_string).collect())
        }
        "from_digits" => {
            let ds: Vec<u64> = a[1..].iter().map(|d| uint(d)).collect();
            let v = i32::try_from(int(&a[0])).expect("valuation");
            expansion::from_digits(p, v, &ds).map(show)
        }
        "to_rational" => expansion::to_rational(&x(0)).map(pair),
        "roots_in_zp" => {
            let mut out = vec![Padic::zero(p, 0)?; usize::try_from(uint(&a[2])).unwrap()];
            hensel::roots_in_zp(p, &integer_list(&a[0]), small(&a[1]), &mut out).map(|n| {
                out[..n]
                    .iter()
                    .map(|r| (r.unit() * p.pow(u32::try_from(r.valuation()).unwrap())).to_string())
                    .collect()
            })
        }
        "newton_polygon" => {
            let mut out = vec![(0, 0); usize::try_from(uint(&a[1])).unwrap()];
            hensel::newton_polygon(p, &integer_list(&a[0]), &mut out)
                .map(|n| out[..n].iter().map(|(i, v)| format!("{i}:{v}")).collect())
        }
        "hilbert_symbol" => roots::hilbert_symbol(&x(0), &x(1)).map(one),
        "unit_power" => logexp::unit_power(&x(0), &x(1)).map(show),
        "factorial_unit" => gamma::factorial_unit(p, uint(&a[0]), small(&a[1])).map(show),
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
        assert_eq!(
            got,
            call(f[0], uint(f[2]), &fields(f[3])),
            "nondeterministic: {l}"
        );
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

/// Given invalid collection boundaries, each API reports its documented argument.
#[test]
fn collection_edges_and_error_display() {
    let x = padic(2, "0:1:3");
    let mut out = [x; 64];
    for n in [0, 65] {
        let values = vec![x; n];
        assert!(expansion::mahler_coefficients(&values, &mut out).is_err());
        assert!(expansion::mahler_values(&values, &mut out).is_err());
    }
    assert_eq!(expansion::mahler_coefficients(&[x], &mut out), Ok(1));
    assert_eq!(expansion::mahler_values(&[x; 64], &mut out), Ok(64));
    assert!(expansion::mahler_values(&[x; 2], &mut out[..1]).is_err());
    for n in [0, 9] {
        assert!(roots::is_isotropic(&vec![x; n]).is_err());
    }
    for n in [1, 2, 3, 4, 5, 8] {
        assert!(roots::is_isotropic(&vec![x; n]).is_ok());
    }
    let low = padic(2, "0:1:2");
    assert!(roots::hilbert_symbol(&low, &x).is_err());
    assert!(roots::square_class(&low).is_err());
    assert!(roots::form_discriminant(&[low]).is_err());
    assert!(roots::hasse_invariant(&[low]).is_err());
    assert!(roots::is_isotropic(&[low]).is_err());
}

/// Both documented public error variants have informative display strings.
#[test]
fn public_error_display() {
    let invalid = valuation(4, 1).unwrap_err();
    let missing = inverse(&Padic::zero(2, 0).unwrap()).unwrap_err();
    assert!(matches!(invalid, Error::InvalidInput { name: "p", .. }));
    assert!(matches!(missing, Error::NoValue { .. }));
    assert!(invalid.to_string().contains('p'));
    assert_ne!(missing.to_string(), "");
}

/// Proof of the inaccurate root export claim; module paths remain available.
#[test]
fn root_export_claim() {
    let source = include_str!("../src/lib.rs");
    let exports = source.split("// Root-level re-exports").nth(1).unwrap();
    assert!(exports.contains("mahler_coefficients"));
}

/// Proof that the release plan still calls implemented functions later work.
#[test]
fn plan_scope_claim() {
    assert!(!include_str!("../PLAN.md").contains("Newton polygons, the Mahler"));
}

/// Proof that two spec citations have no provenance inventory entries.
#[test]
fn citation_inventory_claim() {
    let inventory = include_str!("../PROVENANCE.md");
    for name in ["Mahler", "Granville"] {
        assert!(inventory.contains(name), "missing citation source: {name}");
    }
}

/// Coverage proof: these APIs still have fixture replay but no fresh SVERIF draw.
#[test]
fn complete_fresh_function_coverage() {
    for name in [
        "digits",
        "from_digits",
        "to_rational",
        "roots_in_zp",
        "newton_polygon",
        "hilbert_symbol",
        "unit_power",
        "factorial_unit",
    ] {
        let (n, bad) = replay_fresh(&|f| f == name);
        assert!(n >= 8, "missing fresh coverage for {name}: {n}");
        assert!(bad.is_empty(), "{name}: {}", bad.join("\n"));
    }
}

/// D4.4 states exp's absolute precision rule: the absolute precision does not grow.
#[test]
fn literal_relative_precision_claim() {
    let x = Padic::new(5, 1, 1, 2).unwrap();
    let y = exp(&x).unwrap();
    let absolute = |v: &Padic| i64::from(v.valuation()) + i64::from(v.precision());
    assert!(absolute(&y) <= absolute(&x));
}

/// F1's original proof: the C fixture dispatcher does not cover the added Mahler API.
#[test]
fn c_replay_function_coverage() {
    assert!(include_str!("../capi/tests/replay.rs").contains("rm_padic_mahler_coefficients"));
}

/// F8 proof: PLAN.md still defers square classes and non-simple roots, which are implemented.
#[test]
#[ignore = "F8 open: PLAN.md defers roots::square_class and roots_in_zp/hensel_lift_general"]
fn plan_later_list_claim() {
    let plan = include_str!("../PLAN.md");
    assert!(!plan.contains("Square classes, p-adic factoring"));
    assert!(!plan.contains("roots that are not simple"));
}

/// F6 fix (D5.10, D5.12): Go cgo replays every file of tests/data and the fresh draw.
#[test]
fn go_cgo_data_replay_claim() {
    let go = include_str!("../go/cgo/padiccgo_test.go");
    assert!(go.contains("func TestDataReplay(t *testing.T)"));
    assert!(go.contains("os.ReadDir(\"../../tests/data\")"));
    assert!(go.contains("func TestFreshPointsReplay(t *testing.T)"));
    assert!(go.contains("\"../../tests/sverif/generated/fresh_points.tsv\""));
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data");
    for entry in std::fs::read_dir(dir).expect("tests/data") {
        let name = entry
            .expect("entry")
            .file_name()
            .into_string()
            .expect("name");
        if name.ends_with(".tsv") {
            assert!(
                go.contains(&format!("\"{name}\":")),
                "no Go cgo layout for {name}"
            );
        }
    }
}

/// F6 proof (D7.8): the mutation report says the full run did not finish.
#[test]
#[ignore = "F6 open: the full 367-mutant run of 2-hensel-modular did not finish"]
fn full_mutation_run_claim() {
    assert!(!include_str!("../docs/mutants/2-hensel-modular.md").contains("did not finish"));
}

/// Given the completed audit, every D1-D7 statement has evidence and a decision.
#[test]
fn report_accounts_for_every_statement() {
    let report = include_str!("../docs/sverif/report.md");
    let mut count = 0;
    for (section, length) in [(1, 18), (2, 22), (3, 24), (4, 20), (5, 13), (6, 9), (7, 10)] {
        for statement in 1..=length {
            let prefix = format!("| D{section}.{statement} | ");
            let rows: Vec<_> = report
                .lines()
                .filter(|line| line.starts_with(&prefix))
                .collect();
            assert_eq!(rows.len(), 1, "missing or repeated {prefix}");
            let fields: Vec<_> = rows[0].split('|').map(str::trim).collect();
            assert!(["yes", "no"].contains(&fields[2]), "unfinished {prefix}");
            assert!(!fields[3].is_empty(), "no evidence for {prefix}");
            count += 1;
        }
    }
    assert_eq!(count, 116);
}
