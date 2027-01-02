//! Static checks of the Blood replay files (`tests/features/padic_blood_replay.feature`).
//! The crate file has no `blood/` folder: each test ends early then. No program is started.

use std::fs;
use std::path::Path;

fn blood_folder() -> bool {
    if Path::new("blood/check").is_dir() {
        return true;
    }
    println!("blood/ is absent: the check is skipped");
    false
}

#[test]
fn example_holds_no_file_read_and_no_result() {
    let text = fs::read_to_string("examples/blood_table.rs").unwrap();
    assert!(!text.contains("std::fs") && !text.contains("include_str"));
    for name in [
        "from_integer",
        "from_rational",
        "valuation",
        "rational_valuation",
        "factorial_valuation",
        "binomial_valuation",
        "padic_abs",
        "Padic_new",
        "Padic_zero",
        "Error_display",
        "morita_gamma",
        "factorial_unit",
        "factorial_padic",
        "binomial_padic",
        "sqrt",
        "is_square",
        "teichmuller",
        "hilbert_symbol",
        "square_class",
        "form_discriminant",
        "hasse_invariant",
        "is_isotropic",
    ] {
        assert!(text.contains(name), "{name}");
    }
    assert!(text.contains("#count") && text.contains("#total"));
}

#[test]
fn check_program_ends_with_the_error_line() {
    if !blood_folder() {
        return;
    }
    let main = fs::read_to_string("blood/check/main.blood").unwrap();
    assert!(main.contains("ERROR: the Blood functions and the table"));
    assert!(main.contains("compared $compared lines"));
    let package = fs::read_to_string("blood/check/package.blood").unwrap();
    assert!(package.contains("entry: \"check.main\""));
    assert!(package.contains("caps: [.Env, .Fs, .Stdio]"));
}

#[test]
fn blood_sources_have_no_foreign_linkage() {
    if !blood_folder() {
        return;
    }
    for dir in ["blood/check", "blood/padic"] {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let text = fs::read_to_string(&path).unwrap();
            for word in ["extern", "ffi", "@export", "@c_fn"] {
                let found = if word.starts_with('@') {
                    text.contains(word)
                } else {
                    text.split(|c: char| !c.is_alphanumeric() && c != '_')
                        .any(|token| token == word)
                };
                assert!(!found, "{} has {word}", path.display());
            }
        }
    }
}
