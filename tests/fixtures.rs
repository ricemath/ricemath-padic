//! Checks of the fixture file itself: it holds every function of the plan, the error fields
//! have the two allowed forms, every p-adic field is a valid normal form of the row prime,
//! and the hard cases of `PLAN.md` have rows.

#[cfg(test)]
mod common;

use std::collections::BTreeSet;

use common::{Table, fields, padic, uint};

const FUNCTIONS: [&str; 26] = [
    "add",
    "binomial_valuation",
    "digits",
    "div",
    "exp",
    "factorial_valuation",
    "from_digits",
    "from_integer",
    "from_rational",
    "hensel_lift",
    "inverse",
    "is_square",
    "log",
    "morita_gamma",
    "mul",
    "neg",
    "padic_abs",
    "pow",
    "rational_valuation",
    "roots_mod_p",
    "simple_roots",
    "sqrt",
    "sub",
    "teichmuller",
    "to_rational",
    "valuation",
];

/// The functions whose every result field is a p-adic value.
const PADIC_RESULTS: [&str; 17] = [
    "add",
    "div",
    "exp",
    "from_digits",
    "from_integer",
    "from_rational",
    "hensel_lift",
    "inverse",
    "log",
    "morita_gamma",
    "mul",
    "neg",
    "pow",
    "simple_roots",
    "sqrt",
    "sub",
    "teichmuller",
];

#[test]
fn every_function_has_rows_and_valid_fields() {
    let t = Table::read();
    let (cf, cp, ce, co, cx) = (
        t.col("function"),
        t.col("p"),
        t.col("error"),
        t.col("o"),
        t.col("x"),
    );
    let found: BTreeSet<&str> = t.rows.iter().map(|r| r[cf].as_str()).collect();
    assert_eq!(found, FUNCTIONS.iter().copied().collect());
    for r in &t.rows {
        let e = &r[ce];
        assert!(
            e == "-" || e == "NoValue" || e.starts_with("InvalidInput:"),
            "bad error field {e:?}"
        );
        if e != "-" {
            assert_eq!((r[co].as_str(), r[cx].as_str()), ("-", "-"));
            continue;
        }
        if PADIC_RESULTS.contains(&r[cf].as_str()) {
            let p = uint(&r[cp]);
            for f in fields(&r[co]) {
                let x = padic(p, &f);
                assert_eq!(x.prime(), p);
            }
        }
        if r[cx] != "-" {
            assert_eq!(r[cx], r[co], "route X differs in {r:?}");
        }
    }
}

#[test]
fn hard_cases_have_rows() {
    let t = Table::read();
    let (cf, cc, cp, ca, ce, co) = (
        t.col("function"),
        t.col("case"),
        t.col("p"),
        t.col("args"),
        t.col("error"),
        t.col("o"),
    );
    let has = |f: &dyn Fn(&Vec<String>) -> bool| t.rows.iter().any(f);
    // The largest modulus 2^62, the prime 2^61 - 1 and the largest u64 prime.
    assert!(has(&|r| r[cp] == "2" && r[ca].contains(":62")));
    assert!(has(&|r| r[cp] == "2305843009213693951" && r[cf] == "sqrt"));
    assert!(has(
        &|r| r[cp] == "18446744073709551557" && r[cf] == "valuation"
    ));
    // Cancellation in a sum, a valuation overflow, a division by a zero.
    assert!(has(&|r| r[cf] == "add"
        && r[co].ends_with(":0:0")
        && !r[ca].contains(":0:0")));
    assert!(has(&|r| r[cf] == "mul" && r[ce] == "NoValue"));
    assert!(has(&|r| r[cf] == "div" && r[ce] == "NoValue"));
    assert!(has(&|r| r[cf] == "add" && r[cc] == "prime_mismatch"));
    // p = 2 square roots that the precision does not decide, the gamma rule for p = 2.
    assert!(has(&|r| r[cf] == "sqrt"
        && r[cp] == "2"
        && r[ce] == "NoValue"));
    assert!(has(&|r| r[cf] == "morita_gamma"
        && r[cp] == "2"
        && r[ca] == "0:3:2"));
    // exp outside the disc, a double root that Hensel does not lift, the i64 extremes.
    assert!(has(&|r| r[cf] == "exp" && r[ce] == "NoValue"));
    assert!(has(&|r| r[cf] == "hensel_lift"
        && r[cc].starts_with("double")
        && r[ce] == "NoValue"));
    assert!(has(
        &|r| r[cf] == "pow" && r[ca].ends_with(";-9223372036854775808")
    ));
}
