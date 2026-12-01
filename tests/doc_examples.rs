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
            assert!(!file.contains("://"), "external link in {}", page.display());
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
    let groups = readme.split("## What you can compute").nth(1).unwrap();
    for line in groups.split("## Install").next().unwrap().lines() {
        if let Some((_, target)) = line.split_once("](docs/guide/") {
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
