//! Native replay of every fixture row through `call`; prints one `R` line per row and `END <count>`.
//! Line: R, type, function number, case, argument bits, result bits, status, detail field or `-`.
use std::io::{self, Write};

use ricemath_padic_capi as c;
use ricemath_padic_wasm::{FUNCTION_NAMES, Fault, call};

/// Per file: type, text, has case column, argument columns, error column.
type Src = (&'static str, &'static str, bool, &'static [usize], usize);
const FILES: [Src; 10] = [
    (
        "exact",
        include_str!("../../tests/fixtures/exact.tsv"),
        true,
        &[3],
        4,
    ),
    (
        "factorial",
        include_str!("../../tests/data/factorial.tsv"),
        false,
        &[2, 3, 4],
        5,
    ),
    (
        "general_hensel",
        include_str!("../../tests/data/general_hensel.tsv"),
        true,
        &[4, 5, 6, 3],
        7,
    ),
    (
        "hilbert",
        include_str!("../../tests/data/hilbert.tsv"),
        true,
        &[3],
        4,
    ),
    (
        "mahler",
        include_str!("../../tests/data/mahler.tsv"),
        true,
        &[4],
        5,
    ),
    (
        "newton",
        include_str!("../../tests/data/newton.tsv"),
        true,
        &[3],
        5,
    ),
    (
        "nth_root",
        include_str!("../../tests/data/nth_root.tsv"),
        true,
        &[3, 4],
        5,
    ),
    (
        "quadratic_form",
        include_str!("../../tests/data/quadratic_form.tsv"),
        false,
        &[2],
        3,
    ),
    (
        "roots_in_zp",
        include_str!("../../tests/data/roots_in_zp.tsv"),
        true,
        &[4, 3],
        6,
    ),
    (
        "unit_power",
        include_str!("../../tests/data/unit_power.tsv"),
        true,
        &[3, 4],
        5,
    ),
];

/// Argument layout per function name: p prime, u u64, i i64, j i128, s small number, v p-adic,
/// x skipped field; a capital letter takes all remaining fields.
fn layout(name: &str) -> &'static str {
    match name {
        "add" | "sub" | "mul" | "div" | "unit_power" | "hilbert_symbol" => "vv",
        "pow" => "vi",
        "teichmuller" => "pus",
        "from_integer" => "pjs",
        "from_rational" => "pjjs",
        "valuation" => "pj",
        "factorial_valuation" => "pu",
        "nth_root_count" => "pxu",
        "rational_valuation" | "padic_abs" => "pjj",
        "binomial_valuation" => "puu",
        "digits" => "vx",
        "from_digits" => "psU",
        "roots_mod_p" => "pxI",
        "hensel_lift" => "pusI",
        "simple_roots" => "psxI",
        "mahler_coefficients"
        | "mahler_values"
        | "form_discriminant"
        | "hasse_invariant"
        | "is_isotropic" => "V",
        "hensel_lift_general" => "pussI",
        "newton_polygon" | "root_valuations" => "pI",
        "roots_in_zp" => "psI",
        "factorial_unit" | "factorial_padic" => "puxs",
        "binomial_padic" => "puus",
        "principal_root" | "is_nth_power" | "nth_root" => "vu",
        _ => "v",
    }
}

