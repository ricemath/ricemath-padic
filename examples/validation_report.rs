//! The validation report: replays every row of `tests/fixtures/exact.tsv` through the root
//! re-exports of the 26 functions, and the rows of `tests/data/` for 20 more (exact equality) and prints the counts per function as JSON. A result that
//! does not equal its fixture prints the row and gives the exit code 1.
//!
//! `cargo run --offline --example validation_report > docs/validation-report.json`

#[cfg(test)]
#[path = "../tests/common/mod.rs"]
mod common;

use core::fmt::Write as _;
use std::io::Write as _;
use std::process::ExitCode;

use ricemath_padic as rp;
use ricemath_padic::{Error, Padic};

/// The 26 functions, sorted by name (the order of the keys of the report).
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

/// The fixture columns and rows needed by the report.
struct Table {
    columns: Vec<String>,
    rows: Vec<Vec<String>>,
}

impl Table {
    fn read() -> Result<Self, String> {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/exact.tsv");
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::parse(&text)
    }

    fn parse(text: &str) -> Result<Self, String> {
        let mut lines = text.lines().filter(|line| !line.starts_with('#'));
        let columns: Vec<String> = lines
            .next()
            .ok_or("exact.tsv: no column line")?
            .split('\t')
            .map(str::to_string)
            .collect();
        let rows = lines
            .map(|line| {
                let row: Vec<String> = line.split('\t').map(str::to_string).collect();
                if row.len() != columns.len() {
                    return Err(format!("exact.tsv: bad row {line:?}"));
                }
                Ok(row)
            })
            .collect::<Result<_, _>>()?;
        Ok(Self { columns, rows })
    }

    fn col(&self, column: &str) -> Result<usize, String> {
        self.columns
            .iter()
            .position(|c| c == column)
            .ok_or_else(|| format!("exact.tsv: no column {column}"))
    }
}

fn fields(text: &str) -> Vec<String> {
    if text == "-" {
        Vec::new()
    } else {
        text.split(';').map(str::to_string).collect()
    }
}

fn int(field: &str) -> Result<i128, Error> {
    field.parse().map_err(|_| Error::InvalidInput {
        name: "fixture",
        reason: "bad integer",
    })
}

fn uint(field: &str) -> Result<u64, Error> {
    field.parse().map_err(|_| Error::InvalidInput {
        name: "fixture",
        reason: "bad unsigned integer",
    })
}

fn padic(p: u64, field: &str) -> Result<Padic, Error> {
    let (body, q) = match field.split_once('@') {
        Some((body, q)) => (body, uint(q)?),
        None => (field, p),
    };
    let mut parts = body.split(':');
    match (parts.next(), parts.next(), parts.next(), parts.next()) {
        (Some(v), Some(u), Some(r), None) => Padic::new(q, num(v)?, uint(u)?, num(r)?),
        _ => Err(Error::InvalidInput {
            name: "fixture",
            reason: "bad p-adic value",
        }),
    }
}

fn show(x: Padic) -> Vec<String> {
    vec![format!("{}:{}:{}", x.valuation(), x.unit(), x.precision())]
}

fn one<V: core::fmt::Display>(v: V) -> Vec<String> {
    vec![match v.to_string().as_str() {
        "true" => "1".to_string(),
        "false" => "0".to_string(),
        text => text.to_string(),
    }]
}

fn pair<A: Copy + core::fmt::Display, B: Copy + core::fmt::Display>(v: (A, B)) -> Vec<String> {
    vec![v.0.to_string(), v.1.to_string()]
}

fn error_ok<V>(want: &str, got: &Result<V, Error>) -> bool {
    match want.strip_prefix("InvalidInput:") {
        Some(name) => matches!(got, Err(Error::InvalidInput { name: n, .. }) if *n == name),
        None => want == "NoValue" && matches!(got, Err(Error::NoValue { .. })),
    }
}

/// An integer argument in the type of the parameter. The error name matches no fixture row.
fn num<T: TryFrom<i128>>(field: &str) -> Result<T, Error> {
    T::try_from(int(field)?).map_err(|_| Error::InvalidInput {
        name: "fixture",
        reason: "argument out of range",
    })
}

