//! The Rust code blocks of the documentation pages, one test per block.

#[cfg(test)]
mod common;

#[test]
fn readme_quick_start() {
    use ricemath_padic::{digits, from_rational, to_rational, valuation};

    assert_eq!(valuation(5, 250), Ok(3)); // 250 = 2 * 5^3
    let x = from_rational(5, 1, 3, 4).unwrap(); // 1/3 in Z_5, known modulo 5^4
    assert_eq!((x.valuation(), x.unit(), x.precision()), (0, 417, 4));
    let mut out = [0; 62];
    let n = digits(&x, &mut out).unwrap(); // base-5 digits, lowest first
    assert_eq!(out[..n], [2, 3, 1, 3]);
    assert_eq!(to_rational(&x), Ok((1, 3))); // rational reconstruction
}

#[test]
fn readme_errors() {
    use ricemath_padic::{Error, from_rational, valuation};

    assert!(matches!(valuation(5, 0), Err(Error::NoValue { .. })));
    assert!(matches!(
        valuation(4, 8),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    let bad = from_rational(5, 1, 0, 4);
    assert!(matches!(bad, Err(Error::InvalidInput { name: "den", .. })));
}

#[test]
fn compute_p_adic_valuation_of_integer_factorial_binomial_block_1() {
    use ricemath_padic::{binomial_valuation, factorial_valuation, padic_abs};
    use ricemath_padic::{rational_valuation, valuation};

    let p = 5; // Prime base; all numbers are dimensionless.
    let v = valuation(p, 250).unwrap();
    let rational_v = rational_valuation(p, 1, 25).unwrap();
    let factorial_v = factorial_valuation(p, 100).unwrap();
    let binomial_v = binomial_valuation(p, 10, 5).unwrap();
    let absolute_value = padic_abs(p, 1, 25).unwrap();
    println!("v={v}, rational={rational_v}, factorial={factorial_v}");
    println!("binomial={binomial_v}, absolute value={absolute_value:?}");
    assert_eq!(
        rational_v,
        -i32::try_from(valuation(p, 25).unwrap()).unwrap()
    );
}

#[test]
fn convert_rational_to_p_adic_digits_and_back_block_1() {
    use ricemath_padic::{digits, from_digits, from_rational, to_rational};

    let x = from_rational(5, 1, 3, 4).unwrap(); // Dimensionless 1/3; four base-5 digits.
    let mut out = [0; 62]; // At most 62 digits under the modulus cap.
    let count = digits(&x, &mut out).unwrap();
    let known = &out[..count];
    let restored = from_digits(x.prime(), x.valuation(), known).unwrap();
    let fraction = to_rational(&x).unwrap();
    println!("unit digits, lowest first: {known:?}; fraction: {fraction:?}");
    assert_eq!(restored, x);
    assert_eq!(from_rational(5, fraction.0, fraction.1, 4).unwrap(), x);
}

#[test]
fn p_adic_arithmetic_with_precision_tracking_block_1() {
    use ricemath_padic::{add, div, from_integer, inverse, mul, neg, pow, sub};

    let a = from_integer(5, 25, 4).unwrap(); // Dimensionless; valuation 2, four digits.
    let b = from_integer(5, 5, 3).unwrap(); // Valuation 1, three digits.
    let sum = add(&a, &b).unwrap();
    let product = mul(&a, &b).unwrap();
    let quotient = div(&a, &b).unwrap();
    let reciprocal = inverse(&b).unwrap();
    let squared = pow(&b, 2).unwrap();
    let zero = sub(&a, &a).unwrap();
    println!("sum={sum:?}, product={product:?}, quotient={quotient:?}");
    println!("inverse={reciprocal:?}, square={squared:?}, cancellation={zero:?}");
    assert_eq!(
        sum.absolute_precision(),
        a.absolute_precision().min(b.absolute_precision())
    );
    assert_eq!(product.precision(), a.precision().min(b.precision()));
    assert_eq!(add(&a, &neg(&a)).unwrap(), zero);
}

#[test]
fn hensel_lifting_polynomial_roots_block_1() {
    use ricemath_padic::{Padic, hensel_lift, roots_mod_p, simple_roots};

    let p = 5; // Prime base; coefficients and roots are dimensionless.
    let coeffs = [-1, 0, 1]; // x^2 - 1; constant coefficient first.
    let mut residues = [0; 2]; // Capacity at least the polynomial degree.
    let count = roots_mod_p(p, &coeffs, &mut residues).unwrap();
    let root = hensel_lift(p, &coeffs, residues[0], 4).unwrap();
    let mut lifted = [Padic::zero(p, 4).unwrap(); 2];
    let lifted_count = simple_roots(p, &coeffs, 4, &mut lifted).unwrap();
    println!(
        "roots modulo p: {:?}; chosen lift: {root:?}",
        &residues[..count]
    );
    println!("all simple lifts: {:?}", &lifted[..lifted_count]);
    assert_eq!(root.absolute_precision(), 4);
    assert_eq!(lifted_count, count);
    assert_eq!(lifted[0], root);
}

#[test]
fn guide_examples_match_tests() {
    let cases = [
        (
            include_str!("../docs/guide/compute-p-adic-valuation-of-integer-factorial-binomial.md"),
            "compute_p_adic_valuation_of_integer_factorial_binomial_block_1",
        ),
        (
            include_str!("../docs/guide/convert-rational-to-p-adic-digits-and-back.md"),
            "convert_rational_to_p_adic_digits_and_back_block_1",
        ),
        (
            include_str!("../docs/guide/p-adic-arithmetic-with-precision-tracking.md"),
            "p_adic_arithmetic_with_precision_tracking_block_1",
        ),
        (
            include_str!("../docs/guide/hensel-lifting-polynomial-roots.md"),
            "hensel_lifting_polynomial_roots_block_1",
        ),
        (
            include_str!("../docs/guide/p-adic-square-roots-and-teichmuller.md"),
            "p_adic_square_roots_and_teichmuller_block_1",
        ),
        (
            include_str!("../docs/guide/p-adic-logarithm-exponential-and-morita-gamma.md"),
            "p_adic_logarithm_exponential_and_morita_gamma_block_1",
        ),
    ];
    let tests = include_str!("doc_examples.rs");
    for (page, name) in cases {
        let blocks: Vec<_> = page.split("```rust\n").skip(1).collect();
        assert_eq!(blocks.len(), 1, "one tested Rust block per page");
        let code = blocks[0].split("```").next().unwrap();
        let marker = format!("fn {name}() {{\n");
        let body = tests
            .split_once(&marker)
            .unwrap()
            .1
            .split("\n}")
            .next()
            .unwrap();
        let unindented = body
            .lines()
            .map(|line| line.strip_prefix("    ").unwrap_or(line))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(code.trim(), unindented.trim(), "example differs: {name}");
    }
}

#[test]
fn readme_and_guide_links_resolve() {
    // Given README and guide landing pages, when links are followed, then files exist.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let guide = root.join("docs/guide");
    assert!(guide.join("index.md").is_file(), "guide index is missing");
    let mut pages = vec![root.join("README.md")];
    pages.extend(
        std::fs::read_dir(&guide)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "md")),
    );
    for page in pages {
        let text = std::fs::read_to_string(&page).unwrap();
        for tail in text.split("](").skip(1) {
            let target = tail.split(')').next().unwrap();
            let file = target.split('#').next().unwrap();
            // The README links are absolute: a repository link maps to a local file.
            let base = "https://github.com/ricemath/ricemath-padic/blob/main/";
            if file.starts_with("https://") {
                let known = file.starts_with(base)
                    || file.starts_with("https://justanyone.com")
                    || file.starts_with("https://github.com/ricemath/ricemath-padic/issues");
                assert!(known, "external link in {}: {file}", page.display());
                if let Some(local) = file.strip_prefix(base) {
                    // A joined file (NAME.d/ holds its parts) or a file made by tools/bibliography.py
                    // is not in a fresh clone: it is there after `tools/parts.py --write`.
                    let stem = local.rsplit_once('.').map_or(local, |(stem, _)| stem);
                    let joined = root.join(format!("{stem}.d")).is_dir();
                    let made = local == "docs/pages/bibliography.md";
                    assert!(
                        root.join(local).is_file() || joined || made,
                        "broken link {file}"
                    );
                }
                continue;
            }
            let destination = if file.is_empty() {
                page.clone()
            } else {
                page.parent().unwrap().join(file)
            };
            let resolved = destination.canonicalize().unwrap_or_else(|error| {
                panic!("broken link {target} in {}: {error}", page.display())
            });
            assert!(resolved.starts_with(root) && resolved.is_file());
        }
    }
}

