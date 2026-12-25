//! The fixture reader and the replay helper, shared by every test file (`mod common;`).
//!
//! [`replay`] runs one function over all its rows of `tests/fixtures/exact.tsv` and asks
//! for equality of text: every result is exact, so the check is `==` of the printed form.
//! The rules of the routes O and X are in the header of the fixture file and in the doc of
//! [`replay`]. The helper collects every failed check and panics at the end with the text
//! `failed rows` and the list. `tests/replay_guard.rs` proves that it rejects wrong results.
//!
//! A function under test is given as a closure `|p, args|` that returns the result as a
//! vector of fields: `p` is the prime of the row and `args` the other arguments as text
//! (split at `;`). Parse them with [`int`], [`uint`] and [`padic`]; print results with
//! [`show`] (a `Padic`), [`one`] (a number or a bool) and [`pair`]. Examples:
//! `|p, a| ricemath_padic::valuation::valuation(p, common::int(&a[0])).map(common::one)`,
//! `|p, a| ricemath_padic::arith::add(&common::padic(p, &a[0]), &common::padic(p, &a[1])).map(common::show)`.
//!
//! Each test file includes this module with `#[cfg(test)] mod common;`. The test
//! `common_helpers_are_used` below names every helper, so no helper is dead code in a test
//! file that uses only some of them.

use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;

use ricemath_padic::{Error, Padic};

/// The fixture file: the column names and the data rows (the header lines `#` are skipped).
pub(crate) struct Table {
    pub(crate) columns: Vec<String>,
    pub(crate) rows: Vec<Vec<String>>,
}

impl Table {
    /// Reads `tests/fixtures/exact.tsv`.
    pub(crate) fn read() -> Self {
        let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", "exact.tsv"]
            .iter()
            .collect();
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<String> = lines
            .next()
            .unwrap_or_else(|| panic!("exact.tsv: no column line"))
            .split('\t')
            .map(str::to_string)
            .collect();
        let rows: Vec<Vec<String>> = lines
            .map(|l| {
                let f: Vec<String> = l.split('\t').map(str::to_string).collect();
                assert_eq!(f.len(), columns.len(), "exact.tsv: bad row {l:?}");
                f
            })
            .collect();
        Self { columns, rows }
    }

    /// The index of a column.
    pub(crate) fn col(&self, column: &str) -> usize {
        self.columns
            .iter()
            .position(|c| c == column)
            .unwrap_or_else(|| panic!("exact.tsv: no column {column}"))
    }
}

/// The fields of a `;` list (`-` is the empty list).
pub(crate) fn fields(text: &str) -> Vec<String> {
    if text == "-" {
        return Vec::new();
    }
    text.split(';').map(str::to_string).collect()
}

/// A signed integer argument.
pub(crate) fn int(field: &str) -> i128 {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad integer {field:?}: {e}"))
}

/// An unsigned integer argument.
pub(crate) fn uint(field: &str) -> u64 {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad unsigned integer {field:?}: {e}"))
}

/// A p-adic argument `v:u:r` of the row prime `p`, or `v:u:r@q` of the prime `q`.
pub(crate) fn padic(p: u64, field: &str) -> Padic {
    let (body, q) = match field.split_once('@') {
        Some((b, q)) => (b, uint(q)),
        None => (field, p),
    };
    let parts: Vec<&str> = body.split(':').collect();
    assert_eq!(parts.len(), 3, "bad p-adic value {field:?}");
    let v = i32::try_from(int(parts[0])).unwrap_or_else(|e| panic!("{field}: {e}"));
    let r = u32::try_from(int(parts[2])).unwrap_or_else(|e| panic!("{field}: {e}"));
    Padic::new(q, v, uint(parts[1]), r).unwrap_or_else(|e| panic!("{field}: {e}"))
}

/// A p-adic result as its field `v:u:r` (the prime is the row prime).
pub(crate) fn show(x: Padic) -> Vec<String> {
    vec![format!("{}:{}:{}", x.valuation(), x.unit(), x.precision())]
}

/// One number as a field; a bool is `1` or `0`.
pub(crate) fn one<V: Copy + core::fmt::Display>(v: V) -> Vec<String> {
    let t = v.to_string();
    vec![match t.as_str() {
        "true" => "1".to_string(),
        "false" => "0".to_string(),
        _ => t,
    }]
}

