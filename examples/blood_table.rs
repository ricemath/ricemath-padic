//! Offline reference table for the native Blood replay (`blood/check`).
//!
//! Prints one tab-separated line for each case: the function name, each input and the result.
//! An integer is a decimal number, a list uses `,` and an error is `InvalidInput:name:reason` or
//! `NoValue:reason`. No function of this crate takes a floating-point value, so no bit text is
//! needed. The example reads no file and holds no result: every result comes from the library.
//! The inputs of the lines of `tests/fixtures/exact.tsv` (inputs only) and the edge values of the
//! unit tests are listed below. After the cases come one `#count` line for each function and
//! one `#total` line.

use std::io::Write;

use ricemath_padic::arith::{add, div, inverse, mul, neg, pow, sub};
use ricemath_padic::gamma::{binomial_padic, factorial_padic, factorial_unit};
use ricemath_padic::morita_gamma;
use ricemath_padic::{
    Error, MAX_VALUATION, Padic, binomial_valuation, factorial_valuation, from_integer,
    from_rational, padic_abs, rational_valuation, valuation,
};

const FROM_INTEGER: &[(u64, i128, u32)] = &[
    (2, 1, 1),
    (2, 0, 62),
    (3, 10_000_000_000_000_000_000_000_000_000_000_000_003, 39),
    (5, -170_141_183_460_469_231_731_687_303_715_884_105_728, 26),
    (7, 170_141_183_460_469_231_731_687_303_715_884_105_727, 22),
    (11, -363, 17),
    (101, 101, 9),
    (998_244_353, -1, 1),
    (4_611_686_018_427_387_847, 0, 1),
    (2, 5, 0),
    (6, 5, 1),
];
const FROM_RATIONAL: &[(u64, i128, i128, u32)] = &[
    (2, 1, 3, 1),
    (
        2,
        170_141_183_460_469_231_731_687_303_715_884_105_727,
        -170_141_183_460_469_231_731_687_303_715_884_105_728,
        62,
    ),
    (3, 22, 21, 39),
    (5, 5, 625, 26),
    (7, 1, 3, 22),
    (
        11,
        170_141_183_460_469_231_731_687_303_715_884_105_727,
        -170_141_183_460_469_231_731_687_303_715_884_105_728,
        8,
    ),
    (101, 22, 707, 4),
    (65537, 65537, 1_407_439_309_045_765, 3),
    (4_611_686_018_427_387_847, -2, 7, 1),
    (4_611_686_018_427_387_847, 1, -1, 1),
    (2, 5, 0, 3),
    (2, 5, 3, 63),
    (6, 5, 0, 0),
];
const VALUATION: &[(u64, i128)] = &[
    (2, 1),
    (2, 123_456_789),
    (3, 147_808_829_414_345_923_316_083_210_206_383_297_601),
    (5, 170_141_183_460_469_231_731_687_303_715_884_105_727),
    (7, 85_070_591_730_234_615_865_843_651_857_942_052_864),
    (97, 97),
    (2_305_843_009_213_693_951, 1),
    (2_305_843_009_213_693_951, 123_456_789),
    (18_446_744_073_709_551_557, 123_456_789),
    (18_446_744_073_709_551_557, 123_456_789),
    (2, 0),
    (0, 12),
];
const RATIONAL_VALUATION: &[(u64, i128, i128)] = &[
    (2, 1, 1),
    (
        2,
        85_070_591_730_234_615_865_843_651_857_942_052_864,
        -2_503_155_504_993_241_601_315_571_986_085_849,
    ),
    (3, 9, 9),
    (
        3,
        -170_141_183_460_469_231_731_687_303_715_884_105_728,
        170_141_183_460_469_231_731_687_303_715_884_105_727,
    ),
    (5, 7, 125),
    (
        5,
        1_000_000_000_000_000_000_000_000_000_000,
        6_366_805_760_909_027_985_741_435_139_224_001,
    ),
    (101, -10_510_100_501, 2),
    (2_305_843_009_213_693_951, 1, 1),
    (
        2_305_843_009_213_693_951,
        1_000_000_000_000_000_000_000_000_000_000,
        6_366_805_760_909_027_985_741_435_139_224_001,
    ),
    (
        2_305_843_009_213_693_951,
        1_000_000_000_000_000_000_000_000_000_000,
        6_366_805_760_909_027_985_741_435_139_224_001,
    ),
    (2, 0, 5),
    (2, 5, 0),
    (9, 3, 1),
];
const FACTORIAL_VALUATION: &[(u64, u64)] = &[
    (2, 0),
    (2, 1_000_000_000_000_000_000),
    (3, 1000),
    (5, 5),
    (7, 1),
    (7, 18_446_744_073_709_551_615),
    (101, 2999),
    (2_305_843_009_213_693_951, 1000),
    (18_446_744_073_709_551_557, 18_446_744_073_709_551_557),
    (18_446_744_073_709_551_557, 18_446_744_073_709_551_615),
    (15, 100),
];
const BINOMIAL_VALUATION: &[(u64, u64, u64)] = &[
    (2, 10, 3),
    (2, 1_000_000_000_000_000_000, 500_000_000_000_000_000),
    (3, 1000, 1000),
    (5, 2999, 1500),
    (5, 125, 5),
    (7, 18_446_744_073_709_551_615, 9_223_372_036_854_775_808),
    (101, 1000, 0),
    (2_305_843_009_213_693_951, 10, 3),
    (
        2_305_843_009_213_693_951,
        1_000_000_000_000_000_000,
        500_000_000_000_000_000,
    ),
    (
        18_446_744_073_709_551_557,
        1_000_000_000_000_000_000,
        500_000_000_000_000_000,
    ),
    (2, 7, 9),
    (0, 5, 2),
];
const PADIC_ABS: &[(u64, i128, i128)] = &[
    (2, 1, 1),
    (
        2,
        85_070_591_730_234_615_865_843_651_857_942_052_864,
        -2_503_155_504_993_241_601_315_571_986_085_849,
    ),
    (3, 1, 1),
    (
        3,
        85_070_591_730_234_615_865_843_651_857_942_052_864,
        -2_503_155_504_993_241_601_315_571_986_085_849,
    ),
    (5, 1, 1),
    (
        5,
        85_070_591_730_234_615_865_843_651_857_942_052_864,
        -2_503_155_504_993_241_601_315_571_986_085_849,
    ),
    (101, 1, 1),
    (
        101,
        85_070_591_730_234_615_865_843_651_857_942_052_864,
        -2_503_155_504_993_241_601_315_571_986_085_849,
    ),
    (2_305_843_009_213_693_951, 1, 1),
    (2_305_843_009_213_693_951, 0, 5),
    (2, 5, 0),
    (1, 3, 1),
];

