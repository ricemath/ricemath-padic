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

/// Read a fixture file as written by `tools/oracle/gen_fixtures.py`.
fn read_fixture(rel: &str) -> String {
    std::fs::read_to_string(format!("{}/{rel}", env!("CARGO_MANIFEST_DIR"))).expect(rel)
}

/// The fresh rows that repeat a fixture row. A fixture file with the header
/// `# density: K` (K > 1) adds grid points between the base rows, so a fresh
/// point drawn against the base fixtures can be on it; there a repeat is
/// accepted only when both files give the same error and oracle value.
fn repeated_fixture_rows(fresh: &str, fixtures: &str) -> Vec<String> {
    let dense = fixtures
        .lines()
        .take_while(|l| l.starts_with('#'))
        .any(|l| {
            l.strip_prefix("# density: ")
                .and_then(|k| k.trim().parse::<u32>().ok())
                .is_some_and(|k| k > 1)
        });
    let key = |l: &str| {
        let f: Vec<&str> = l.split('\t').collect();
        (f[0].to_string(), f[2].to_string(), f[3].to_string())
    };
    let value = |l: &str| {
        let f: Vec<&str> = l.split('\t').collect();
        (f[4].to_string(), f[5].to_string())
    };
    let old: std::collections::HashMap<_, _> = fixtures
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| (key(l), value(l)))
        .collect();
    fresh
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .filter(|l| old.get(&key(l)).is_some_and(|v| !dense || *v != value(l)))
        .map(|l| format!("fixture row repeated: {l}"))
        .collect()
}