fn nums<T: TryFrom<i128>>(args: &[String]) -> Result<Vec<T>, Error> {
    args.iter().map(|t| num(t)).collect()
}

/// The first `n` values of an output buffer as fields.
fn texts(out: &[u64], n: usize) -> Vec<String> {
    out.iter().take(n).map(u64::to_string).collect()
}

/// Calls `function` of the modules `valuation`, `convert` and `arith`; `None` if it is
/// not one of them (returned as `Ok(None)`).
fn call_basic(function: &str, p: u64, a: &[String]) -> Result<Option<Vec<String>>, Error> {
    let x = |s: &String| padic(p, s);
    Ok(Some(match (function, a) {
        ("valuation", [n]) => rp::valuation(p, int(n)?).map(one),
        ("rational_valuation", [n, d]) => rp::rational_valuation(p, int(n)?, int(d)?).map(one),
        ("factorial_valuation", [n]) => rp::factorial_valuation(p, uint(n)?).map(one),
        ("binomial_valuation", [n, k]) => rp::binomial_valuation(p, uint(n)?, uint(k)?).map(one),
        ("padic_abs", [n, d]) => rp::padic_abs(p, int(n)?, int(d)?).map(pair),
        ("from_integer", [n, r]) => num(r)
            .and_then(|r| rp::from_integer(p, int(n)?, r))
            .map(show),
        ("from_rational", [n, d, r]) => num(r)
            .and_then(|r| rp::from_rational(p, int(n)?, int(d)?, r))
            .map(show),
        ("add", [a, b]) => rp::add(&x(a)?, &x(b)?).map(show),
        ("sub", [a, b]) => rp::sub(&x(a)?, &x(b)?).map(show),
        ("mul", [a, b]) => rp::mul(&x(a)?, &x(b)?).map(show),
        ("div", [a, b]) => rp::div(&x(a)?, &x(b)?).map(show),
        ("neg", [a]) => Ok(show(rp::neg(&x(a)?))),
        ("inverse", [a]) => rp::inverse(&x(a)?).map(show),
        ("pow", [a, e]) => num(e).and_then(|e| rp::pow(&x(a)?, e)).map(show),
        _ => return Ok(None),
    }?))
}

/// Calls `function` of the modules `expansion`, `roots`, `logexp` and `gamma`.
fn call_analytic(function: &str, p: u64, a: &[String]) -> Result<Option<Vec<String>>, Error> {
    let x = |s: &String| padic(p, s);
    Ok(Some(match (function, a) {
        ("digits", [v, len]) => num(len).and_then(|len| {
            let mut out = vec![0; len];
            let n = rp::digits(&x(v)?, &mut out)?;
            Ok(texts(&out, n))
        }),
        ("from_digits", [v, ds @ ..]) => num(v)
            .and_then(|v| rp::from_digits(p, v, &nums::<u64>(ds)?))
            .map(show),
        ("to_rational", [v]) => rp::to_rational(&x(v)?).map(pair),
        ("sqrt", [v]) => rp::sqrt(&x(v)?).map(show),
        ("is_square", [v]) => rp::is_square(&x(v)?).map(one),
        ("teichmuller", [c, r]) => num(r)
            .and_then(|r| rp::teichmuller(p, uint(c)?, r))
            .map(show),
        ("log", [v]) => rp::log(&x(v)?).map(show),
        ("exp", [v]) => rp::exp(&x(v)?).map(show),
        ("morita_gamma", [v]) => rp::morita_gamma(&x(v)?).map(show),
        _ => return Ok(None),
    }?))
}

/// Calls `function` of the module `hensel`.
fn call_hensel(function: &str, p: u64, a: &[String]) -> Result<Option<Vec<String>>, Error> {
    Ok(Some(match (function, a) {
        ("roots_mod_p", [len, cs @ ..]) => num(len).and_then(|len| {
            let mut out = vec![0; len];
            let n = rp::roots_mod_p(p, &nums::<i64>(cs)?, &mut out)?;
            Ok(texts(&out, n))
        }),
        ("hensel_lift", [a0, r, cs @ ..]) => num(r)
            .and_then(|r| rp::hensel_lift(p, &nums::<i64>(cs)?, uint(a0)?, r))
            .map(show),
        ("simple_roots", [r, len, cs @ ..]) => num(r).and_then(|r| {
            let mut out = vec![Padic::zero(2, 0)?; num(len)?];
            let n = rp::simple_roots(p, &nums::<i64>(cs)?, r, &mut out)?;
            Ok(out.iter().take(n).flat_map(|y| show(*y)).collect())
        }),
        _ => return Ok(None),
    }?))
}