/// Inputs of `morita_gamma`: `(p, val, unit, prec)`; a zero has unit 0 and prec 0.
const MORITA_GAMMA: &[(u64, i32, u64, u32)] = &[
    (5, 0, 1, 4),
    (5, 0, 2, 4),
    (5, 0, 6, 4),
    (3, 0, 2, 4),
    (7, 1, 1, 3),
    (2, 0, 3, 2),
    (2, 0, 5, 3),
    (2, 0, 1, 1),
    (5, 2, 0, 0),
    (5, 0, 0, 0),
    (5, -1, 1, 4),
    (1_048_583, -1, 1, 1),
    (1_048_583, 0, 0, 0),
    (5, 1 << 30, 1, 1),
];
/// Inputs of `factorial_unit` and `factorial_padic`: `(p, n, prec)`.
const FACTORIAL: &[(u64, u64, u32)] = &[
    (3, 6, 3),
    (3, 0, 3),
    (2, 1000, 2),
    (2, 1000, 3),
    (5, 123_456, 4),
    (7, u64::MAX, 2),
    (4, 1, 1),
    (1_048_583, 1, 1),
    (3, 1, 0),
    (2, 1, 21),
];
/// Inputs of `binomial_padic`: `(p, n, k, prec)`.
const BINOMIAL: &[(u64, u64, u64, u32)] = &[
    (3, 6, 2, 3),
    (5, 10, 0, 2),
    (2, 1000, 500, 3),
    (7, u64::MAX, 3, 2),
    (3, 2, 6, 3),
    (4, 2, 1, 1),
    (3, 2, 1, 0),
];

