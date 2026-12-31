//! The Rust blocks of docs/pages/examples.md: each block gives the printed result of its page.

fn example_1() -> String {
    use ricemath_padic::factorial_valuation;

    let p = 5; // Prime base 5; the count is dimensionless.
    let count = factorial_valuation(p, 100).unwrap(); // Factors of 5 in 100!.
    format!("factors of 5 in 100!: {count}")
}

fn example_2() -> String {
    use ricemath_padic::{hensel_lift, roots_mod_p};

    let p = 5; // Prime base 5; the coefficients are dimensionless.
    let coeffs = [-1, 0, 1]; // x^2 - 1; constant coefficient first.
    let mut residues = [0; 2]; // Room for both roots of a degree-2 polynomial.
    let count = roots_mod_p(p, &coeffs, &mut residues).unwrap();
    let units: Vec<_> = residues[..count]
        .iter()
        .map(|&a0| hensel_lift(p, &coeffs, a0, 4).unwrap().unit())
        .collect();
    format!("roots: {count}, residues modulo 5^4: {units:?}")
}

fn example_3() -> String {
    use ricemath_padic::binomial_valuation;

    let p = 5; // Prime base 5; the count is dimensionless.
    let count = binomial_valuation(p, 25, 5).unwrap(); // Power of 5 in C(25, 5).
    format!("power of 5 in C(25, 5): {count}")
}

/// Return the text of the first fenced block that opens with `open` in `section`.
fn block<'a>(section: &'a str, open: &str) -> Option<&'a str> {
    let start = section.split_once(open)?.1;
    Some(start.split("\n```").next()?.trim_matches('\n'))
}

/// Return the body text of the function `name` in this file, indentation removed.
fn body_of(source: &str, name: &str) -> String {
    let marker = format!("fn {name}() -> String {{\n");
    let body = source
        .split_once(&marker)
        .expect("the example function exists")
        .1
        .split("\n}")
        .next()
        .expect("the example function ends");
    body.lines()
        .map(|line| line.strip_prefix("    ").unwrap_or(line))
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

#[test]
fn examples_page_results_and_code_match() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs").is_dir() {
        println!("docs/ is not in this copy: the examples page is not checked here");
        return;
    }
    let page = std::fs::read_to_string(root.join("docs/pages/examples.md"))
        .expect("docs/pages/examples.md is present");
    let source = std::fs::read_to_string(root.join("tests/examples_page.rs"))
        .expect("tests/examples_page.rs is present");
    let outputs = [example_1(), example_2(), example_3()];
    let names = ["example_1", "example_2", "example_3"];
    let sections: Vec<&str> = page.split("\n## ").skip(1).collect();
    assert_eq!(sections.len(), names.len(), "one section per example");
    for ((section, name), output) in sections.iter().zip(names).zip(outputs) {
        let code = block(section, "```rust\n").expect("a Rust block");
        assert_eq!(code, body_of(&source, name), "code differs: {name}");
        let printed = block(section, "```text\n").expect("a printed result");
        assert_eq!(printed, output, "printed result differs: {name}");
        assert!(
            block(section, "```python\n").is_some(),
            "a Python block: {name}"
        );
    }
}
