//! Offline reference table for the native Blood replay (`blood/check`).
//!
//! Prints one tab-separated line for each case: the function name, each input and the result.
//! An integer is a decimal number, a list uses `,` and an error is `InvalidInput:name:reason` or
//! `NoValue:reason`. No function of this crate takes a floating-point value, so no bit text is
//! needed. The example reads no file and holds no result: every result comes from the library.
//! The inputs of the lines of `tests/fixtures/exact.tsv` (inputs only) and the edge values of the
//! unit tests are listed below. After the cases come one `#count` line for each function and
//! one `#total` line.

use ricemath_padic::{
    Error, MAX_VALUATION, Padic, binomial_valuation, factorial_valuation, from_integer,
    from_rational, padic_abs, rational_valuation, valuation,
};

const FROM_INTEGER: &[(u64, i128, u32)] = &[
    (2, 1, 1),
    (2, 0, 62),
    (3, 10000000000000000000000000000000000003, 39),
    (5, -170141183460469231731687303715884105728, 26),
    (7, 170141183460469231731687303715884105727, 22),
    (11, -363, 17),
    (101, 101, 9),
    (998244353, -1, 1),
    (4611686018427387847, 0, 1),
    (2, 5, 0),
    (6, 5, 1),
];
const FROM_RATIONAL: &[(u64, i128, i128, u32)] = &[
    (2, 1, 3, 1),
    (2, 170141183460469231731687303715884105727, -170141183460469231731687303715884105728, 62),
    (3, 22, 21, 39),
    (5, 5, 625, 26),
    (7, 1, 3, 22),
    (11, 170141183460469231731687303715884105727, -170141183460469231731687303715884105728, 8),
    (101, 22, 707, 4),
    (65537, 65537, 1407439309045765, 3),
    (4611686018427387847, -2, 7, 1),
    (4611686018427387847, 1, -1, 1),
    (2, 5, 0, 3),
    (2, 5, 3, 63),
    (6, 5, 0, 0),
];
const VALUATION: &[(u64, i128)] = &[
    (2, 1),
    (2, 123456789),
    (3, 147808829414345923316083210206383297601),
    (5, 170141183460469231731687303715884105727),
    (7, 85070591730234615865843651857942052864),
    (97, 97),
    (2305843009213693951, 1),
    (2305843009213693951, 123456789),
    (18446744073709551557, 123456789),
    (18446744073709551557, 123456789),
    (2, 0),
    (0, 12),
];
const RATIONAL_VALUATION: &[(u64, i128, i128)] = &[
    (2, 1, 1),
    (2, 85070591730234615865843651857942052864, -2503155504993241601315571986085849),
    (3, 9, 9),
    (3, -170141183460469231731687303715884105728, 170141183460469231731687303715884105727),
    (5, 7, 125),
    (5, 1000000000000000000000000000000, 6366805760909027985741435139224001),
    (101, -10510100501, 2),
    (2305843009213693951, 1, 1),
    (2305843009213693951, 1000000000000000000000000000000, 6366805760909027985741435139224001),
    (2305843009213693951, 1000000000000000000000000000000, 6366805760909027985741435139224001),
    (2, 0, 5),
    (2, 5, 0),
    (9, 3, 1),
];
const FACTORIAL_VALUATION: &[(u64, u64)] = &[
    (2, 0),
    (2, 1000000000000000000),
    (3, 1000),
    (5, 5),
    (7, 1),
    (7, 18446744073709551615),
    (101, 2999),
    (2305843009213693951, 1000),
    (18446744073709551557, 18446744073709551557),
    (18446744073709551557, 18446744073709551615),
    (15, 100),
];
const BINOMIAL_VALUATION: &[(u64, u64, u64)] = &[
    (2, 10, 3),
    (2, 1000000000000000000, 500000000000000000),
    (3, 1000, 1000),
    (5, 2999, 1500),
    (5, 125, 5),
    (7, 18446744073709551615, 9223372036854775808),
    (101, 1000, 0),
    (2305843009213693951, 10, 3),
    (2305843009213693951, 1000000000000000000, 500000000000000000),
    (18446744073709551557, 1000000000000000000, 500000000000000000),
    (2, 7, 9),
    (0, 5, 2),
];
const PADIC_ABS: &[(u64, i128, i128)] = &[
    (2, 1, 1),
    (2, 85070591730234615865843651857942052864, -2503155504993241601315571986085849),
    (3, 1, 1),
    (3, 85070591730234615865843651857942052864, -2503155504993241601315571986085849),
    (5, 1, 1),
    (5, 85070591730234615865843651857942052864, -2503155504993241601315571986085849),
    (101, 1, 1),
    (101, 85070591730234615865843651857942052864, -2503155504993241601315571986085849),
    (2305843009213693951, 1, 1),
    (2305843009213693951, 0, 5),
    (2, 5, 0),
    (1, 3, 1),
];