/// The 20 functions that have their rows in `tests/data/`, sorted by name. The comparison is
/// exact (text equality), as in the test of each function, so no tolerance applies.
const EXTRA_FUNCTIONS: [&str; 20] = [
    "binomial_padic",
    "factorial_padic",
    "factorial_unit",
    "form_discriminant",
    "hasse_invariant",
    "hensel_lift_general",
    "hilbert_symbol",
    "is_isotropic",
    "is_nth_power",
    "mahler_coefficients",
    "mahler_values",
    "newton_polygon",
    "nth_root",
    "nth_root_count",
    "principal_root",
    "principal_unit",
    "root_valuations",
    "roots_in_zp",
    "square_class",
    "unit_power",
];

/// The data file of an extra function.
fn extra_file(function: &str) -> &'static str {
    match function {
        "mahler_coefficients" | "mahler_values" => "mahler.tsv",
        "binomial_padic" | "factorial_padic" | "factorial_unit" => "factorial.tsv",
        "hensel_lift_general" => "general_hensel.tsv",
        "newton_polygon" | "root_valuations" => "newton.tsv",
        "roots_in_zp" => "roots_in_zp.tsv",
        "hilbert_symbol" | "square_class" => "hilbert.tsv",
        "form_discriminant" | "hasse_invariant" | "is_isotropic" => "quadratic_form.tsv",
        "nth_root" | "nth_root_count" | "is_nth_power" => "nth_root.tsv",
        _ => "unit_power.tsv",
    }
}

fn representative(x: Padic) -> Result<u64, Error> {
    u32::try_from(x.valuation())
        .ok()
        .and_then(|v| x.prime().checked_pow(v))
        .and_then(|m| m.checked_mul(x.unit()))
        .ok_or(Error::InvalidInput {
            name: "fixture",
            reason: "representative out of range",
        })
}

fn join_values(values: &[String]) -> String {
    values.join(";")
}

fn coefficients(field: &str) -> Result<Vec<i64>, Error> {
    field.split(';').filter(|s| *s != "-").map(num).collect()
}

/// One replayed row of an extra function: the error text, the wanted text, whether a second
/// route agrees, and the result.
struct Replayed {
    error: String,
    want: String,
    independent: bool,
    got: Result<String, Error>,
}

fn bad_row() -> Error {
    Error::InvalidInput {
        name: "fixture",
        reason: "bad row",
    }
}

type Tuple<'a> = (&'a str, &'a str, bool, Result<String, Error>);

/// Mahler and factorial rows.
fn row_series<'a>(function: &str, p: u64, c: &[&'a str]) -> Result<Option<Tuple<'a>>, Error> {
    let at = |i: usize| c.get(i).copied().ok_or_else(bad_row);
    Ok(Some(match function {
        "mahler_coefficients" | "mahler_values" => {
            let input = fields(at(4)?)
                .iter()
                .map(|x| padic(p, x))
                .collect::<Result<Vec<_>, _>>()?;
            let mut out = vec![Padic::zero(p, 0)?; num(at(3)?)?];
            let f = if function == "mahler_values" {
                rp::mahler_values
            } else {
                rp::mahler_coefficients
            };
            let got = f(&input, &mut out).map(|n| {
                join_values(
                    &out.iter()
                        .take(n)
                        .flat_map(|x| show(*x))
                        .collect::<Vec<_>>(),
                )
            });
            (at(5)?, at(6)?, false, got)
        }
        "factorial_unit" | "factorial_padic" | "binomial_padic" => {
            let (n, k, prec) = (uint(at(2)?)?, uint(at(3)?)?, num(at(4)?)?);
            let got = match function {
                "factorial_unit" => rp::factorial_unit(p, n, prec),
                "factorial_padic" => rp::factorial_padic(p, n, prec),
                _ => rp::binomial_padic(p, n, k, prec),
            };
            (at(5)?, at(6)?, false, got.map(|x| join_values(&show(x))))
        }
        _ => return Ok(None),
    }))
}