/// A pair `(num, den)` as two fields.
pub(crate) fn pair<A: Copy + core::fmt::Display, B: Copy + core::fmt::Display>(
    v: (A, B),
) -> Vec<String> {
    vec![v.0.to_string(), v.1.to_string()]
}

/// Panics with the list of failures, if there is one.
pub(crate) fn finish(failures: &[String]) {
    assert!(
        failures.is_empty(),
        "exact.tsv: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Report {
    /// The rows of the function.
    pub(crate) rows: usize,
    /// The rows that must give an error (`NoValue` or `InvalidInput`).
    pub(crate) error_rows: usize,
    /// The rows with a route X value.
    pub(crate) x_rows: usize,
}

/// Checks an error row: `NoValue` must give `Error::NoValue`; `InvalidInput:<name>` must give
/// `Error::InvalidInput` with that name.
pub(crate) fn error_ok<V>(want: &str, got: &Result<V, Error>) -> bool {
    match want.strip_prefix("InvalidInput:") {
        Some(name) => matches!(got, Err(Error::InvalidInput { name: n, .. }) if *n == name),
        None => want == "NoValue" && matches!(got, Err(Error::NoValue { .. })),
    }
}

/// Replays every row of `function` of `exact.tsv` through `f(p, args)`.
///
/// - Column `error`: as in [`error_ok`].
/// - Route O, other rows: the result fields equal the fields of `o` (the same count, each
///   text equal; `-` is no field).
/// - Route X: the result equals `x` where the row has one (the generator checked `x == o`).
pub(crate) fn replay<F: Fn(u64, &[String]) -> Result<Vec<String>, Error>>(
    function: &str,
    f: F,
) -> Report {
    let t = Table::read();
    let (cf, cc, cp, ca) = (t.col("function"), t.col("case"), t.col("p"), t.col("args"));
    let (ce, co, cx) = (t.col("error"), t.col("o"), t.col("x"));
    let mut report = Report::default();
    let mut failures = Vec::new();
    for r in t.rows.iter().filter(|r| r[cf] == function) {
        report.rows += 1;
        let at = format!("{function} case={} p={} args={}", r[cc], r[cp], r[ca]);
        let got = f(uint(&r[cp]), &fields(&r[ca]));
        if r[ce] != "-" {
            report.error_rows += 1;
            if !error_ok(&r[ce], &got) {
                failures.push(format!("{at}: expected {}, got {got:?}", r[ce]));
            }
            continue;
        }
        match got {
            Ok(y) => {
                if y != fields(&r[co]) {
                    failures.push(format!(
                        "{at}: route O: got {}, oracle {}",
                        y.join(";"),
                        r[co]
                    ));
                }
                if r[cx] != "-" {
                    report.x_rows += 1;
                    if y != fields(&r[cx]) {
                        failures.push(format!("{at}: route X: got {}, x {}", y.join(";"), r[cx]));
                    }
                }
            }
            Err(err) => failures.push(format!("{at}: expected a value, got the error {err:?}")),
        }
    }
    assert!(report.rows > 0, "exact.tsv: no rows of {function}");
    finish(&failures);
    let _ = writeln!(io::stderr(), "exact.tsv {function}: {report:?}");
    report
}

/// Names every helper, so that none is dead code in a test file that uses only some.
#[test]
fn common_helpers_are_used() {
    let t = Table::read();
    assert!(t.rows.len() > 1000);
    assert_eq!(fields("-").len(), 0);
    assert_eq!(fields("1;2").len(), 2);
    assert_eq!((int("-5"), uint("7")), (-5, 7));
    let x = padic(5, "-1:417:4");
    assert_eq!(show(x), vec!["-1:417:4".to_string()]);
    assert_eq!(padic(5, "0:1:2@3").prime(), 3);
    assert_eq!(one(true), vec!["1".to_string()]);
    assert_eq!(one(-3_i32), vec!["-3".to_string()]);
    assert_eq!(pair((1, 9)).len(), 2);
    finish(&[]);
    let r = replay("valuation", |p, a| {
        ricemath_padic::valuation::valuation(p, int(&a[0])).map(one)
    });
    assert!(r.rows > 0);
    assert_eq!(Report::default().rows, 0);
    assert!(error_ok::<()>(
        "NoValue",
        &Err(Error::NoValue { reason: "x" })
    ));
}