/// Inputs of the arithmetic functions: `(p, val, unit, prec)`; a zero has unit 0 and prec 0.
const ARITH_VALUES: &[(u64, i32, u64, u32)] = &[
    (5, 0, 7, 4),
    (5, 0, 18, 4),
    (5, 0, 2, 4),
    (5, 1, 2, 4),
    (5, 0, 3, 4),
    (5, 2, 0, 0),
    (5, 0, 624, 4),
    (2, -2, 153, 10),
    (2, 0, 1, 3),
    (7, 0, 1, 2),
    (5, 1 << 30, 1, 1),
    (5, -(1 << 30), 1, 1),
    (5, 1, 1, 1),
    (5, 2, 1, 2),
    (5, 0, 1, 3),
];
/// Pairs of indexes into `ARITH_VALUES` for the two-argument functions.
const ARITH_PAIRS: &[(usize, usize)] = &[
    (0, 1),
    (0, 2),
    (3, 4),
    (5, 3),
    (3, 5),
    (0, 9),
    (10, 12),
    (11, 12),
    (7, 8),
    (2, 6),
];
/// Exponents of `pow`: `(index into ARITH_VALUES, e)`.
const ARITH_POW: &[(usize, i64)] = &[
    (2, 3),
    (2, 0),
    (2, -1),
    (7, 7),
    (7, -3),
    (5, 2),
    (5, 0),
    (5, -3),
    (13, (1 << 29) + 1),
    (13, 1 << 29),
    (12, i64::MIN),
    (2, i64::MIN),
    (14, i64::MAX),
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
    Error::InvalidInput {
        name: "p",
        reason: "must be a prime",
    },
    Error::InvalidInput {
        name: "prec",
        reason: "must be at least 1 with p^prec <= 2^62",
    },
    Error::InvalidInput {
        name: "prec",
        reason: "must be 0 for a zero",
    },
    Error::InvalidInput {
        name: "unit",
        reason: "must be below p^prec and not divisible by p",
    },
    Error::InvalidInput {
        name: "val",
        reason: "must be at most MAX_VALUATION in absolute value",
    },
    Error::InvalidInput {
        name: "den",
        reason: "must not be 0",
    },
    Error::NoValue {
        reason: "the valuation of 0 is infinite",
    },
    Error::NoValue {
        reason: "C(n, k) = 0 for k > n",
    },
    Error::NoValue {
        reason: "p^|v| does not fit u128",
    },
    Error::NoValue {
        reason: "p^prec is above 2^62",
    },
    Error::NoValue {
        reason: "the valuation is outside +-MAX_VALUATION",
    },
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
        Ok(x) => format!(
            "{},{},{},{}",
            x.prime(),
            x.valuation(),
            x.unit(),
            x.precision()
        ),
        Err(e) => err(e),
    }
}

fn plain<T: core::fmt::Display>(r: Result<T, Error>) -> String {
    r.map_or_else(err, |v| v.to_string())
}

fn error_text(e: Error) -> String {
    match e {
        Error::InvalidInput { name, reason } => format!("InvalidInput:{name}:{reason}"),
        Error::NoValue { reason } => format!("NoValue:{reason}"),
        _ => "Unknown".to_string(),
    }
}

