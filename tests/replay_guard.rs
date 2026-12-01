//! The replay helper accepts the oracle and rejects wrong results: each `should_panic` test
//! gives the helper a broken result and expects the panic with the list of failed rows. The
//! accept test feeds the helper the fixture values themselves (no function of the crate), so
//! it proves that the fixture is consistent with the helper, for every function of the plan.

#[cfg(test)]
mod common;

use std::collections::{BTreeSet, HashMap};

use common::{Table, fields, int, one, show, uint};
use ricemath_padic::Error;
use ricemath_padic::convert::from_rational;
use ricemath_padic::valuation::valuation;

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_off_by_one_valuation() {
    common::replay("valuation", |p, a| {
        valuation(p, int(&a[0])).map(|v| one(v + 1))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_unit() {
    common::replay("from_rational", |p, a| {
        let x = from_rational(
            p,
            int(&a[0]),
            int(&a[1]),
            u32::try_from(uint(&a[2])).unwrap(),
        )?;
        let mut s = show(x);
        if !x.is_zero() {
            s = vec![format!(
                "{}:{}:{}",
                x.valuation(),
                x.unit() ^ 1,
                x.precision()
            )];
        }
        Ok(s)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_missing_input_check() {
    common::replay("from_rational", |p, a| {
        let prec = u32::try_from(uint(&a[2])).unwrap().clamp(1, 20);
        from_rational(p.max(2), int(&a[0]), int(&a[1]).max(1), prec).map(show)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_wrong_error_kind() {
    common::replay("valuation", |p, a| {
        valuation(p, int(&a[0]))
            .map(one)
            .map_err(|_| Error::NoValue { reason: "x" })
    });
}

/// The fixture values themselves pass the helper for every function (error rows give the
/// error of their kind).
#[test]
fn replay_accepts_the_fixture_values() {
    let t = Table::read();
    let (cf, cp, ca, ce, co) = (
        t.col("function"),
        t.col("p"),
        t.col("args"),
        t.col("error"),
        t.col("o"),
    );
    let mut answers: HashMap<(String, String, String), (String, String)> = HashMap::new();
    for r in &t.rows {
        answers.insert(
            (r[cf].clone(), r[cp].clone(), r[ca].clone()),
            (r[ce].clone(), r[co].clone()),
        );
    }
    let names: BTreeSet<String> = t.rows.iter().map(|r| r[cf].clone()).collect();
    assert_eq!(names.len(), 26);
    for f in &names {
        let r = common::replay(f, |p, a| {
            let args = if a.is_empty() {
                "-".to_string()
            } else {
                a.join(";")
            };
            let (e, o) = &answers[&(f.clone(), p.to_string(), args)];
            match e.strip_prefix("InvalidInput:") {
                Some(name) => Err(Error::InvalidInput {
                    name: Box::leak(name.to_string().into_boxed_str()),
                    reason: "fixture",
                }),
                None if e == "NoValue" => Err(Error::NoValue { reason: "fixture" }),
                None => Ok(fields(o)),
            }
        });
        assert!(r.rows > 0);
    }
}