/// Hensel, Newton polygon and root rows.
fn row_hensel<'a>(function: &str, p: u64, c: &[&'a str]) -> Result<Option<Tuple<'a>>, Error> {
    let at = |i: usize| c.get(i).copied().ok_or_else(bad_row);
    Ok(Some(match function {
        "hensel_lift_general" => {
            let cs = coefficients(at(3)?)?;
            let got = rp::hensel_lift_general(p, &cs, uint(at(4)?)?, num(at(5)?)?, num(at(6)?)?)
                .and_then(representative)
                .map(|r| r.to_string());
            (at(7)?, at(8)?, false, got)
        }
        "newton_polygon" => {
            let mut out = vec![(0, 0); num(at(4)?)?];
            let got = rp::newton_polygon(p, &coefficients(at(3)?)?, &mut out).map(|n| {
                join_values(
                    &out.iter()
                        .take(n)
                        .map(|(x, y)| format!("{x}:{y}"))
                        .collect::<Vec<_>>(),
                )
            });
            (at(5)?, at(6)?, false, got)
        }
        "root_valuations" => {
            let mut out = vec![(0, 0, 0); num(at(4)?)?];
            let got = rp::root_valuations(p, &coefficients(at(3)?)?, &mut out).map(|n| {
                join_values(
                    &out.iter()
                        .take(n)
                        .map(|(x, y, z)| format!("{x}:{y}:{z}"))
                        .collect::<Vec<_>>(),
                )
            });
            (at(5)?, at(6)?, false, got)
        }
        "roots_in_zp" => {
            let mut out = vec![Padic::zero(2, 0)?; num(at(5)?)?];
            let got =
                rp::roots_in_zp(p, &coefficients(at(3)?)?, num(at(4)?)?, &mut out).and_then(|n| {
                    let texts = out
                        .iter()
                        .take(n)
                        .map(|x| representative(*x).map(|r| r.to_string()))
                        .collect::<Result<Vec<_>, _>>()?;
                    Ok(if texts.is_empty() {
                        "-".to_string()
                    } else {
                        join_values(&texts)
                    })
                });
            (at(6)?, at(7)?, false, got)
        }
        _ => return Ok(None),
    }))
}

/// Hilbert symbol, square class and quadratic form rows.
fn row_forms<'a>(function: &str, p: u64, c: &[&'a str]) -> Result<Option<Tuple<'a>>, Error> {
    let at = |i: usize| c.get(i).copied().ok_or_else(bad_row);
    Ok(Some(match function {
        "hilbert_symbol" | "square_class" => {
            let args: Vec<&str> = at(3)?.split(';').collect();
            let x = |i: usize| padic(p, args.get(i).copied().unwrap_or(""));
            let got = if function == "square_class" {
                x(0).and_then(|a| rp::square_class(&a))
                    .map(|v| v.to_string())
            } else {
                x(0).and_then(|a| rp::hilbert_symbol(&a, &x(1)?))
                    .map(|v| v.to_string())
            };
            let want = at(5)?;
            let independent = [at(6)?, at(7)?].iter().any(|r| *r != "-");
            if independent && [at(6)?, at(7)?].iter().any(|r| *r != "-" && *r != want) {
                return Err(bad_row());
            }
            (at(4)?, want, independent, got)
        }
        "form_discriminant" | "hasse_invariant" | "is_isotropic" => {
            let diag = at(2)?
                .split(';')
                .filter(|s| !s.is_empty())
                .map(|s| padic(p, s))
                .collect::<Result<Vec<_>, _>>()?;
            let got = match function {
                "form_discriminant" => rp::form_discriminant(&diag).map(|v| v.to_string()),
                "hasse_invariant" => rp::hasse_invariant(&diag).map(|v| v.to_string()),
                _ => rp::is_isotropic(&diag).map(|v| v.to_string()),
            };
            // The second route column must agree with the first for a value row.
            let independent = at(3)? == "-";
            if independent && at(4)? != at(5)? {
                return Err(bad_row());
            }
            (at(3)?, at(4)?, independent, got)
        }
        _ => return Ok(None),
    }))
}