#[test]
fn guide_index_covers_readme_task_groups() {
    // Given README task groups, when browsing the index, then each has a linked page.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = std::fs::read_to_string(root.join("README.md")).unwrap();
    let index = std::fs::read_to_string(root.join("docs/guide/index.md")).unwrap();
    assert!(index.contains("Which function do I need?"));
    let groups = readme.split("To choose a function by task").nth(1).unwrap();
    for line in groups.split("\n## ").next().unwrap().lines() {
        if let Some((_, target)) = line.split_once("/docs/guide/") {
            assert!(index.contains(target), "missing task group: {line}");
        }
    }
}

#[test]
fn p_adic_square_roots_and_teichmuller_block_1() {
    use ricemath_padic::{Error, Padic, from_integer, is_square, pow, sqrt, teichmuller};

    let x = from_integer(5, 4, 4).unwrap();
    let root = sqrt(&x).unwrap(); // Tonelli-Shanks, then Newton lifting.
    assert_eq!(is_square(&x), Ok(true));
    assert_eq!(pow(&root, 2).unwrap(), x);
    let binary = from_integer(2, 9, 5).unwrap();
    assert_eq!(sqrt(&binary).unwrap().precision(), binary.precision() - 1);
    let uncertain = from_integer(2, 1, 2).unwrap();
    assert!(matches!(is_square(&uncertain), Err(Error::NoValue { .. })));
    assert_eq!(is_square(&Padic::zero(5, 4).unwrap()), Ok(true));
    assert_eq!(is_square(&from_integer(5, 5, 4).unwrap()), Ok(false));
    let omega = teichmuller(5, 2, 4).unwrap();
    let one = from_integer(5, 1, 4).unwrap();
    assert_eq!(omega.unit() % 5, 2);
    assert_eq!(pow(&omega, 4).unwrap(), one);
}

