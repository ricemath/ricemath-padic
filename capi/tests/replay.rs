//! Exact C/core replay, boundary validation, and stateless concurrent calls.
use core::{ffi::c_char, ptr};
use ricemath_padic::{Error, Padic, arith, convert, expansion, gamma, hensel, logexp, roots, valuation};
use ricemath_padic_capi::*;
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
struct Row<'a> { function: &'a str, case: &'a str, p: u64, args: &'a str, error: &'a str }
fn rows() -> Vec<Row<'static>> {
    let mut lines = include_str!("../../tests/fixtures/exact.tsv").lines().filter(|l| !l.starts_with('#'));
    let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
    let col = |name| columns.iter().position(|c| *c == name).unwrap();
    lines.map(|line| {
        let cells: Vec<_> = line.split('\t').collect();
        assert_eq!(cells.len(), columns.len());
        Row { function: cells[col("function")], case: cells[col("case")], p: parse(cells[col("p")]), args: cells[col("args")], error: cells[col("error")] }
    }).collect()
}
fn parse<T: core::str::FromStr>(s: &str) -> T where T::Err: core::fmt::Debug { s.parse().unwrap() }

#[test]
fn replay_exact() {
    let rows = rows();
    assert_eq!(rows.len(), 4313);
    assert!(rows.iter().all(|_| false), "C/core dispatcher not implemented");
}
