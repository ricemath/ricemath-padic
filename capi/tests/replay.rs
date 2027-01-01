//! Exact C/core replay, boundary validation, and stateless concurrent calls.
#[cfg(test)]
mod replay {
    use core::{ffi::c_char, ptr};
    use ricemath_padic::{Error, Padic, arith, convert, expansion, gamma, hensel, logexp, roots};
    use ricemath_padic_capi::*;
    use std::collections::BTreeMap;
    use std::io::{self, Write};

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
        let _ = writeln!(
            io::stderr(),
            "{} replayed rows, {errors} error rows; counts: {counts:?}",
            rows.len()
        );
        assert!(failures.is_empty(), "{}", failures.join("\n"));
        assert_eq!((rows.len(), errors, counts.len()), (4315, 968, 26));
    }

    // Given the rows of tests/sverif/generated/fresh_points.tsv, when C and core run the
    // functions that have a C export, then values, errors and details agree; others are listed.
    #[test]
    fn replay_fresh_points() {
        const EXPORTED: [&str; 26] = [
            "add",
            "sub",
            "mul",
            "div",
            "neg",
            "inverse",
            "sqrt",
            "log",
            "exp",
            "morita_gamma",
            "pow",
            "is_square",
            "teichmuller",
            "from_integer",
            "from_rational",
            "valuation",
            "rational_valuation",
            "factorial_valuation",
            "binomial_valuation",
            "padic_abs",
            "to_rational",
            "digits",
            "from_digits",
            "roots_mod_p",
            "hensel_lift",
            "simple_roots",
        ];
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../tests/sverif/generated/fresh_points.tsv"
        );
        let Ok(text) = std::fs::read_to_string(path) else {
            let _ = writeln!(io::stderr(), "fresh_points.tsv absent: replay skipped");
            return;
        };
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        assert!(lines.next().is_some_and(|h| h.starts_with("function\t")));
        let mut skipped = std::collections::BTreeSet::new();
        let (mut n, mut failures) = (0, Vec::new());
        for line in lines {
            let c: Vec<_> = line.split('\t').collect();
            assert_eq!(c.len(), 7, "bad row {line:?}");
            if !EXPORTED.contains(&c[0]) {
                skipped.insert(c[0].to_string());
                continue;
            }
            // The fresh file writes a coefficient list as `c0,c1` before the scalars.
            let f: Vec<_> = c[3].split(';').collect();
            let args = match c[0] {
                "roots_mod_p" => format!("{};{}", f[1], f[0].replace(',', ";")),
                "hensel_lift" | "simple_roots" => {
                    format!("{};{};{}", f[1], f[2], f[0].replace(',', ";"))
                }
                _ => c[3].to_string(),
            };
            let row = Row {
                function: c[0],
                case: c[1],
                p: parse(c[2]),
                args: &args,
                error: c[4],
            };
            let result = run(&row);
            n += 1;
            assert_eq!(result.error, row.error != "-", "{row:?}");
            if !result.good && failures.len() < 20 {
                failures.push(format!(
                    "{} case={} args={}: {:?}",
                    c[0], c[1], c[3], result.seen
                ));
            }
        }
        let _ = writeln!(
            io::stderr(),
            "{n} fresh rows replayed; skipped functions: {skipped:?}"
        );
        assert!(n > 0);
        assert!(failures.is_empty(), "{}", failures.join("\n"));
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

    #[cfg(test)]
    mod oracle_replay {
        use super::{BITS, VALUE, detail, parse, value};
        use core::{ffi::CStr, ptr};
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
        oracle_tests!("unit_power"; principal_unit, unit_power, principal_root);
        oracle_tests!("nth_root"; nth_root, is_nth_power, nth_root_count);
        oracle_tests!("hilbert"; hilbert_symbol, square_class);
        oracle_tests!("quadratic_form"; form_discriminant, hasse_invariant, is_isotropic);
        oracle_tests!("mahler"; mahler_coefficients, mahler_values);
        oracle_tests!("general_hensel"; hensel_lift_general);
        oracle_tests!("newton"; newton_polygon, root_valuations);
        oracle_tests!("roots_in_zp"; roots_in_zp);

        // Given constructor values from the integer oracle, when C constructs them, then fields agree.
        #[test]
        fn new() {
            constructors(false);
        }

        #[test]
        fn zero() {
            constructors(true);
        }

        fn constructors(zero: bool) {
            let mut count = 0;
            for line in include_str!("../../tests/fixtures/exact.tsv")
                .lines()
                .filter(|s| !s.starts_with('#'))
                .skip(1)
            {
                let c: Vec<_> = line.split('\t').collect();
                if c[0] != "from_integer" || c[4] != "-" {
                    continue;
                }
                let expected = value(parse(c[2]), c[5]);
                if (expected.unit == 0) != zero {
                    continue;
                }
                oracle(
                    VALUE,
                    "-",
                    c[5],
                    &[],
                    |out, d| {
                        if zero {
                            // SAFETY: Output and optional detail are distinct live typed storage.
                            unsafe { rm_padic_zero(expected.p, expected.val, out, d) }
                        } else {
                            // SAFETY: Output and optional detail are distinct live typed storage.
                            unsafe {
                                rm_padic_new(
                                    expected.p,
                                    expected.val,
                                    expected.unit,
                                    expected.prec,
                                    out,
                                    d,
                                )
                            }
                        }
                    },
                    show_value,
                );
                count += 1;
            }
            assert!(count > 0);
        }

        // Given every error kind, when the helpers decode it, then kind and name match the ABI.
        #[test]
        fn error_kind() {
            for (kind, _) in error_kinds() {
                for position in [0, 1, 7] {
                    assert_eq!(rm_padic_error_kind(kind + 256 * position), kind);
                }
            }
        }

        fn error_kinds() -> [(i32, &'static str); 6] {
            [
                (RM_PADIC_OK, "ok"),
                (RM_PADIC_INVALID_INPUT, "invalid_input"),
                (RM_PADIC_NO_VALUE, "no_value"),
                (RM_PADIC_NULL_POINTER, "null_pointer"),
                (RM_PADIC_PANIC, "panic"),
                (RM_PADIC_UNKNOWN_ERROR, "unknown_error"),
            ]
        }

        #[test]
        fn error_kind_name() {
            for (kind, name) in error_kinds().into_iter().chain([(99, "unknown")]) {
                // SAFETY: The API returns a static NUL-terminated string for every code.
                let actual = unsafe { CStr::from_ptr(rm_padic_error_kind_name(kind)) };
                assert_eq!(actual.to_str().unwrap(), name);
            }
        }

        #[test]
        fn version() {
            // SAFETY: The API returns a static NUL-terminated version string.
            let actual = unsafe { CStr::from_ptr(rm_padic_version()) }
                .to_str()
                .unwrap();
            assert_eq!(actual, env!("CARGO_PKG_VERSION"));
        }

        // Given invalid-input oracle rows, when C replays them, then code and argument detail agree.
        #[test]
        fn invalid_argument_detail() {
            replay_error("InvalidInput:");
        }

        // Given no-value oracle rows, when C replays them, then it returns RM_PADIC_NO_VALUE.
        #[test]
        fn no_value() {
            replay_error("NoValue");
        }

        fn replay_error(error: &str) {
            let mut count = 0;
            for line in include_str!("../../tests/data/nth_root.tsv")
                .lines()
                .filter(|s| !s.starts_with('#'))
                .skip(1)
            {
                let c: Vec<_> = line.split('\t').collect();
                if c[5].starts_with(error) {
                    run(&c);
                    count += 1;
                }
            }
            assert!(count > 0);
        }

        fn show_value(x: &RmPadicValue) -> String {
            format!("{}:{}:{}", x.val, x.unit, x.prec)
        }

        fn fields(text: &str) -> impl Iterator<Item = &str> {
            text.split(';').filter(|s| !s.is_empty() && *s != "-")
        }

        fn representative(x: &RmPadicValue, prec: u32) -> String {
            assert_eq!(i64::from(x.val) + i64::from(x.prec), i64::from(prec));
            (x.unit * x.p.pow(u32::try_from(x.val).unwrap())).to_string()
        }

        // Compare directly with generated data; no core function supplies the expectation.
        fn oracle<T: Clone + core::fmt::Debug>(
            marker: T,
            error: &str,
            expected: &str,
            names: &[&str],
            mut call: impl FnMut(&mut T, *mut RmPadicErrorDetail) -> i32,
            show: impl Fn(&T) -> String,
        ) {
            for with_detail in [true, false] {
                let mut out = marker.clone();
                let mut d = detail(99);
                let code = call(
                    &mut out,
                    if with_detail {
                        &raw mut d
                    } else {
                        ptr::null_mut()
                    },
                );
                if error == "-" {
                    assert_eq!(code, RM_PADIC_OK);
                    assert_eq!(show(&out), expected);
                    if with_detail {
                        assert_eq!(d, detail(0));
                    }
                } else {
                    let (kind, position) = if let Some(field) = error.strip_prefix("InvalidInput:")
                    {
                        (
                            RM_PADIC_INVALID_INPUT,
                            names.iter().position(|n| *n == field).map_or(0, |i| i + 1),
                        )
                    } else {
                        assert_eq!(error, "NoValue");
                        (RM_PADIC_NO_VALUE, 0)
                    };
                    assert_eq!(code, kind + 256 * i32::try_from(position).unwrap());
                    assert_eq!(rm_padic_error_kind(code), kind);
                    assert_eq!(format!("{out:?}"), format!("{marker:?}"));
                    if with_detail {
                        assert_eq!(d.code, code);
                        if let Some(field) = error.strip_prefix("InvalidInput:") {
                            // SAFETY: The C detail field is a live, NUL-terminated array.
                            let actual = unsafe { CStr::from_ptr(d.field.as_ptr()) };
                            assert_eq!(actual.to_str().unwrap(), field);
                        }
                    }
                }
            }
        }

        macro_rules! scalar {
        ($error:expr, $expected:expr, [$($name:expr),*], $marker:expr, $show:expr; |$out:ident, $d:ident| $call:expr) => {
            oracle($marker, $error, $expected, &[$($name),*], |$out, $d| {
                // SAFETY: Inputs, output and optional detail are distinct live typed storage.
                unsafe { $call }
            }, $show)
        };
    }

        #[rustfmt::skip]
    fn run(c: &[&str]) {
        match c[0] {
            "factorial_unit" | "factorial_padic" | "binomial_padic" => {
                let (p,n,k,r) = (parse(c[1]),parse(c[2]),parse(c[3]),parse(c[4]));
                match c[0] {
                    "factorial_unit" => scalar!(c[5],c[6],["p","n","prec","out"],VALUE,|x| { assert_eq!(x.p,p); show_value(x) }; |o,d| rm_padic_factorial_unit(p,n,r,o,d)),
                    "factorial_padic" => scalar!(c[5],c[6],["p","n","prec","out"],VALUE,|x| { assert_eq!(x.p,p); show_value(x) }; |o,d| rm_padic_factorial_padic(p,n,r,o,d)),
                    _ => scalar!(c[5],c[6],["p","n","k","prec","out"],VALUE,|x| { assert_eq!(x.p,p); show_value(x) }; |o,d| rm_padic_binomial_padic(p,n,k,r,o,d)),
                }
            }
            "principal_unit" | "unit_power" | "principal_root" | "nth_root" | "is_nth_power" | "nth_root_count" => {
                let p = parse(c[2]);
                // nth_root_count rows still carry the generator's x column.
                let x = value(p,c[3]);
                match c[0] {
                    "principal_unit" => scalar!(c[5],c[6],["x","out"],VALUE,|x| { assert_eq!(x.p,p); show_value(x) }; |o,d| rm_padic_principal_unit(&raw const x,o,d)),
                    "unit_power" => { let a = value(p,c[4]); scalar!(c[5],c[6],["x","a","out"],VALUE,|x| { assert_eq!(x.p,p); show_value(x) }; |o,d| rm_padic_unit_power(&raw const x,&raw const a,o,d)); }
                    "principal_root" => scalar!(c[5],c[6],["x","n","out"],VALUE,|x| { assert_eq!(x.p,p); show_value(x) }; |o,d| rm_padic_principal_root(&raw const x,parse(c[4]),o,d)),
                    "nth_root" => scalar!(c[5],c[6],["x","n","out"],VALUE,|x| { assert_eq!(x.p,p); show_value(x) }; |o,d| rm_padic_nth_root(&raw const x,parse(c[4]),o,d)),
                    "is_nth_power" => scalar!(c[5],c[6],["x","n","out"],99_i32,ToString::to_string; |o,d| rm_padic_is_nth_power(&raw const x,parse(c[4]),o,d)),
                    _ => scalar!(c[5],c[6],["p","n","out"],99_u64,ToString::to_string; |o,d| rm_padic_nth_root_count(p,parse(c[4]),o,d)),
                }
            }
            "hilbert_symbol" | "square_class" => {
                let p = parse(c[2]); let a: Vec<_> = fields(c[3]).map(|s| value(p,s)).collect();
                if c[0] == "hilbert_symbol" {
                    scalar!(c[4],c[5],["a","b","out"],99_i32,ToString::to_string; |o,d| rm_padic_hilbert_symbol(&raw const a[0],&raw const a[1],o,d));
                } else {
                    scalar!(c[4],c[5],["x","out"],BITS,|x| int128_of(x).to_string(); |o,d| rm_padic_square_class(&raw const a[0],o,d));
                }
            }
            "form_discriminant" | "hasse_invariant" | "is_isotropic" => {
                let diag: Vec<_> = fields(c[2]).map(|s| value(parse(c[1]),s)).collect();
                match c[0] {
                    "form_discriminant" => scalar!(c[3],c[4],["diag","diag_len","out"],BITS,|x| int128_of(x).to_string(); |o,d| rm_padic_form_discriminant(diag.as_ptr(),diag.len(),o,d)),
                    "hasse_invariant" => scalar!(c[3],c[4],["diag","diag_len","out"],99_i32,ToString::to_string; |o,d| rm_padic_hasse_invariant(diag.as_ptr(),diag.len(),o,d)),
                    _ => scalar!(c[3],c[4],["diag","diag_len","out"],99_i32,|x| { assert!([0,1].contains(x)); (*x != 0).to_string() }; |o,d| rm_padic_is_isotropic(diag.as_ptr(),diag.len(),o,d)),
                }
            }
            "hensel_lift_general" => {
                let (p,r) = (parse(c[2]),parse(c[6])); let cs: Vec<i64> = fields(c[3]).map(parse).collect();
                scalar!(c[7],c[8],["p","coeffs","coeffs_len","a0","k","prec","out"],VALUE,|x| { assert_eq!(x.p,p); representative(x,r) }; |o,d| rm_padic_hensel_lift_general(p,cs.as_ptr(),cs.len(),parse(c[4]),parse(c[5]),r,o,d));
            }
            _ => run_array(c),
        }
    }

        #[rustfmt::skip]
    fn run_array(c: &[&str]) {
        let p = parse(c[2]);
        if c[0].starts_with("mahler_") {
            let len = parse(c[3]); let xs: Vec<_> = fields(c[4]).map(|s| value(p,s)).collect();
            let call = if c[0] == "mahler_coefficients" { rm_padic_mahler_coefficients } else { rm_padic_mahler_values };
            scalar!(c[5],c[6],[if c[0] == "mahler_coefficients" { "values" } else { "coeffs" },"len","out","out_len","count"],(vec![VALUE;len],99_usize),|o: &(Vec<RmPadicValue>,usize)| { assert!(o.1 <= len); o.0.iter().take(o.1).map(|x| { assert_eq!(x.p,p); show_value(x) }).collect::<Vec<_>>().join(";") };
                |o,d| call(xs.as_ptr(),xs.len(),o.0.as_mut_ptr(),len,&raw mut o.1,d));
            return;
        }
        let cs: Vec<i64> = fields(c[3]).map(parse).collect();
        if c[0] == "roots_in_zp" {
            let (r,len) = (parse(c[4]),parse(c[5]));
            scalar!(c[6],if c[7] == "-" { "" } else { c[7] },["p","coeffs","coeffs_len","prec","out","out_len","count"],(vec![VALUE;len],99_usize),|o: &(Vec<RmPadicValue>,usize)| { assert!(o.1 <= len); o.0.iter().take(o.1).map(|x| { assert_eq!(x.p,p); representative(x,r) }).collect::<Vec<_>>().join(";") };
                |o,d| rm_padic_roots_in_zp(p,cs.as_ptr(),cs.len(),r,o.0.as_mut_ptr(),len,&raw mut o.1,d));
        } else {
            let len = parse(c[4]);
            if c[0] == "newton_polygon" {
                scalar!(c[5],c[6],["p","coeffs","coeffs_len","out","out_len","count"],(vec![RmPadicVertex { degree: 99, valuation: 99 };len],99_usize),|o: &(Vec<RmPadicVertex>,usize)| { assert!(o.1 <= len); o.0.iter().take(o.1).map(|x| format!("{}:{}",x.degree,x.valuation)).collect::<Vec<_>>().join(";") };
                    |o,d| rm_padic_newton_polygon(p,cs.as_ptr(),cs.len(),o.0.as_mut_ptr(),len,&raw mut o.1,d));
            } else {
                assert_eq!(c[0],"root_valuations");
                scalar!(c[5],c[6],["p","coeffs","coeffs_len","out","out_len","count"],(vec![RmPadicRootValuation { numerator: 99, denominator: 99, multiplicity: 99 };len],99_usize),|o: &(Vec<RmPadicRootValuation>,usize)| { assert!(o.1 <= len); o.0.iter().take(o.1).map(|x| format!("{}:{}:{}",x.numerator,x.denominator,x.multiplicity)).collect::<Vec<_>>().join(";") };
                    |o,d| rm_padic_root_valuations(p,cs.as_ptr(),cs.len(),o.0.as_mut_ptr(),len,&raw mut o.1,d));
            }
        }
    }
    }
}