/// Root and power rows.
fn row_powers<'a>(function: &str, p: u64, c: &[&'a str]) -> Result<Option<Tuple<'a>>, Error> {
    let at = |i: usize| c.get(i).copied().ok_or_else(bad_row);
    Ok(Some(match function {
        "nth_root" | "is_nth_power" | "nth_root_count" | "principal_unit" | "unit_power"
        | "principal_root" => {
            let x = padic(p, at(3)?)?;
            let got = match function {
                "nth_root" => rp::nth_root(&x, uint(at(4)?)?).map(|y| join_values(&show(y))),
                "is_nth_power" => {
                    rp::is_nth_power(&x, uint(at(4)?)?).map(|b| u8::from(b).to_string())
                }
                "nth_root_count" => rp::nth_root_count(p, uint(at(4)?)?).map(|k| k.to_string()),
                "principal_unit" => rp::principal_unit(&x).map(|y| join_values(&show(y))),
                "unit_power" => padic(p, at(4)?)
                    .and_then(|a| rp::unit_power(&x, &a))
                    .map(|y| join_values(&show(y))),
                _ => rp::principal_root(&x, uint(at(4)?)?).map(|y| join_values(&show(y))),
            };
            (at(5)?, at(6)?, false, got)
        }
        _ => return Ok(None),
    }))
}

/// Replays one data row `c` of `function`; `Err` is a malformed row.
fn replay_extra_row(function: &str, c: &[&str]) -> Result<Replayed, Error> {
    let form_like = matches!(
        function,
        "binomial_padic"
            | "factorial_padic"
            | "factorial_unit"
            | "form_discriminant"
            | "hasse_invariant"
            | "is_isotropic"
    );
    let p = uint(
        c.get(if form_like { 1 } else { 2 })
            .copied()
            .ok_or_else(bad_row)?,
    )?;
    let found = match row_series(function, p, c)? {
        Some(t) => Some(t),
        None => match row_hensel(function, p, c)? {
            Some(t) => Some(t),
            None => match row_forms(function, p, c)? {
                Some(t) => Some(t),
                None => row_powers(function, p, c)?,
            },
        },
    };
    let (error, want, independent, got) = found.ok_or_else(bad_row)?;
    Ok(Replayed {
        error: error.to_string(),
        want: want.to_string(),
        independent,
        got,
    })
}

/// Replays the rows of an extra function from its data file.
fn replay_extra(function: &str) -> Result<Counts, String> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data")
        .join(extra_file(function));
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut counts = Counts::default();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<&str> = line.split('\t').collect();
        if c.first() != Some(&function) {
            continue;
        }
        counts.rows += 1;
        let r = replay_extra_row(function, &c).map_err(|e| format!("{line}\n{e}"))?;
        if r.error != "-" {
            if !error_ok(&r.error, &r.got) {
                return Err(format!("{line}\ngot {:?}", r.got));
            }
            counts.error_rows += 1;
            continue;
        }
        if r.got.as_deref() != Ok(r.want.as_str()) {
            return Err(format!("{line}\ngot {:?}", r.got));
        }
        counts.equal_o += 1;
        if r.independent {
            counts.x_rows += 1;
        }
    }
    if counts.rows == 0 {
        return Err(format!("{}: no rows of {function}", path.display()));
    }
    Ok(counts)
}

/// The counts of one function.
#[derive(Default)]
struct Counts {
    equal_o: usize,
    error_rows: usize,
    rows: usize,
    x_rows: usize,
}