fn valuation_cases(line: &mut impl FnMut(&'static str, &[String], String)) {
    for &(p, n) in VALUATION {
        line(
            "valuation",
            &[p.to_string(), n.to_string()],
            plain(valuation(p, n)),
        );
    }
    for &(p, a, b) in RATIONAL_VALUATION {
        line(
            "rational_valuation",
            &[p.to_string(), a.to_string(), b.to_string()],
            plain(rational_valuation(p, a, b)),
        );
    }
    for &(p, n) in FACTORIAL_VALUATION {
        line(
            "factorial_valuation",
            &[p.to_string(), n.to_string()],
            plain(factorial_valuation(p, n)),
        );
    }
    for &(p, n, k) in BINOMIAL_VALUATION {
        line(
            "binomial_valuation",
            &[p.to_string(), n.to_string(), k.to_string()],
            plain(binomial_valuation(p, n, k)),
        );
    }
}

fn gamma_cases(line: &mut impl FnMut(&'static str, &[String], String)) {
    for &(p, v, u, k) in MORITA_GAMMA {
        let r = Padic::new(p, v, u, k).map_or_else(err, |x| padic(morita_gamma(&x)));
        line(
            "morita_gamma",
            &[p.to_string(), v.to_string(), u.to_string(), k.to_string()],
            r,
        );
    }
    for &(p, n, k) in FACTORIAL {
        let inputs = [p.to_string(), n.to_string(), k.to_string()];
        line("factorial_unit", &inputs, padic(factorial_unit(p, n, k)));
        line("factorial_padic", &inputs, padic(factorial_padic(p, n, k)));
    }
    for &(p, n, k, prec) in BINOMIAL {
        line(
            "binomial_padic",
            &[
                p.to_string(),
                n.to_string(),
                k.to_string(),
                prec.to_string(),
            ],
            padic(binomial_padic(p, n, k, prec)),
        );
    }
}

type Binary = fn(&Padic, &Padic) -> Result<Padic, Error>;

fn value_inputs(x: (u64, i32, u64, u32)) -> [String; 4] {
    [
        x.0.to_string(),
        x.1.to_string(),
        x.2.to_string(),
        x.3.to_string(),
    ]
}

fn arith_cases(line: &mut impl FnMut(&'static str, &[String], String)) {
    let make = |x: (u64, i32, u64, u32)| Padic::new(x.0, x.1, x.2, x.3);
    let binary: [(&'static str, Binary); 4] =
        [("add", add), ("sub", sub), ("mul", mul), ("div", div)];
    for &(i, j) in ARITH_PAIRS {
        let (Some(&x), Some(&y)) = (ARITH_VALUES.get(i), ARITH_VALUES.get(j)) else {
            continue;
        };
        let mut inputs = value_inputs(x).to_vec();
        inputs.extend(value_inputs(y));
        for &(name, f) in &binary {
            let r = match (make(x), make(y)) {
                (Ok(a), Ok(b)) => padic(f(&a, &b)),
                (Err(e), _) | (_, Err(e)) => err(e),
            };
            line(name, &inputs, r);
        }
    }
    for &x in ARITH_VALUES {
        let Ok(a) = make(x) else { continue };
        line("neg", &value_inputs(x), padic(Ok(neg(&a))));
        line("inverse", &value_inputs(x), padic(inverse(&a)));
    }
    for &(i, e) in ARITH_POW {
        let Some(&x) = ARITH_VALUES.get(i) else {
            continue;
        };
        let mut inputs = value_inputs(x).to_vec();
        inputs.push(e.to_string());
        let r = make(x).map_or_else(err, |a| padic(pow(&a, e)));
        line("pow", &inputs, r);
    }
}

fn main() {
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    let mut counts: Vec<(&str, usize)> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    let mut line = |name: &'static str, inputs: &[String], result: String| {
        let text = format!("{name}\t{}\t{result}", inputs.join("\t"));
        // A repeated case adds nothing: print each line once.
        if seen.contains(&text) {
            return;
        }
        let _ = writeln!(out, "{text}");
        seen.push(text);
        match counts.iter_mut().find(|c| c.0 == name) {
            Some(c) => c.1 += 1,
            None => counts.push((name, 1)),
        }
    };
    for &(p, v, u, k) in PADIC_NEW {
        let r = padic(Padic::new(p, v, u, k));
        line(
            "Padic_new",
            &[p.to_string(), v.to_string(), u.to_string(), k.to_string()],
            r,
        );
    }
    for &(p, a) in PADIC_ZERO {
        line(
            "Padic_zero",
            &[p.to_string(), a.to_string()],
            padic(Padic::zero(p, a)),
        );
    }
    for &(p, n, k) in FROM_INTEGER {
        line(
            "from_integer",
            &[p.to_string(), n.to_string(), k.to_string()],
            padic(from_integer(p, n, k)),
        );
    }
    for &(p, a, b, k) in FROM_RATIONAL {
        let r = padic(from_rational(p, a, b, k));
        line(
            "from_rational",
            &[p.to_string(), a.to_string(), b.to_string(), k.to_string()],
            r,
        );
    }
    valuation_cases(&mut line);
    for &(p, a, b) in PADIC_ABS {
        let r = padic_abs(p, a, b).map_or_else(err, |(n, d)| format!("{n},{d}"));
        line(
            "padic_abs",
            &[p.to_string(), a.to_string(), b.to_string()],
            r,
        );
    }
    gamma_cases(&mut line);
    arith_cases(&mut line);
    for &e in ERRORS {
        let text = error_text(e);
        line("Error_display", &[text], e.to_string());
    }
    let total: usize = counts.iter().map(|c| c.1).sum();
    for (name, n) in &counts {
        let _ = writeln!(out, "#count\t{name}\t{n}");
    }
    let _ = writeln!(out, "#total\t{total}");
}