/// The edge inputs of the unit tests of `Padic::new`: `(p, val, unit, prec)`.
const PADIC_NEW: &[(u64, i32, u64, u32)] = &[
    (5, 0, 1, 1),
    (7, -2, 48, 2),
    (4, 0, 1, 1),
    (5, MAX_VALUATION + 1, 1, 1),
    (5, -MAX_VALUATION, 1, 1),
    (5, i32::MIN, 1, 1),
    (5, 0, 0, 1),
    (5, 0, 1, 0),
    (2, 0, 1, 63),
    (2, 0, 1, 62),
    (5, 0, 25, 2),
    (5, 0, 10, 3),
    (5, 3, 0, 0),
];

/// The edge inputs of `Padic::zero`: `(p, absolute_precision)`.
const PADIC_ZERO: &[(u64, i32)] = &[
    (7, -3),
    (5, 0),
    (5, MAX_VALUATION),
    (5, MAX_VALUATION + 1),
    (6, 1),
];

/// One value of each kind of the error type, with its reason text.
const ERRORS: &[Error] = &[
    Error::InvalidInput { name: "p", reason: "must be a prime" },
    Error::InvalidInput { name: "prec", reason: "must be at least 1 with p^prec <= 2^62" },
    Error::InvalidInput { name: "prec", reason: "must be 0 for a zero" },
    Error::InvalidInput { name: "unit", reason: "must be below p^prec and not divisible by p" },
    Error::InvalidInput { name: "val", reason: "must be at most MAX_VALUATION in absolute value" },
    Error::InvalidInput { name: "den", reason: "must not be 0" },
    Error::NoValue { reason: "the valuation of 0 is infinite" },
    Error::NoValue { reason: "C(n, k) = 0 for k > n" },
    Error::NoValue { reason: "p^|v| does not fit u128" },
    Error::NoValue { reason: "p^prec is above 2^62" },
    Error::NoValue { reason: "the valuation is outside +-MAX_VALUATION" },
];

fn err(e: Error) -> String {
    match e {
        Error::InvalidInput { name, reason } => format!("InvalidInput:{name}:{reason}"),
        Error::NoValue { reason } => format!("NoValue:{reason}"),
        _ => "Unknown".to_string(),
    }
}

fn padic(r: Result<Padic, Error>) -> String {
    match r {
        Ok(x) => format!("{},{},{},{}", x.prime(), x.valuation(), x.unit(), x.precision()),
        Err(e) => err(e),
    }
}

fn plain<T: core::fmt::Display>(r: Result<T, Error>) -> String {
    r.map_or_else(err, |v| v.to_string())
}

fn main() {
    let mut counts: Vec<(&str, usize)> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    let mut line = |name: &'static str, inputs: &[String], result: String| {
        let text = format!("{name}\t{}\t{result}", inputs.join("\t"));
        // A repeated case adds nothing: print each line once.
        if seen.contains(&text) {
            return;
        }
        println!("{text}");
        seen.push(text);
        match counts.iter_mut().find(|c| c.0 == name) {
            Some(c) => c.1 += 1,
            None => counts.push((name, 1)),
        }
    };
    for &(p, v, u, k) in PADIC_NEW {
        let r = padic(Padic::new(p, v, u, k));
        line("Padic_new", &[p.to_string(), v.to_string(), u.to_string(), k.to_string()], r);
    }
    for &(p, a) in PADIC_ZERO {
        line("Padic_zero", &[p.to_string(), a.to_string()], padic(Padic::zero(p, a)));
    }
    for &(p, n, k) in FROM_INTEGER {
        line("from_integer", &[p.to_string(), n.to_string(), k.to_string()], padic(from_integer(p, n, k)));
    }
    for &(p, a, b, k) in FROM_RATIONAL {
        let r = padic(from_rational(p, a, b, k));
        line("from_rational", &[p.to_string(), a.to_string(), b.to_string(), k.to_string()], r);
    }
    for &(p, n) in VALUATION {
        line("valuation", &[p.to_string(), n.to_string()], plain(valuation(p, n)));
    }
    for &(p, a, b) in RATIONAL_VALUATION {
        line("rational_valuation", &[p.to_string(), a.to_string(), b.to_string()], plain(rational_valuation(p, a, b)));
    }
    for &(p, n) in FACTORIAL_VALUATION {
        line("factorial_valuation", &[p.to_string(), n.to_string()], plain(factorial_valuation(p, n)));
    }
    for &(p, n, k) in BINOMIAL_VALUATION {
        line("binomial_valuation", &[p.to_string(), n.to_string(), k.to_string()], plain(binomial_valuation(p, n, k)));
    }
    for &(p, a, b) in PADIC_ABS {
        let r = padic_abs(p, a, b).map_or_else(err, |(n, d)| format!("{n},{d}"));
        line("padic_abs", &[p.to_string(), a.to_string(), b.to_string()], r);
    }
    for &e in ERRORS {
        let text = match e {
            Error::InvalidInput { name, reason } => format!("InvalidInput:{name}:{reason}"),
            Error::NoValue { reason } => format!("NoValue:{reason}"),
            _ => "Unknown".to_string(),
        };
        line("Error_display", &[text], e.to_string());
    }
    let total: usize = counts.iter().map(|c| c.1).sum();
    for (name, n) in &counts {
        println!("#count\t{name}\t{n}");
    }
    println!("#total\t{total}");
}