fn fail(text: &str) -> ! {
    let _ = writeln!(io::stderr().lock(), "fixture_results: {text}");
    std::process::exit(1)
}
fn num<T: core::str::FromStr>(s: &str) -> T {
    s.parse()
        .unwrap_or_else(|_| fail(&format!("bad number {s:?}")))
}
fn bits(n: i64) -> f64 {
    f64::from_bits(u64::from_ne_bytes(n.to_ne_bytes()))
}
fn push_value(out: &mut Vec<f64>, p: u64, s: &str) {
    let (body, q) = s.split_once('@').map_or((s, p), |(b, q)| (b, num(q)));
    let f: Vec<&str> = body.split(':').collect();
    let [val, unit, prec] = f.as_slice() else {
        fail(&format!("bad value {s:?}"));
    };
    out.extend([
        f64::from_bits(q),
        f64::from_bits(num(unit)),
        f64::from(num::<i32>(val)),
        f64::from(num::<u32>(prec)),
    ]);
}
fn encode(name: &str, p: u64, fields: &[&str]) -> Vec<f64> {
    let mut out = Vec::new();
    let mut rest = fields.iter();
    for t in layout(name).chars() {
        if t.is_ascii_uppercase() {
            for s in rest.by_ref() {
                match t {
                    'U' => out.push(f64::from_bits(num(s))),
                    'I' => out.push(bits(num(s))),
                    _ => push_value(&mut out, p, s),
                }
            }
            continue;
        }
        if t == 'p' {
            out.push(f64::from_bits(p));
            continue;
        }
        let s = *rest
            .next()
            .unwrap_or_else(|| fail(&format!("{name}: missing argument")));
        match t {
            'u' => out.push(f64::from_bits(num(s))),
            'i' => out.push(bits(num(s))),
            's' => out.push(num::<f64>(s)),
            'j' => {
                let v = c::int128_from_i128(num(s));
                out.extend([f64::from_bits(v.lo), f64::from_bits(v.hi)]);
            }
            'v' => push_value(&mut out, p, s),
            _ => {}
        }
    }
    out
}
fn hex(v: &[f64]) -> String {
    if v.is_empty() {
        return "-".into();
    }
    v.iter()
        .map(|x| format!("{:016x}", x.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}

fn column<'a>(columns: &[&'a str], index: usize) -> &'a str {
    columns
        .get(index)
        .copied()
        .unwrap_or_else(|| fail("missing column"))
}

fn main() -> io::Result<()> {
    let mut stdout = io::stdout().lock();
    let mut count = 0_usize;
    for (kind, text, has_case, arg_cols, err_col) in FILES {
        let mut named = false;
        for line in text
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let col: Vec<&str> = line.split('\t').collect();
            if column(&col, 0) == "function" && !named {
                named = true;
                continue;
            }
            let name = column(&col, 0);
            let Some(number) = FUNCTION_NAMES.iter().position(|n| n.to_str() == Ok(name)) else {
                fail(&format!("{kind}: unknown function {name}"))
            };
            let p: u64 = num(column(&col, if has_case { 2 } else { 1 }));
            let case = if has_case { column(&col, 1) } else { "-" };
            let fields: Vec<&str> = arg_cols
                .iter()
                .flat_map(|&i| column(&col, i).split(';'))
                .filter(|s| !matches!(*s, "-" | ""))
                .collect();
            let args = encode(name, p, &fields);
            let mut out = Vec::new();
            let (status, field) = match call(u32::try_from(number).unwrap_or(0), &args, &mut out) {
                Ok(()) => (0, "-".to_string()),
                Err(Fault::BadCall(r)) => fail(&format!("{kind} {name} case {case}: BadCall {r}")),
                Err(Fault::Core(e)) => {
                    let d = e.detail();
                    let f: Vec<u8> = d
                        .field
                        .iter()
                        .take_while(|b| **b != 0)
                        .map(|b| u8::from_ne_bytes(b.to_ne_bytes()))
                        .collect();
                    let f = String::from_utf8_lossy(&f).into_owned();
                    (d.code, if f.is_empty() { "-".to_string() } else { f })
                }
            };
            let want = column(&col, err_col);
            let ok = match (want, status) {
                ("InvalidInput:out", _) => true, // the module has fixed output buffers: no caller size
                ("-", s) => s == 0,
                ("NoValue", s) => s & 255 == 2,
                (w, s) => w
                    .strip_prefix("InvalidInput:")
                    .is_some_and(|n| s & 255 == 1 && n == field),
            };
            if !ok {
                fail(&format!(
                    "{kind} {name} case {case}: expected {want}, got status {status} field {field}"
                ));
            }
            writeln!(
                stdout,
                "R\t{kind}\t{number}\t{case}\t{}\t{}\t{status}\t{field}",
                hex(&args),
                hex(&out)
            )?;
            count += 1;
        }
    }
    writeln!(stdout, "END {count}")
}