#[test]
fn fresh_points_header_and_no_fixture_row() {
    let text = read_fixture("tests/sverif/generated/fresh_points.tsv");
    assert!(text.starts_with("# generator: tools/sverif/fresh_points.py "));
    assert!(text.lines().next().unwrap().contains(" mpmath "));
    let fx = read_fixture("tests/fixtures/exact.tsv");
    let bad = repeated_fixture_rows(&text, &fx);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Regression: the dense fixtures (every grid of tools/oracle/ times 10) hold
/// the input sqrt p = 2 at -3:1:3, which a fresh row repeated and so failed the
/// check above. That input is now the explicit fixture row `odd_v_dense`, and
/// the fresh points skip it.
#[test]
fn fresh_point_on_dense_fixture_row() {
    fn key(l: &str) -> (&str, Option<&str>, Option<&str>) {
        let f: Vec<&str> = l.split('\t').collect();
        (f[0], f.get(2).copied(), f.get(3).copied())
    }
    let text = read_fixture("tests/sverif/generated/fresh_points.tsv");
    let fx = read_fixture("tests/fixtures/exact.tsv");
    let explicit = fx
        .lines()
        .find(|l| key(l) == ("sqrt", Some("2"), Some("-3:1:3")))
        .expect("explicit fixture row sqrt p=2 -3:1:3");
    assert_eq!(explicit.split('\t').nth(1), Some("odd_v_dense"));
    assert!(text.lines().all(|l| key(l) != key(explicit)));
    let row = text
        .lines()
        .find(|l| l.starts_with("sqrt\t"))
        .expect("a fresh sqrt row");
    let (head, body): (Vec<&str>, Vec<&str>) = fx.lines().partition(|l| l.starts_with('#'));
    let build = |density: &str, extra: &str| {
        let mut out: Vec<String> = head.iter().map(|l| (*l).to_string()).collect();
        if !density.is_empty() {
            out.insert(2, density.to_string());
        }
        out.extend(body.iter().map(|l| (*l).to_string()));
        out.push(extra.to_string());
        out.join("\n")
    };
    // Dense fixture with the same values: accepted.
    assert_eq!(
        repeated_fixture_rows(&text, &build("# density: 10", row)).len(),
        0
    );
    // Base density: any repeat fails.
    assert_eq!(repeated_fixture_rows(&text, &build("", row)).len(), 1);
    // Dense fixture with another value: fails.
    let mut f: Vec<&str> = row.split('\t').collect();
    f[4] = "-";
    let other = f.join("\t");
    assert_eq!(
        repeated_fixture_rows(&text, &build("# density: 10", &other)).len(),
        1
    );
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
    // PROVENANCE.md is joined from PROVENANCE.d/: a fresh clone has no such file.
    let shown = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", "PROVENANCE.md"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs tools/parts.py");
    assert!(shown.status.success(), "tools/parts.py --show failed");
    let inventory = String::from_utf8_lossy(&shown.stdout);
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

/// F8 proof: PLAN.md does not defer square classes or non-simple roots, which are implemented,
/// and still defers factoring over `Z_p` and extensions of `Q_p`.
#[test]
fn plan_later_list_claim() {
    let plan = include_str!("../PLAN.md");
    assert!(!plan.contains("Square classes, p-adic factoring"));
    assert!(!plan.contains("roots that are not simple"));
    assert!(plan.contains("p-adic factoring of polynomials and extensions of `Q_p` are later"));
    assert!(plan.contains("factoring over `Z_p`, unramified and ramified extensions"));
}

/// F6 fix (D5.10, D5.12): Go cgo replays every file of tests/data and the fresh draw.
#[test]
fn go_cgo_data_replay_claim() {
    let go = include_str!("../go/cgo/padiccgo_test.go");
    assert!(go.contains("func TestDataReplay(t *testing.T)"));
    assert!(go.contains("fs.ReadDir(repoDir(t, \"tests/data\"), \".\")"));
    assert!(go.contains("func TestFreshPointsReplay(t *testing.T)"));
    assert!(go.contains("repoDir(t, \"tests/sverif/generated\"), \"fresh_points.tsv\""));
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data");
    for entry in std::fs::read_dir(dir).expect("tests/data") {
        let name = entry
            .expect("entry")
            .file_name()
            .into_string()
            .expect("name");
        if std::path::Path::new(&name)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("tsv"))
        {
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

/// F6 proof (D5.12): the C, WASM, Python and pure Go surfaces do not replay the fresh draw.
#[test]
#[ignore = "F6 open (D5.12): only Rust and Go cgo replay fresh_points.tsv"]
fn fresh_draw_every_surface_claim() {
    let root = env!("CARGO_MANIFEST_DIR");
    for file in [
        "capi/tests/replay.rs",
        "wasm/tests/replay.mjs",
        "python/tests/test_replay.py",
        "go/replay_test.go",
    ] {
        let text = std::fs::read_to_string(format!("{root}/{file}")).expect("surface test");
        assert!(
            text.contains("fresh_points.tsv"),
            "{file} does not replay the fresh draw"
        );
    }
}

/// F6 proof (D1.12): no approved upstream API inventory exists to compare the API with.
#[test]
#[ignore = "F6 open (D1.12): no upstream API inventory in docs/sverif/upstream.md"]
fn upstream_inventory_claim() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/sverif/upstream.md");
    assert!(std::fs::read_to_string(path).is_ok_and(|t| t.contains("Overlap")));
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

/// True when `r` is the `InvalidInput` error of the argument `name`.
fn invalid_named<T>(r: &Result<T, Error>, name: &str) -> bool {
    matches!(r, Err(Error::InvalidInput { name: n, .. }) if *n == name)
}

/// 1 when the call returned a value, 0 when it returned its error (it did not panic).
fn returned<T>(r: &Result<T, Error>) -> usize {
    usize::from(r.is_ok())
}

/// The largest `r` with `p^r <= limit`, computed by repeated products.
fn max_prec(p: u64, limit: u64) -> u32 {
    let (mut r, mut m) = (0_u32, 1_u64);
    while let Some(next) = m.checked_mul(p).filter(|&n| n <= limit) {
        m = next;
        r += 1;
    }
    r
}

/// The precision limit of most APIs (`p^prec <= 2^62`) and of the gamma APIs (`2^20`).
const WIDE: u64 = 1 << 62;
const NARROW: u64 = 1 << 20;

/// Every public API with a `prec` argument, called with precision `r` at prime `p`: the
/// name, the relative precision of the result or the error, and the modulus limit.
fn prec_apis(p: u64, r: u32) -> Vec<(&'static str, Result<u32, Error>, u64)> {
    let lin = [-1_i64, 1];
    let mut out = [Padic::zero(p, 0).expect("zero"); 2];
    let simple = hensel::simple_roots(p, &lin, r, &mut out).map(|n| {
        assert_eq!(n, 1);
        out[0].precision()
    });
    let in_zp = hensel::roots_in_zp(p, &lin, r, &mut out).map(|n| {
        assert_eq!(n, 1);
        out[0].precision()
    });
    let pr = |x: Padic| x.precision();
    vec![
        ("Padic::new", Padic::new(p, 0, 1, r).map(pr), WIDE),
        ("from_integer", from_integer(p, 1, r).map(pr), WIDE),
        ("from_rational", from_rational(p, 1, 3, r).map(pr), WIDE),
        ("teichmuller", teichmuller(p, 1, r).map(pr), WIDE),
        (
            "hensel_lift",
            hensel::hensel_lift(p, &lin, 1, r).map(pr),
            WIDE,
        ),
        (
            "hensel_lift_general",
            hensel::hensel_lift_general(p, &lin, 1, 1, r).map(pr),
            WIDE,
        ),
        ("simple_roots", simple, WIDE),
        ("roots_in_zp", in_zp, WIDE),
        (
            "factorial_unit",
            gamma::factorial_unit(p, 5, r).map(pr),
            NARROW,
        ),
        (
            "factorial_padic",
            gamma::factorial_padic(p, 5, r).map(pr),
            NARROW,
        ),
        (
            "binomial_padic",
            gamma::binomial_padic(p, 5, 2, r).map(pr),
            NARROW,
        ),
    ]
}

/// F6 (D3.1): each API with a `prec` argument refuses 0, one past its maximum and
/// `u32::MAX` with the error named `prec`, and keeps precisions 1 and the maximum exactly.
#[test]
fn precision_matrix() {
    for p in [2_u64, 7, 1021] {
        for r in [0_u32, 1, u32::MAX] {
            for (name, got, limit) in prec_apis(p, r) {
                if r >= 1 && r <= max_prec(p, limit) {
                    assert_eq!(got, Ok(r), "{name} p={p} prec={r}");
                } else {
                    assert!(
                        invalid_named(&got, "prec"),
                        "{name} p={p} prec={r}: {got:?}"
                    );
                }
            }
        }
        for limit in [WIDE, NARROW] {
            let top = max_prec(p, limit);
            for (name, got, _) in prec_apis(p, top).into_iter().filter(|e| e.2 == limit) {
                assert_eq!(got, Ok(top), "{name} p={p} maximum prec={top}");
            }
            for (name, got, _) in prec_apis(p, top + 1).into_iter().filter(|e| e.2 == limit) {
                assert!(
                    invalid_named(&got, "prec"),
                    "{name} p={p} prec={}: {got:?}",
                    top + 1
                );
            }
        }
    }
}

/// Every public API with a `p` argument, called at `p` with otherwise valid arguments
/// (`bad` false) or with a second invalid argument as well (`bad` true).
fn p_apis(p: u64, bad: bool) -> Vec<(&'static str, Result<(), Error>)> {
    let prec = if bad { 0 } else { 2 };
    let coeffs: &[i64] = if bad { &[] } else { &[-1, 1] };
    let one_digit: &[u64] = if bad { &[] } else { &[1] };
    let den = i128::from(!bad);
    let k = if bad { 9 } else { 1 };
    let mut u = [0_u64; 4];
    let mut v = [Padic::zero(2, 0).expect("zero"); 4];
    let mut w = [(0_u32, 0_u32); 4];
    let mut t = [(0_i64, 0_u64, 0_u32); 4];
    let d = |r: Result<(), Error>| r;
    vec![
        ("valuation", valuation(p, if bad { 0 } else { 5 }).map(drop)),
        (
            "rational_valuation",
            rational_valuation(p, 1, den).map(drop),
        ),
        ("factorial_valuation", factorial_valuation(p, 5).map(drop)),
        ("binomial_valuation", binomial_valuation(p, 5, k).map(drop)),
        ("padic_abs", padic_abs(p, 1, den).map(drop)),
        ("from_integer", from_integer(p, 1, prec).map(drop)),
        ("from_rational", from_rational(p, 1, den, prec).map(drop)),
        ("Padic::new", Padic::new(p, 0, 1, prec).map(drop)),
        (
            "Padic::zero",
            Padic::zero(p, if bad { i32::MAX } else { 0 }).map(drop),
        ),
        (
            "from_digits",
            expansion::from_digits(p, 0, one_digit).map(drop),
        ),
        (
            "factorial_unit",
            gamma::factorial_unit(p, 5, prec).map(drop),
        ),
        (
            "factorial_padic",
            gamma::factorial_padic(p, 5, prec).map(drop),
        ),
        (
            "binomial_padic",
            gamma::binomial_padic(p, 5, k, prec).map(drop),
        ),
        (
            "roots_mod_p",
            hensel::roots_mod_p(p, coeffs, &mut u).map(drop),
        ),
        (
            "hensel_lift",
            hensel::hensel_lift(p, coeffs, 1, prec).map(drop),
        ),
        (
            "hensel_lift_general",
            d(hensel::hensel_lift_general(p, coeffs, 1, 1, prec).map(drop)),
        ),
        (
            "simple_roots",
            hensel::simple_roots(p, coeffs, prec, &mut v).map(drop),
        ),
        (
            "newton_polygon",
            hensel::newton_polygon(p, coeffs, &mut w).map(drop),
        ),
        (
            "root_valuations",
            hensel::root_valuations(p, coeffs, &mut t).map(drop),
        ),
        (
            "roots_in_zp",
            hensel::roots_in_zp(p, coeffs, prec, &mut v).map(drop),
        ),
        (
            "nth_root_count",
            logexp::nth_root_count(p, u64::from(!bad) * 3).map(drop),
        ),
        (
            "teichmuller",
            teichmuller(p, if bad { u64::MAX } else { 1 }, prec).map(drop),
        ),
    ]
}

/// F6 (D3.2, D3.3): every p-taking API refuses the non-primes 0, 1, 4, 6 and 9 with the
/// error named `p`, also when a second argument is invalid too (`p` is checked first).
#[test]
fn composite_prime_matrix() {
    for bad in [false, true] {
        for p in [0_u64, 1, 4, 6, 9] {
            for (name, got) in p_apis(p, bad) {
                assert!(invalid_named(&got, "p"), "{name} p={p} bad={bad}: {got:?}");
            }
        }
    }
    // At a prime the same calls succeed, or fail for the second argument: not vacuous.
    for (name, got) in p_apis(5, false) {
        assert!(got.is_ok(), "{name} p=5: {got:?}");
    }
    // `factorial_valuation` has no second argument that can be invalid.
    for (name, got) in p_apis(5, true)
        .into_iter()
        .filter(|e| e.0 != "factorial_valuation")
    {
        assert!(
            got.is_err() && !invalid_named(&got, "p"),
            "{name} p=5 bad: {got:?}"
        );
    }
}

/// F6 (D3.5, D3.6): integer-taking APIs at the minimum, zero and the maximum of each
/// integer type (here i128): each returns a value or its spec error and does not panic.
#[test]
fn i128_extrema_matrix() {
    let p = 5_u64;
    let wide = [i128::MIN, -1, 0, 1, i128::MAX];
    let mut ok = 0_usize;
    for &a in &wide {
        assert_eq!(valuation(p, a).is_err(), a == 0, "valuation {a}");
        for &b in &wide {
            let r = rational_valuation(p, a, b);
            assert_eq!(r.is_err(), a == 0 || b == 0, "rational_valuation {a}/{b}");
            assert_eq!(padic_abs(p, a, b).is_err(), b == 0, "padic_abs {a}/{b}");
            let f = from_rational(p, a, b, 3);
            assert_eq!(invalid_named(&f, "den"), b == 0, "from_rational {a}/{b}");
            ok += returned(&f);
        }
        let f = from_integer(p, a, 3);
        assert_eq!(f.map(|y| y.is_zero()), Ok(a == 0), "from_integer {a}");
    }
    assert_eq!(valuation(2, i128::MIN), Ok(127));
    assert!(ok > 0);
}

/// F6 (D3.5, D3.6): the u64 APIs at 0, 1 and `u64::MAX`, with unit and zero values.
#[test]
fn unsigned_extrema_matrix() {
    let p = 5_u64;
    let x = padic(p, "0:1:3");
    let z = Padic::zero(p, 3).expect("zero");
    let mut ok = 0_usize;
    assert_eq!(factorial_valuation(p, 0), Ok(0));
    let unsigned = [0_u64, 1, u64::MAX];
    for &n in &unsigned {
        assert!(factorial_valuation(p, n).is_ok(), "factorial_valuation {n}");
        assert_eq!(gamma::factorial_unit(p, n, 3).map(|y| y.precision()), Ok(3));
        ok += returned(&gamma::factorial_padic(p, n, 3));
        for &k in &unsigned {
            let b = binomial_valuation(p, n, k);
            let no_value = matches!(b, Err(Error::NoValue { .. }));
            assert_eq!(no_value, k > n, "binomial_valuation {n} {k}");
            let c = gamma::binomial_padic(p, n, k, 3);
            assert_eq!(invalid_named(&c, "k"), k > n, "binomial_padic {n} {k}");
        }
        assert_eq!(teichmuller(p, n, 3).is_ok(), n < p, "teichmuller {n}");
        ok += returned(&hensel::hensel_lift(p, &[-1, 1], n, 3));
        ok += returned(&hensel::hensel_lift_general(p, &[-1, 1], n, 1, 3));
        ok += returned(&logexp::nth_root_count(p, n));
        for y in [x, z] {
            ok += returned(&logexp::principal_root(&y, n));
            ok += returned(&logexp::is_nth_power(&y, n));
            ok += returned(&logexp::nth_root(&y, n));
        }
        ok += returned(&expansion::from_digits(p, 0, &[n, n, n]));
    }
    assert!(logexp::nth_root_count(p, 0).is_err());
    assert!(ok > 0);
}

/// F6 (D3.5, D3.6): the i64 APIs (`pow`, the polynomial coefficients) at the extrema and 0.
#[test]
fn i64_extrema_matrix() {
    let p = 5_u64;
    let x = padic(p, "0:1:3");
    let z = Padic::zero(p, 3).expect("zero");
    let mut ok = 0_usize;
    for e in [i64::MIN, 0, i64::MAX] {
        for y in [x, z] {
            let r = pow(&y, e);
            // A unit to the power 0 is 1; a zero needs a positive exponent (and a large one
            // moves the valuation past MAX_VALUATION, which is NoValue).
            assert!(y.is_zero() || e != 0 || r.is_ok(), "pow {e}: {r:?}");
            assert!(!y.is_zero() || e > 0 || r.is_err(), "pow zero {e}: {r:?}");
            ok += returned(&r);
        }
        let c = [e, e, e];
        let mut u = [0_u64; 4];
        let mut v = [z; 4];
        let mut w = [(0_u32, 0_u32); 4];
        let mut t = [(0_i64, 0_u64, 0_u32); 4];
        assert_eq!(
            hensel::roots_mod_p(p, &c, &mut u).is_err(),
            e == 0,
            "roots_mod_p {e}"
        );
        assert_eq!(
            hensel::newton_polygon(p, &c, &mut w).is_err(),
            e == 0,
            "newton {e}"
        );
        assert_eq!(
            hensel::root_valuations(p, &c, &mut t).is_err(),
            e == 0,
            "root_val {e}"
        );
        ok += returned(&hensel::simple_roots(p, &c, 3, &mut v));
        ok += returned(&hensel::roots_in_zp(p, &c, 3, &mut v));
        ok += returned(&hensel::hensel_lift(p, &c, 1, 3));
        ok += returned(&hensel::hensel_lift_general(p, &c, 1, 1, 3));
    }
    assert!(ok > 0);
}

/// F6 (D3.5): the i32 and u32 arguments of the constructors at the extrema and 0.
#[test]
fn i32_u32_extrema_matrix() {
    let p = 5_u64;
    let mut ok = 0_usize;
    for v in [i32::MIN, -(1 << 30), 0, 1 << 30, i32::MAX] {
        let in_range = v.unsigned_abs() <= 1 << 30;
        assert_eq!(Padic::new(p, v, 1, 3).is_ok(), in_range, "new val {v}");
        assert_eq!(Padic::zero(p, v).is_ok(), in_range, "zero {v}");
        ok += returned(&expansion::from_digits(p, v, &[1]));
    }
    for unit in [0_u64, 1, u64::MAX] {
        ok += returned(&Padic::new(p, 0, unit, 3));
        assert!(
            Padic::new(p, 0, unit, u32::MAX).is_err(),
            "new prec max unit {unit}"
        );
    }
    assert!(ok > 0);
}

/// F6 (D3.6): the zero value O(5^3) through every value-taking API.
#[test]
fn zero_value_matrix() {
    let p = 5_u64;
    let x = padic(p, "0:1:3");
    let z = Padic::zero(p, 3).expect("zero");
    let mut ok = 0_usize;
    // The zero value through every value-taking API.
    let mut digits = [0_u64; 4];
    let mut out = [z; 4];
    assert!(add(&z, &x).is_ok() && sub(&z, &x).is_ok() && mul(&z, &x).is_ok());
    assert!(neg(&z).is_zero());
    assert!(div(&x, &z).is_err() && inverse(&z).is_err());
    assert_eq!(is_square(&z), Ok(true));
    ok += returned(&div(&z, &x));
    ok += returned(&expansion::digits(&z, &mut digits));
    ok += returned(&expansion::to_rational(&z));
    ok += returned(&expansion::mahler_coefficients(&[z, z], &mut out));
    ok += returned(&expansion::mahler_values(&[z, z], &mut out));
    ok += returned(&morita_gamma(&z));
    ok += returned(&log(&z));
    ok += returned(&exp(&z));
    ok += returned(&logexp::principal_unit(&z));
    ok += returned(&logexp::unit_power(&z, &x));
    ok += returned(&logexp::unit_power(&x, &z));
    ok += returned(&sqrt(&z));
    ok += returned(&roots::hilbert_symbol(&z, &x));
    ok += returned(&roots::square_class(&z));
    ok += returned(&roots::form_discriminant(&[z]));
    ok += returned(&roots::hasse_invariant(&[z, x]));
    ok += returned(&roots::is_isotropic(&[z]));
    assert!(ok > 0);
}