/// Replays the rows of `function`; the error is the text of the first row that fails.
fn replay(table: &Table, function: &str) -> Result<Counts, String> {
    let col = |name: &str| table.col(name);
    let (cf, cp, ca) = (col("function")?, col("p")?, col("args")?);
    let (ce, co, cx) = (col("error")?, col("o")?, col("x")?);
    let mut counts = Counts::default();
    for row in &table.rows {
        let cell = |c: usize| row.get(c).map_or("", String::as_str);
        if cell(cf) != function {
            continue;
        }
        counts.rows += 1;
        let (p, a) = (uint(cell(cp)).map_err(|e| e.to_string())?, fields(cell(ca)));
        let got = call_basic(function, p, &a)
            .and_then(|v| v.map_or_else(|| call_analytic(function, p, &a), |v| Ok(Some(v))))
            .and_then(|v| v.map_or_else(|| call_hensel(function, p, &a), |v| Ok(Some(v))))
            .transpose();
        let bad = || format!("{}\ngot {got:?}", row.join("\t"));
        let Some(result) = &got else {
            return Err(bad());
        };
        if cell(ce) != "-" {
            if !error_ok(cell(ce), result) {
                return Err(bad());
            }
            counts.error_rows += 1;
            continue;
        }
        let Ok(y) = result else {
            return Err(bad());
        };
        if *y != fields(cell(co)) {
            return Err(bad());
        }
        counts.equal_o += 1;
        if cell(cx) != "-" {
            if *y != fields(cell(cx)) {
                return Err(bad());
            }
            counts.x_rows += 1;
        }
    }
    if counts.rows == 0 {
        return Err(format!("exact.tsv: no rows of {function}"));
    }
    Ok(counts)
}

/// The report text, with sorted keys and fixed formatting.
fn report(table: &Table) -> Result<String, String> {
    let column = table.col("function")?;
    if let Some(row) = table.rows.iter().find(|r| {
        !r.get(column)
            .is_some_and(|f| FUNCTIONS.contains(&f.as_str()))
    }) {
        return Err(format!("unknown function: {}", row.join("\t")));
    }
    let mut entries = Vec::new();
    for function in FUNCTIONS {
        entries.push((function, replay(table, function)?));
    }
    for function in EXTRA_FUNCTIONS {
        entries.push((function, replay_extra(function)?));
    }
    entries.sort_by_key(|(function, _)| *function);
    let mut lines = Vec::new();
    for (function, c) in entries {
        let mut line = String::new();
        write!(
            line,
            "  \"{function}\": {{\"equal_o\": {}, \"error_rows\": {}, \"rows\": {}, \"x_rows\": {}}}",
            c.equal_o, c.error_rows, c.rows, c.x_rows
        )
        .map_err(|e| e.to_string())?;
        lines.push(line);
    }
    Ok(format!("{{\n{}\n}}", lines.join(",\n")))
}

fn main() -> ExitCode {
    let written = Table::read()
        .and_then(|table| report(&table))
        .and_then(|text| writeln!(std::io::stdout(), "{text}").map_err(|e| e.to_string()));
    match written {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            // A failed write to stderr leaves the exit code as the only report.
            let _ignored = writeln!(std::io::stderr(), "{message}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Table, report};

    /// Given a malformed fixture table, parsing reports the missing header or bad row.
    #[test]
    fn malformed_fixture_tables_are_rejected() {
        assert!(Table::parse("# comment\n").is_err());
        assert!(Table::parse("function\tp\nadd\n").is_err());
    }

    /// Given a missing column, lookup returns an error instead of indexing a row.
    #[test]
    fn missing_fixture_columns_are_rejected() {
        let table = Table::parse("function\nadd\n").unwrap();
        assert_eq!(table.col("p").unwrap_err(), "exact.tsv: no column p");
    }

    /// A changed `o` value in a copy of the table fails the report and names the row;
    /// `main` turns that error into the exit code 1.
    #[test]
    fn a_changed_o_value_fails_the_report() {
        let mut table = Table::read().unwrap();
        let (cf, ce, co) = (
            table.col("function").unwrap(),
            table.col("error").unwrap(),
            table.col("o").unwrap(),
        );
        // `add` is the first function of the report, so the failure comes at once.
        let row = table
            .rows
            .iter_mut()
            .find(|r| r[cf] == "add" && r[ce] == "-")
            .unwrap();
        row[co].push('0');
        let changed = row.join("\t");
        let message = report(&table).unwrap_err();
        assert!(message.starts_with(&changed), "{message}");
    }
}