#[test]
fn p_adic_logarithm_exponential_and_morita_gamma_block_1() {
    use ricemath_padic::{Error, Padic, exp, from_integer, log, morita_gamma, neg};

    let x = from_integer(5, 5, 4).unwrap(); // Inside the exponential's disc.
    let exponential = exp(&x).unwrap();
    assert_eq!(log(&exponential).unwrap(), x);
    assert!(log(&from_integer(5, 5, 4).unwrap()).unwrap().is_zero());
    let outside = from_integer(2, 2, 4).unwrap(); // Binary valuation must be at least 2.
    assert!(matches!(exp(&outside), Err(Error::NoValue { .. })));
    let one = from_integer(5, 1, 4).unwrap();
    let zero = Padic::zero(5, 4).unwrap();
    assert_eq!(morita_gamma(&zero).unwrap(), one);
    assert_eq!(morita_gamma(&one).unwrap(), neg(&one));
    let binary = from_integer(2, 1, 2).unwrap();
    assert_eq!(morita_gamma(&binary).unwrap().precision(), 1);
}

// The tests below are generated from the README examples. Each one runs the example code,
// formats the result with `{:?}` and compares it with the printed block in the README.

const README: &str = include_str!("../README.md");

fn readme_example(name: &str, code: &str, shown: &str) {
    let head = format!("\n### `{name}`\n");
    let section = README
        .split(&head)
        .nth(1)
        .expect("no section")
        .split("\n### ")
        .next()
        .unwrap();
    let indented = |text: &str| {
        text.lines()
            .map(|l| {
                if l.is_empty() {
                    String::new()
                } else {
                    format!("  {l}")
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    let want_code = format!("  ```rust\n{}\n  ```", indented(code));
    let want_out = format!("  ```text\n{}\n  ```", indented(shown));
    assert!(
        section.contains(&want_code),
        "{name}: the example code differs"
    );
    assert!(
        section.contains(&want_out),
        "{name}: the printed result differs"
    );
}

#[test]
fn readme_function_example_add() {
    use ricemath_padic::{add, from_integer};

    let a = from_integer(5, 7, 4).unwrap();
    let b = from_integer(5, 3, 4).unwrap();
    let y = add(&a, &b).unwrap();
    let shown = format!("{:?}", (y.valuation(), y.unit(), y.precision()));
    readme_example(
        "add",
        r#"use ricemath_padic::{add, from_integer};

let a = from_integer(5, 7, 4).unwrap();
let b = from_integer(5, 3, 4).unwrap();
let y = add(&a, &b).unwrap();
println!("{:?}", (y.valuation(), y.unit(), y.precision()));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_div() {
    use ricemath_padic::{div, from_integer};

    let a = from_integer(5, 7, 4).unwrap();
    let b = from_integer(5, 3, 4).unwrap();
    let y = div(&a, &b).unwrap();
    let shown = format!("{:?}", (y.valuation(), y.unit(), y.precision()));
    readme_example(
        "div",
        r#"use ricemath_padic::{div, from_integer};

let a = from_integer(5, 7, 4).unwrap();
let b = from_integer(5, 3, 4).unwrap();
let y = div(&a, &b).unwrap();
println!("{:?}", (y.valuation(), y.unit(), y.precision()));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_inverse() {
    use ricemath_padic::{from_integer, inverse};

    let a = from_integer(5, 7, 4).unwrap();
    let y = inverse(&a).unwrap();
    let shown = format!("{:?}", (y.valuation(), y.unit(), y.precision()));
    readme_example(
        "inverse",
        r#"use ricemath_padic::{from_integer, inverse};

let a = from_integer(5, 7, 4).unwrap();
let y = inverse(&a).unwrap();
println!("{:?}", (y.valuation(), y.unit(), y.precision()));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_mul() {
    use ricemath_padic::{from_integer, mul};

    let a = from_integer(5, 7, 4).unwrap();
    let b = from_integer(5, 3, 4).unwrap();
    let y = mul(&a, &b).unwrap();
    let shown = format!("{:?}", (y.valuation(), y.unit(), y.precision()));
    readme_example(
        "mul",
        r#"use ricemath_padic::{from_integer, mul};

let a = from_integer(5, 7, 4).unwrap();
let b = from_integer(5, 3, 4).unwrap();
let y = mul(&a, &b).unwrap();
println!("{:?}", (y.valuation(), y.unit(), y.precision()));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_neg() {
    use ricemath_padic::{from_integer, neg};

    let a = from_integer(5, 7, 4).unwrap();
    let y = neg(&a);
    let shown = format!("{:?}", (y.valuation(), y.unit(), y.precision()));
    readme_example(
        "neg",
        r#"use ricemath_padic::{from_integer, neg};

let a = from_integer(5, 7, 4).unwrap();
let y = neg(&a);
println!("{:?}", (y.valuation(), y.unit(), y.precision()));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_pow() {
    use ricemath_padic::{from_integer, pow};

    let a = from_integer(5, 7, 4).unwrap();
    let y = pow(&a, 3).unwrap();
    let shown = format!("{:?}", (y.valuation(), y.unit(), y.precision()));
    readme_example(
        "pow",
        r#"use ricemath_padic::{from_integer, pow};

let a = from_integer(5, 7, 4).unwrap();
let y = pow(&a, 3).unwrap();
println!("{:?}", (y.valuation(), y.unit(), y.precision()));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_sub() {
    use ricemath_padic::{from_integer, sub};

    let a = from_integer(5, 7, 4).unwrap();
    let b = from_integer(5, 3, 4).unwrap();
    let y = sub(&a, &b).unwrap();
    let shown = format!("{:?}", (y.valuation(), y.unit(), y.precision()));
    readme_example(
        "sub",
        r#"use ricemath_padic::{from_integer, sub};

let a = from_integer(5, 7, 4).unwrap();
let b = from_integer(5, 3, 4).unwrap();
let y = sub(&a, &b).unwrap();
println!("{:?}", (y.valuation(), y.unit(), y.precision()));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_from_integer() {
    use ricemath_padic::from_integer;

    let y = from_integer(5, 250, 6).unwrap();
    let shown = format!("{:?}", (y.valuation(), y.unit(), y.precision()));
    readme_example(
        "from_integer",
        r#"use ricemath_padic::{from_integer};

let y = from_integer(5, 250, 6).unwrap();
println!("{:?}", (y.valuation(), y.unit(), y.precision()));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_from_rational() {
    use ricemath_padic::from_rational;

    let y = from_rational(5, 1, 3, 4).unwrap();
    let shown = format!("{:?}", (y.valuation(), y.unit(), y.precision()));
    readme_example(
        "from_rational",
        r#"use ricemath_padic::{from_rational};

let y = from_rational(5, 1, 3, 4).unwrap();
println!("{:?}", (y.valuation(), y.unit(), y.precision()));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_digits() {
    use ricemath_padic::{digits, from_rational};

    let x = from_rational(5, 1, 3, 4).unwrap();
    let mut out = [0u64; 62];
    let n = digits(&x, &mut out).unwrap();
    let shown = format!("{:?}", &out[..n]);
    readme_example(
        "digits",
        r#"use ricemath_padic::{digits, from_rational};

let x = from_rational(5, 1, 3, 4).unwrap();
let mut out = [0u64; 62];
let n = digits(&x, &mut out).unwrap();
println!("{:?}", &out[..n]);"#,
        &shown,
    );
}

#[test]
fn readme_function_example_from_digits() {
    use ricemath_padic::from_digits;

    let y = from_digits(5, 0, &[2, 3, 1, 3]).unwrap();
    let shown = format!("{:?}", (y.valuation(), y.unit(), y.precision()));
    readme_example(
        "from_digits",
        r#"use ricemath_padic::{from_digits};

let y = from_digits(5, 0, &[2, 3, 1, 3]).unwrap();
println!("{:?}", (y.valuation(), y.unit(), y.precision()));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_mahler_coefficients() {
    use ricemath_padic::{Padic, from_integer, mahler_coefficients};

    let zero = Padic::zero(5, 4).unwrap();
    let values = [0, 1, 4, 9].map(|i| from_integer(5, i, 4).unwrap());
    let mut out = [zero; 4];
    let n = mahler_coefficients(&values, &mut out).unwrap();
    let shown = format!(
        "{:?}",
        out[..n]
            .iter()
            .map(|c| (c.valuation(), c.unit(), c.precision()))
            .collect::<Vec<_>>()
    );
    readme_example(
        "mahler_coefficients",
        r#"use ricemath_padic::{Padic, from_integer, mahler_coefficients};

let zero = Padic::zero(5, 4).unwrap();
let values = [0, 1, 4, 9].map(|i| from_integer(5, i, 4).unwrap());
let mut out = [zero; 4];
let n = mahler_coefficients(&values, &mut out).unwrap();
println!("{:?}", out[..n].iter().map(|c| (c.valuation(), c.unit(), c.precision())).collect::<Vec<_>>());"#,
        &shown,
    );
}

#[test]
fn readme_function_example_mahler_values() {
    use ricemath_padic::{Padic, from_integer, mahler_values};

    let zero = Padic::zero(5, 4).unwrap();
    let coeffs = [0, 1, 2, 0].map(|i| from_integer(5, i, 4).unwrap());
    let mut out = [zero; 4];
    let n = mahler_values(&coeffs, &mut out).unwrap();
    let shown = format!(
        "{:?}",
        out[..n]
            .iter()
            .map(|c| (c.valuation(), c.unit(), c.precision()))
            .collect::<Vec<_>>()
    );
    readme_example(
        "mahler_values",
        r#"use ricemath_padic::{Padic, from_integer, mahler_values};

let zero = Padic::zero(5, 4).unwrap();
let coeffs = [0, 1, 2, 0].map(|i| from_integer(5, i, 4).unwrap());
let mut out = [zero; 4];
let n = mahler_values(&coeffs, &mut out).unwrap();
println!("{:?}", out[..n].iter().map(|c| (c.valuation(), c.unit(), c.precision())).collect::<Vec<_>>());"#,
        &shown,
    );
}

#[test]
fn readme_function_example_to_rational() {
    use ricemath_padic::{from_rational, to_rational};

    let x = from_rational(5, 1, 3, 4).unwrap();
    let shown = format!("{:?}", to_rational(&x));
    readme_example(
        "to_rational",
        r#"use ricemath_padic::{from_rational, to_rational};

let x = from_rational(5, 1, 3, 4).unwrap();
println!("{:?}", to_rational(&x));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_binomial_padic() {
    use ricemath_padic::binomial_padic;

    let y = binomial_padic(5, 10, 5, 4).unwrap();
    let shown = format!("{:?}", (y.valuation(), y.unit(), y.precision()));
    readme_example(
        "binomial_padic",
        r#"use ricemath_padic::{binomial_padic};

let y = binomial_padic(5, 10, 5, 4).unwrap();
println!("{:?}", (y.valuation(), y.unit(), y.precision()));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_factorial_padic() {
    use ricemath_padic::factorial_padic;

    let y = factorial_padic(5, 10, 4).unwrap();
    let shown = format!("{:?}", (y.valuation(), y.unit(), y.precision()));
    readme_example(
        "factorial_padic",
        r#"use ricemath_padic::{factorial_padic};

let y = factorial_padic(5, 10, 4).unwrap();
println!("{:?}", (y.valuation(), y.unit(), y.precision()));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_factorial_unit() {
    use ricemath_padic::factorial_unit;

    let y = factorial_unit(5, 10, 4).unwrap();
    let shown = format!("{:?}", (y.valuation(), y.unit(), y.precision()));
    readme_example(
        "factorial_unit",
        r#"use ricemath_padic::{factorial_unit};

let y = factorial_unit(5, 10, 4).unwrap();
println!("{:?}", (y.valuation(), y.unit(), y.precision()));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_morita_gamma() {
    use ricemath_padic::{from_integer, morita_gamma};

    let x = from_integer(5, 3, 4).unwrap();
    let y = morita_gamma(&x).unwrap();
    let shown = format!("{:?}", (y.valuation(), y.unit(), y.precision()));
    readme_example(
        "morita_gamma",
        r#"use ricemath_padic::{from_integer, morita_gamma};

let x = from_integer(5, 3, 4).unwrap();
let y = morita_gamma(&x).unwrap();
println!("{:?}", (y.valuation(), y.unit(), y.precision()));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_hensel_lift() {
    use ricemath_padic::hensel_lift;

    let y = hensel_lift(5, &[-6, 0, 1], 1, 4).unwrap();
    let shown = format!("{:?}", (y.valuation(), y.unit(), y.precision()));
    readme_example(
        "hensel_lift",
        r#"use ricemath_padic::{hensel_lift};

let y = hensel_lift(5, &[-6, 0, 1], 1, 4).unwrap();
println!("{:?}", (y.valuation(), y.unit(), y.precision()));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_hensel_lift_general() {
    use ricemath_padic::hensel_lift_general;

    let y = hensel_lift_general(5, &[-6, 0, 1], 1, 1, 4).unwrap();
    let shown = format!("{:?}", (y.valuation(), y.unit(), y.precision()));
    readme_example(
        "hensel_lift_general",
        r#"use ricemath_padic::{hensel_lift_general};

let y = hensel_lift_general(5, &[-6, 0, 1], 1, 1, 4).unwrap();
println!("{:?}", (y.valuation(), y.unit(), y.precision()));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_newton_polygon() {
    use ricemath_padic::newton_polygon;

    let mut out = [(0u32, 0u32); 3];
    let n = newton_polygon(5, &[5, 0, 1], &mut out).unwrap(); // x^2 + 5
    let shown = format!("{:?}", &out[..n]);
    readme_example(
        "newton_polygon",
        r#"use ricemath_padic::{newton_polygon};

let mut out = [(0u32, 0u32); 3];
let n = newton_polygon(5, &[5, 0, 1], &mut out).unwrap(); // x^2 + 5
println!("{:?}", &out[..n]);"#,
        &shown,
    );
}

#[test]
fn readme_function_example_root_valuations() {
    use ricemath_padic::root_valuations;

    let mut out = [(0i64, 0u64, 0u32); 3];
    let n = root_valuations(5, &[5, 0, 1], &mut out).unwrap(); // x^2 + 5
    let shown = format!("{:?}", &out[..n]);
    readme_example(
        "root_valuations",
        r#"use ricemath_padic::{root_valuations};

let mut out = [(0i64, 0u64, 0u32); 3];
let n = root_valuations(5, &[5, 0, 1], &mut out).unwrap(); // x^2 + 5
println!("{:?}", &out[..n]);"#,
        &shown,
    );
}

#[test]
fn readme_function_example_roots_in_zp() {
    use ricemath_padic::{Padic, roots_in_zp};

    let zero = Padic::zero(5, 4).unwrap();
    let mut out = [zero; 2];
    let n = roots_in_zp(5, &[-6, 0, 1], 4, &mut out).unwrap(); // x^2 - 6
    let shown = format!(
        "{:?}",
        out[..n]
            .iter()
            .map(|c| (c.valuation(), c.unit(), c.precision()))
            .collect::<Vec<_>>()
    );
    readme_example(
        "roots_in_zp",
        r#"use ricemath_padic::{Padic, roots_in_zp};

let zero = Padic::zero(5, 4).unwrap();
let mut out = [zero; 2];
let n = roots_in_zp(5, &[-6, 0, 1], 4, &mut out).unwrap(); // x^2 - 6
println!("{:?}", out[..n].iter().map(|c| (c.valuation(), c.unit(), c.precision())).collect::<Vec<_>>());"#,
        &shown,
    );
}

#[test]
fn readme_function_example_roots_mod_p() {
    use ricemath_padic::roots_mod_p;

    let mut out = [0u64; 2];
    let n = roots_mod_p(5, &[-1, 0, 1], &mut out).unwrap(); // x^2 - 1
    let shown = format!("{:?}", &out[..n]);
    readme_example(
        "roots_mod_p",
        r#"use ricemath_padic::{roots_mod_p};

let mut out = [0u64; 2];
let n = roots_mod_p(5, &[-1, 0, 1], &mut out).unwrap(); // x^2 - 1
println!("{:?}", &out[..n]);"#,
        &shown,
    );
}

#[test]
fn readme_function_example_simple_roots() {
    use ricemath_padic::{Padic, simple_roots};

    let zero = Padic::zero(5, 4).unwrap();
    let mut out = [zero; 2];
    let n = simple_roots(5, &[-6, 0, 1], 4, &mut out).unwrap(); // x^2 - 6
    let shown = format!(
        "{:?}",
        out[..n]
            .iter()
            .map(|c| (c.valuation(), c.unit(), c.precision()))
            .collect::<Vec<_>>()
    );
    readme_example(
        "simple_roots",
        r#"use ricemath_padic::{Padic, simple_roots};

let zero = Padic::zero(5, 4).unwrap();
let mut out = [zero; 2];
let n = simple_roots(5, &[-6, 0, 1], 4, &mut out).unwrap(); // x^2 - 6
println!("{:?}", out[..n].iter().map(|c| (c.valuation(), c.unit(), c.precision())).collect::<Vec<_>>());"#,
        &shown,
    );
}

#[test]
fn readme_function_example_exp() {
    use ricemath_padic::{exp, from_integer};

    let x = from_integer(5, 5, 4).unwrap();
    let y = exp(&x).unwrap();
    let shown = format!("{:?}", (y.valuation(), y.unit(), y.precision()));
    readme_example(
        "exp",
        r#"use ricemath_padic::{exp, from_integer};

let x = from_integer(5, 5, 4).unwrap();
let y = exp(&x).unwrap();
println!("{:?}", (y.valuation(), y.unit(), y.precision()));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_is_nth_power() {
    use ricemath_padic::{from_integer, is_nth_power};

    let x = from_integer(5, 6, 4).unwrap();
    let shown = format!("{:?}", is_nth_power(&x, 2));
    readme_example(
        "is_nth_power",
        r#"use ricemath_padic::{from_integer, is_nth_power};

let x = from_integer(5, 6, 4).unwrap();
println!("{:?}", is_nth_power(&x, 2));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_log() {
    use ricemath_padic::{from_integer, log};

    let x = from_integer(5, 6, 4).unwrap();
    let y = log(&x).unwrap();
    let shown = format!("{:?}", (y.valuation(), y.unit(), y.precision()));
    readme_example(
        "log",
        r#"use ricemath_padic::{from_integer, log};

let x = from_integer(5, 6, 4).unwrap();
let y = log(&x).unwrap();
println!("{:?}", (y.valuation(), y.unit(), y.precision()));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_nth_root() {
    use ricemath_padic::{from_integer, nth_root};

    let x = from_integer(5, 6, 4).unwrap();
    let y = nth_root(&x, 2).unwrap();
    let shown = format!("{:?}", (y.valuation(), y.unit(), y.precision()));
    readme_example(
        "nth_root",
        r#"use ricemath_padic::{from_integer, nth_root};

let x = from_integer(5, 6, 4).unwrap();
let y = nth_root(&x, 2).unwrap();
println!("{:?}", (y.valuation(), y.unit(), y.precision()));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_nth_root_count() {
    use ricemath_padic::nth_root_count;

    let shown = format!("{:?}", nth_root_count(5, 2));
    readme_example(
        "nth_root_count",
        r#"use ricemath_padic::{nth_root_count};

println!("{:?}", nth_root_count(5, 2));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_principal_root() {
    use ricemath_padic::{from_integer, principal_root};

    let x = from_integer(5, 6, 4).unwrap();
    let y = principal_root(&x, 3).unwrap();
    let shown = format!("{:?}", (y.valuation(), y.unit(), y.precision()));
    readme_example(
        "principal_root",
        r#"use ricemath_padic::{from_integer, principal_root};

let x = from_integer(5, 6, 4).unwrap();
let y = principal_root(&x, 3).unwrap();
println!("{:?}", (y.valuation(), y.unit(), y.precision()));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_principal_unit() {
    use ricemath_padic::{from_integer, principal_unit};

    let x = from_integer(5, 7, 4).unwrap();
    let y = principal_unit(&x).unwrap();
    let shown = format!("{:?}", (y.valuation(), y.unit(), y.precision()));
    readme_example(
        "principal_unit",
        r#"use ricemath_padic::{from_integer, principal_unit};

let x = from_integer(5, 7, 4).unwrap();
let y = principal_unit(&x).unwrap();
println!("{:?}", (y.valuation(), y.unit(), y.precision()));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_unit_power() {
    use ricemath_padic::{from_integer, unit_power};

    let x = from_integer(5, 6, 4).unwrap();
    let a = from_integer(5, 3, 4).unwrap();
    let y = unit_power(&x, &a).unwrap();
    let shown = format!("{:?}", (y.valuation(), y.unit(), y.precision()));
    readme_example(
        "unit_power",
        r#"use ricemath_padic::{from_integer, unit_power};

let x = from_integer(5, 6, 4).unwrap();
let a = from_integer(5, 3, 4).unwrap();
let y = unit_power(&x, &a).unwrap();
println!("{:?}", (y.valuation(), y.unit(), y.precision()));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_form_discriminant() {
    use ricemath_padic::{form_discriminant, from_integer};

    let a = from_integer(5, 2, 4).unwrap();
    let b = from_integer(5, 5, 4).unwrap();
    let shown = format!("{:?}", form_discriminant(&[a, b]));
    readme_example(
        "form_discriminant",
        r#"use ricemath_padic::{form_discriminant, from_integer};

let a = from_integer(5, 2, 4).unwrap();
let b = from_integer(5, 5, 4).unwrap();
println!("{:?}", form_discriminant(&[a, b]));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_hasse_invariant() {
    use ricemath_padic::{from_integer, hasse_invariant};

    let a = from_integer(5, 2, 4).unwrap();
    let b = from_integer(5, 5, 4).unwrap();
    let shown = format!("{:?}", hasse_invariant(&[a, b]));
    readme_example(
        "hasse_invariant",
        r#"use ricemath_padic::{from_integer, hasse_invariant};

let a = from_integer(5, 2, 4).unwrap();
let b = from_integer(5, 5, 4).unwrap();
println!("{:?}", hasse_invariant(&[a, b]));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_hilbert_symbol() {
    use ricemath_padic::{from_integer, hilbert_symbol};

    let a = from_integer(5, 2, 4).unwrap();
    let b = from_integer(5, 5, 4).unwrap();
    let shown = format!("{:?}", hilbert_symbol(&a, &b));
    readme_example(
        "hilbert_symbol",
        r#"use ricemath_padic::{from_integer, hilbert_symbol};

let a = from_integer(5, 2, 4).unwrap();
let b = from_integer(5, 5, 4).unwrap();
println!("{:?}", hilbert_symbol(&a, &b));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_is_isotropic() {
    use ricemath_padic::{from_integer, is_isotropic};

    let a = from_integer(5, 1, 4).unwrap();
    let b = from_integer(5, -1, 4).unwrap();
    let shown = format!("{:?}", is_isotropic(&[a, b]));
    readme_example(
        "is_isotropic",
        r#"use ricemath_padic::{from_integer, is_isotropic};

let a = from_integer(5, 1, 4).unwrap();
let b = from_integer(5, -1, 4).unwrap();
println!("{:?}", is_isotropic(&[a, b]));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_is_square() {
    use ricemath_padic::{from_integer, is_square};

    let x = from_integer(5, 6, 4).unwrap();
    let shown = format!("{:?}", is_square(&x));
    readme_example(
        "is_square",
        r#"use ricemath_padic::{from_integer, is_square};

let x = from_integer(5, 6, 4).unwrap();
println!("{:?}", is_square(&x));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_sqrt() {
    use ricemath_padic::{from_integer, sqrt};

    let x = from_integer(5, 6, 4).unwrap();
    let y = sqrt(&x).unwrap();
    let shown = format!("{:?}", (y.valuation(), y.unit(), y.precision()));
    readme_example(
        "sqrt",
        r#"use ricemath_padic::{from_integer, sqrt};

let x = from_integer(5, 6, 4).unwrap();
let y = sqrt(&x).unwrap();
println!("{:?}", (y.valuation(), y.unit(), y.precision()));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_square_class() {
    use ricemath_padic::{from_integer, square_class};

    let a = from_integer(5, 10, 4).unwrap();
    let shown = format!("{:?}", square_class(&a));
    readme_example(
        "square_class",
        r#"use ricemath_padic::{from_integer, square_class};

let a = from_integer(5, 10, 4).unwrap();
println!("{:?}", square_class(&a));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_teichmuller() {
    use ricemath_padic::teichmuller;

    let y = teichmuller(5, 2, 4).unwrap();
    let shown = format!("{:?}", (y.valuation(), y.unit(), y.precision()));
    readme_example(
        "teichmuller",
        r#"use ricemath_padic::{teichmuller};

let y = teichmuller(5, 2, 4).unwrap();
println!("{:?}", (y.valuation(), y.unit(), y.precision()));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_binomial_valuation() {
    use ricemath_padic::binomial_valuation;

    let shown = format!("{:?}", binomial_valuation(5, 10, 5));
    readme_example(
        "binomial_valuation",
        r#"use ricemath_padic::{binomial_valuation};

println!("{:?}", binomial_valuation(5, 10, 5));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_factorial_valuation() {
    use ricemath_padic::factorial_valuation;

    let shown = format!("{:?}", factorial_valuation(5, 100));
    readme_example(
        "factorial_valuation",
        r#"use ricemath_padic::{factorial_valuation};

println!("{:?}", factorial_valuation(5, 100));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_padic_abs() {
    use ricemath_padic::padic_abs;

    let shown = format!("{:?}", padic_abs(5, 1, 25));
    readme_example(
        "padic_abs",
        r#"use ricemath_padic::{padic_abs};

println!("{:?}", padic_abs(5, 1, 25));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_rational_valuation() {
    use ricemath_padic::rational_valuation;

    let shown = format!("{:?}", rational_valuation(5, 1, 25));
    readme_example(
        "rational_valuation",
        r#"use ricemath_padic::{rational_valuation};

println!("{:?}", rational_valuation(5, 1, 25));"#,
        &shown,
    );
}

#[test]
fn readme_function_example_valuation() {
    use ricemath_padic::valuation;

    let shown = format!("{:?}", valuation(5, 250));
    readme_example(
        "valuation",
        r#"use ricemath_padic::{valuation};

println!("{:?}", valuation(5, 250));"#,
        &shown,
    );
}

#[test]
fn readme_has_one_example_per_function() {
    let names = [
        "add",
        "div",
        "inverse",
        "mul",
        "neg",
        "pow",
        "sub",
        "from_integer",
        "from_rational",
        "digits",
        "from_digits",
        "mahler_coefficients",
        "mahler_values",
        "to_rational",
        "binomial_padic",
        "factorial_padic",
        "factorial_unit",
        "morita_gamma",
        "hensel_lift",
        "hensel_lift_general",
        "newton_polygon",
        "root_valuations",
        "roots_in_zp",
        "roots_mod_p",
        "simple_roots",
        "exp",
        "is_nth_power",
        "log",
        "nth_root",
        "nth_root_count",
        "principal_root",
        "principal_unit",
        "unit_power",
        "form_discriminant",
        "hasse_invariant",
        "hilbert_symbol",
        "is_isotropic",
        "is_square",
        "sqrt",
        "square_class",
        "teichmuller",
        "binomial_valuation",
        "factorial_valuation",
        "padic_abs",
        "rational_valuation",
        "valuation",
    ];
    for name in names {
        let head = format!("\n### `{name}`\n");
        let section = README
            .split(&head)
            .nth(1)
            .expect("no section")
            .split("\n### ")
            .next()
            .unwrap();
        for key in [
            "**In plain words:**",
            "**Call:**",
            "**Inputs:**",
            "**Result:**",
            "**Errors:**",
            "**Example:**",
            "**Method:**",
        ] {
            assert!(section.contains(key), "{name} has no {key}");
        }
    }
}

use std::process::Command;

fn assistant_checker(mode: Option<&str>) {
    let mut command = Command::new("python3");
    command
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env("PYTHONPATH", "python")
        .args(["tools/check_assistant.py", "pyrmathpadic"]);
    if let Some(mode) = mode {
        command.arg(mode);
    }
    let output = command.output().unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn missing_function_and_wrong_example_are_rejected() {
    // Given broken entries, when checked, then each fault is named.
    assistant_checker(Some("--self-test"));
}

#[test]
fn questions_examples_and_package_copy_match() {
    // Given every question and example, when checked, then all match the package.
    assistant_checker(None);
}
