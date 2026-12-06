//! Exact C/core replay, boundary validation, and stateless concurrent calls.
#[cfg(test)]
mod replay {
    use core::{ffi::c_char, ptr};
    use ricemath_padic::{Error, Padic, arith, convert, expansion, gamma, hensel, logexp, roots};
    use ricemath_padic_capi::*;
    use std::collections::BTreeMap;

    #[derive(Clone, Debug)]
    struct Row<'a> {
        function: &'a str,
        case: &'a str,
        p: u64,
        args: &'a str,
        error: &'a str,
    }
    fn rows() -> Vec<Row<'static>> {
        let mut lines = include_str!("../../tests/fixtures/exact.tsv")
            .lines()
            .filter(|l| !l.starts_with('#'));
        let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
        let col = |name| columns.iter().position(|c| *c == name).unwrap();
        lines
            .map(|line| {
                let cells: Vec<_> = line.split('\t').collect();
                assert_eq!(cells.len(), columns.len());
                Row {
                    function: cells[col("function")],
                    case: cells[col("case")],
                    p: parse(cells[col("p")]),
                    args: cells[col("args")],
                    error: cells[col("error")],
                }
            })
            .collect()
    }
    fn parse<T: core::str::FromStr>(s: &str) -> T
    where
        T::Err: core::fmt::Debug,
    {
        s.parse().unwrap()
    }

    const VALUE: RmPadicValue = RmPadicValue {
        p: 97,
        val: -99,
        unit: 99,
        prec: 99,
    };
    const BITS: RmPadicInt128 = RmPadicInt128 { lo: 99, hi: 99 };
    fn detail(marker: i32) -> RmPadicErrorDetail {
        RmPadicErrorDetail {
            code: marker,
            set: marker.unsigned_abs(),
            expected: u64::from(marker.unsigned_abs()),
            found: 99 * u64::from(marker.unsigned_abs()),
            index: u64::from(marker.unsigned_abs()),
            expected_value: f64::from(marker),
            found_value: f64::from(marker),
            field: [c_char::try_from(marker).unwrap(); 32],
            reason: [c_char::try_from(marker).unwrap(); 128],
        }
    }
    fn value(p: u64, text: &str) -> RmPadicValue {
        let (body, q) = text
            .split_once('@')
            .map_or((text, p), |(b, q)| (b, parse(q)));
        let parts: Vec<_> = body.split(':').collect();
        RmPadicValue {
            p: q,
            val: parse(parts[0]),
            unit: parse(parts[1]),
            prec: parse(parts[2]),
        }
    }
    #[derive(Debug, PartialEq)]
    struct Seen {
        code: i32,
        output: String,
        detail: RmPadicErrorDetail,
    }
    struct Check {
        seen: Seen,
        good: bool,
        error: bool,
    }
    fn compare<T: Clone + PartialEq + core::fmt::Debug>(
        expected_result: Result<T, Error>,
        inputs: &[&str],
        marker: &T,
        mut call: impl FnMut(&mut T, *mut RmPadicErrorDetail) -> i32,
    ) -> Check {
        let mut output = marker.clone();
        let mut d = detail(99);
        let code = call(&mut output, &raw mut d);
        let error = expected_result.is_err();
        let good = match expected_result {
            Ok(expected) => code == 0 && output == expected && d == detail(0),
            Err(e) => {
                let mut fresh = marker.clone();
                let null_code = call(&mut fresh, ptr::null_mut());
                code == error_code(&e, inputs)
                    && &output == marker
                    && d == fault_of(&e, inputs).detail()
                    && null_code == code
                    && &fresh == marker
            }
        };
        Check {
            seen: Seen {
                code,
                output: format!("{output:?}"),
                detail: d,
            },
            good,
            error,
        }
    }
    fn array<T: Clone>(
        marker: T,
        len: usize,
        f: impl FnOnce(&mut [T]) -> Result<usize, Error>,
    ) -> Result<(Vec<T>, usize), Error> {
        let mut out = vec![marker; len];
        let n = f(&mut out)?;
        Ok((out, n))
    }
    macro_rules! check {
    ($core:expr; [$($name:literal),*]; $marker:expr; |$o:ident, $d:ident| $call:expr) => {
        compare($core, &[$($name),*], &$marker, |$o, $d| {
            // SAFETY: Each pointer refers to distinct live storage with the stated capacity.
            unsafe { $call }
        })
    };
}
    // Keep the complete function table and the paired core/C calls together.
    #[rustfmt::skip]
    fn run(row: &Row<'_>) -> Check {
        let p = row.p;
        let a: Vec<_> = row.args.split(';').filter(|s| *s != "-").collect();
        let v = |i| value(p, a[i]);
        let x = |i| padic_of(&v(i)).unwrap();
        let i = |n| parse::<i128>(a[n]);
        let u = |n| parse::<u64>(a[n]);
        let r = |n| parse::<u32>(a[n]);
        let bits = |n| int128_from_i128(i(n));
        let cs = |n| a[n..].iter().map(|s| parse::<i64>(s)).collect::<Vec<_>>();
        macro_rules! unary { ($core:expr, $c:ident) => { check!($core.map(|x| value_of(&x));
                ["x", "out"]; VALUE;
                |o, d| $c(&v(0), o, d)) }; }
        macro_rules! binary { ($core:path, $c:ident) => { check!($core(&x(0), &x(1)).map(|x| value_of(&x));
                ["a", "b", "out"]; VALUE;
                |o, d| $c(&v(0), &v(1), o, d)) }; }
        match row.function {
            "add" => binary!(arith::add, rm_padic_add),
            "sub" => binary!(arith::sub, rm_padic_sub),
            "mul" => binary!(arith::mul, rm_padic_mul),
            "div" => binary!(arith::div, rm_padic_div),
            "neg" => unary!(Ok::<_, Error>(arith::neg(&x(0))), rm_padic_neg),
            "inverse" => unary!(arith::inverse(&x(0)), rm_padic_inverse),
            "sqrt" => unary!(roots::sqrt(&x(0)), rm_padic_sqrt),
            "log" => unary!(logexp::log(&x(0)), rm_padic_log),
            "exp" => unary!(logexp::exp(&x(0)), rm_padic_exp),
            "morita_gamma" => unary!(gamma::morita_gamma(&x(0)), rm_padic_morita_gamma),
            "pow" => check!(arith::pow(&x(0), parse(a[1])).map(|x| value_of(&x));
                ["x", "e", "out"]; VALUE;
                |o, d| rm_padic_pow(&v(0), parse(a[1]), o, d)),
            "is_square" => check!(roots::is_square(&x(0)).map(i32::from);
                ["x", "out"]; 99;
                |o, d| rm_padic_is_square(&v(0), o, d)),
            "teichmuller" => check!(roots::teichmuller(p, u(0), r(1)).map(|x| value_of(&x));
                ["p", "a", "prec", "out"]; VALUE;
                |o, d| rm_padic_teichmuller(p, u(0), r(1), o, d)),
            "from_integer" => check!(convert::from_integer(p, i(0), r(1)).map(|x| value_of(&x));
                ["p", "n", "prec", "out"]; VALUE;
                |o, d| rm_padic_from_integer(p, &bits(0), r(1), o, d)),
            "from_rational" => check!(convert::from_rational(p, i(0), i(1), r(2)).map(|x| value_of(&x));
                ["p", "num", "den", "prec", "out"]; VALUE;
                |o, d| rm_padic_from_rational(p, &bits(0), &bits(1), r(2), o, d)),
            "valuation" => check!(ricemath_padic::valuation::valuation(p, i(0));
                ["p", "n", "out"]; 99;
                |o, d| rm_padic_valuation(p, &bits(0), o, d)),
            "rational_valuation" => check!(ricemath_padic::valuation::rational_valuation(p, i(0), i(1));
                ["p", "num", "den", "out"]; 99;
                |o, d| rm_padic_rational_valuation(p, &bits(0), &bits(1), o, d)),
            "factorial_valuation" => check!(ricemath_padic::valuation::factorial_valuation(p, u(0));
                ["p", "n", "out"]; 99;
                |o, d| rm_padic_factorial_valuation(p, u(0), o, d)),
            "binomial_valuation" => check!(ricemath_padic::valuation::binomial_valuation(p, u(0), u(1));
                ["p", "n", "k", "out"]; 99;
                |o, d| rm_padic_binomial_valuation(p, u(0), u(1), o, d)),
            "padic_abs" => check!(ricemath_padic::valuation::padic_abs(p, i(0), i(1)).map(|(n, d)| (int128_from_u128(n), int128_from_u128(d)));
                ["p", "num", "den", "out_num", "out_den"]; (BITS, BITS);
                |o, d| rm_padic_padic_abs(p, &bits(0), &bits(1), &raw mut o.0, &raw mut o.1, d)),
            "to_rational" => check!(expansion::to_rational(&x(0)).map(|(n, d)| (int128_from_i128(n), int128_from_i128(d)));
                ["x", "out_num", "out_den"]; (BITS, BITS);
                |o, d| rm_padic_to_rational(&v(0), &raw mut o.0, &raw mut o.1, d)),
            "digits" => { let len = parse(a[1]); check!(array(99, len, |out| expansion::digits(&x(0), out));
                ["x", "out", "out_len", "count"]; (vec![99;len], 99);
                |o, d| rm_padic_digits(&v(0), o.0.as_mut_ptr(), len, &raw mut o.1, d)) }
            "from_digits" => { let ds: Vec<u64> = a[1..].iter().map(|s| parse(s)).collect(); check!(expansion::from_digits(p, parse(a[0]), &ds).map(|x| value_of(&x));
                ["p", "val", "digits", "digits_len", "out"]; VALUE;
                |o, d| rm_padic_from_digits(p, parse(a[0]), ds.as_ptr(), ds.len(), o, d)) }
            "roots_mod_p" => { let (len, c) = (parse(a[0]), cs(1)); check!(array(99, len, |out| hensel::roots_mod_p(p, &c, out));
                ["p", "coeffs", "coeffs_len", "out", "out_len", "count"]; (vec![99;len], 99);
                |o, d| rm_padic_roots_mod_p(p, c.as_ptr(), c.len(), o.0.as_mut_ptr(), len, &raw mut o.1, d)) }
            "hensel_lift" => { let c = cs(2); check!(hensel::hensel_lift(p, &c, u(0), r(1)).map(|x| value_of(&x));
                ["p", "coeffs", "coeffs_len", "a0", "prec", "out"]; VALUE;
                |o, d| rm_padic_hensel_lift(p, c.as_ptr(), c.len(), u(0), r(1), o, d)) }
            "simple_roots" => { let (len, c) = (parse(a[1]), cs(2)); let expected = array(Padic::zero(2, 0).unwrap(), len, |out| hensel::simple_roots(p, &c, r(0), out)).map(|(out, n)| (out.iter().enumerate().map(|(i, x)| if i < n {value_of(x)} else {VALUE}).collect(), n)); check!(expected;
                ["p", "coeffs", "coeffs_len", "prec", "out", "out_len", "count"]; (vec![VALUE;len], 99);
                |o, d| rm_padic_simple_roots(p, c.as_ptr(), c.len(), r(0), o.0.as_mut_ptr(), len, &raw mut o.1, d)) }
            name => panic!("unknown fixture function {name}"),
        }
    }

    // Given every fixture row, when C and core run, then values, errors and details agree.
    #[test]
    fn replay_exact() {
        let rows = rows();
        let mut counts = BTreeMap::new();
        let mut errors = 0;
        let mut failures = Vec::new();
        let results = std::thread::scope(|scope| {
            let workers: Vec<_> = (0..2)
                .map(|parity| {
                    let rows = &rows;
                    scope.spawn(move || {
                        rows.iter()
                            .skip(parity)
                            .step_by(2)
                            .map(|row| (row, run(row)))
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            workers
                .into_iter()
                .flat_map(|worker| worker.join().unwrap())
                .collect::<Vec<_>>()
        });
        for (row, result) in results {
            *counts.entry(row.function).or_insert(0) += 1;
            errors += usize::from(result.error);
            if !result.good && failures.len() < 20 {
                failures.push(format!(
                    "{} case={} p={} args={}: {:?}",
                    row.function, row.case, row.p, row.args, result.seen
                ));
            }
            assert_eq!(result.error, row.error != "-", "{row:?}");
        }
        eprintln!(
            "{} replayed rows, {errors} error rows; counts: {counts:?}",
            rows.len()
        );
        assert!(failures.is_empty(), "{}", failures.join("\n"));
        assert_eq!((rows.len(), errors, counts.len()), (4313, 967, 26));
    }

    // Given a sequential baseline, when four threads repeat it, then all call bits agree.
    #[test]
    fn stateless_threads() {
        let rows: Vec<_> = rows()
            .into_iter()
            .filter(|r| {
                ["add", "pow", "sqrt", "digits", "hensel_lift", "to_rational"].contains(&r.function)
            })
            .collect();
        assert!(rows.iter().any(|r| r.error != "-"));
        let baseline: Vec<_> = rows.iter().map(|r| run(r).seen).collect();
        std::thread::scope(|scope| {
            for start in 0..4 {
                let (rows, baseline) = (&rows, &baseline);
                scope.spawn(move || {
                    for _ in 0..3 {
                        for offset in 0..rows.len() {
                            let n = (start * rows.len() / 4 + offset) % rows.len();
                            assert_eq!(run(&rows[n]).seen, baseline[n], "{:?}", rows[n]);
                        }
                    }
                });
            }
        });
    }
    fn boundary<T: Clone + PartialEq + core::fmt::Debug>(
        marker: &T,
        expected: RmPadicErrorDetail,
        mut call: impl FnMut(&mut T, *mut RmPadicErrorDetail) -> i32,
    ) {
        let mut output = marker.clone();
        let mut d = detail(99);
        assert_eq!(call(&mut output, &raw mut d), expected.code);
        assert_eq!(d, expected);
        assert_eq!(&output, marker);
        let mut fresh = marker.clone();
        assert_eq!(call(&mut fresh, ptr::null_mut()), expected.code);
        assert_eq!(&fresh, marker);
    }
    // Given invalid normal forms, when add/neg convert them, then fields and argument codes survive.
    #[test]
    fn invalid_values() {
        let good = value(5, "0:1:2");
        for bad in [
            RmPadicValue { p: 4, ..good },
            RmPadicValue { unit: 5, ..good },
            RmPadicValue { unit: 25, ..good },
            RmPadicValue { prec: 0, ..good },
        ] {
            let error = padic_of(&bad).unwrap_err();
            for position in 1..=2 {
                let mut expected = fault_of(&error, &[]).detail();
                expected.code = RM_PADIC_INVALID_INPUT + 256 * position;
                let (a, b) = if position == 1 {
                    (bad, good)
                } else {
                    (good, bad)
                };
                boundary(&VALUE, expected, |out, d| {
                    // SAFETY: Inputs, output and optional detail use distinct valid local storage.
                    unsafe { rm_padic_add(&raw const a, &raw const b, out, d) }
                });
            }
            let mut expected = fault_of(&error, &[]).detail();
            expected.code = RM_PADIC_INVALID_INPUT + 256;
            boundary(&VALUE, expected, |out, d| {
                // SAFETY: Input, output and optional detail use distinct valid local storage.
                unsafe { rm_padic_neg(&raw const bad, out, d) }
            });
        }
    }
    macro_rules! null_array {
        ($field:literal, $position:expr; $marker:expr; |$o:ident,$d:ident| $call:expr) => {{
            let error = Error::InvalidInput {
                name: $field,
                reason: "the pointer is null",
            };
            let mut expected = fault_of(&error, &[]).detail();
            expected.code = RM_PADIC_NULL_POINTER + 256 * $position;
            boundary(&$marker, expected, |$o, $d| {
                // SAFETY: Deliberate null pointers are rejected; other pointers have valid storage.
                unsafe { $call }
            });
        }};
    }
    // Given null array pointers of length zero, when C checks them, then names and positions agree.
    #[test]
#[rustfmt::skip]
fn null_arrays() {
    let x = value(5,"0:1:2");
    let c = [-1,0,1];
    null_array!("out",2; (vec![99_u64],99); |o,d| rm_padic_digits(&raw const x,ptr::null_mut(),0,&raw mut o.1,d));
    null_array!("digits",3; VALUE; |o,d| rm_padic_from_digits(5,0,ptr::null(),0,o,d));
    null_array!("coeffs",2; (vec![99_u64],99); |o,d| rm_padic_roots_mod_p(5,ptr::null(),0,o.0.as_mut_ptr(),1,&raw mut o.1,d));
    null_array!("out",4; (vec![99_u64],99); |o,d| rm_padic_roots_mod_p(5,c.as_ptr(),c.len(),ptr::null_mut(),0,&raw mut o.1,d));
    null_array!("coeffs",2; VALUE; |o,d| rm_padic_hensel_lift(5,ptr::null(),0,1,2,o,d));
    null_array!("coeffs",2; (vec![VALUE],99); |o,d| rm_padic_simple_roots(5,ptr::null(),0,2,o.0.as_mut_ptr(),1,&raw mut o.1,d));
    null_array!("out",5; (vec![VALUE],99); |o,d| rm_padic_simple_roots(5,c.as_ptr(),c.len(),2,ptr::null_mut(),0,&raw mut o.1,d));
}
}

#[cfg(test)]
mod oracle_replay {
    use ricemath_padic_capi::*;

    // Given generated oracle rows, when each C export runs, then exact results agree.
    macro_rules! oracle_tests {
        ($file:literal; $($name:ident),+ $(,)?) => {$ (
            #[test]
            fn $name() {
                let mut count = 0;
                for line in include_str!(concat!("../../tests/data/", $file, ".tsv"))
                    .lines().filter(|line| !line.starts_with('#'))
                {
                    let fields: Vec<_> = line.split('\t').collect();
                    if fields[0] == stringify!($name) {
                        run(&fields);
                        count += 1;
                    }
                }
                assert!(count > 0, "no oracle rows for {}", stringify!($name));
            }
        )+};
    }
    oracle_tests!("factorial"; factorial_unit, factorial_padic, binomial_padic);
    oracle_tests!("unit_power"; principal_unit, unit_power, principal_root, nth_root_count);
    oracle_tests!("nth_root"; nth_root, is_nth_power);
    oracle_tests!("hilbert"; hilbert_symbol, square_class);
    oracle_tests!("quadratic_form"; form_discriminant, hasse_invariant, is_isotropic);
    oracle_tests!("mahler"; mahler_coefficients, mahler_values);
    oracle_tests!("general_hensel"; hensel_lift_general);
    oracle_tests!("newton"; newton_polygon, root_valuations);
    oracle_tests!("roots_in_zp"; roots_in_zp);

    fn run(fields: &[&str]) {
        panic!("missing C oracle replay for {}", fields[0]);
    }
}
