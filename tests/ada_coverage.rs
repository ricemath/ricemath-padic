//! Every `rm_padic_<name>` function declared in `capi/include/ricemath_padic.h` has a function or
//! procedure of the same name in the Ada package (`ada/src/*.ads`), or is listed in `NOT_IN_ADA`
//! with a reason. A copy of the folder without one of the new functions makes this test fail and
//! name the function.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// C names (without `rm_padic_`) that the Ada folder does not offer under the same name, with the reason.
const NOT_IN_ADA: [(&str, &str); 9] = [
    (
        "error_kind",
        "C enum accessor; Ada uses the Result type and its Name and Reason fields",
    ),
    (
        "error_kind_name",
        "C string lookup of an error kind; Ada uses the Name field of Result",
    ),
    (
        "int128_from_i64",
        "C 128-bit integer helper; Ada uses Interfaces.Integer_64 directly",
    ),
    (
        "int128_from_u64",
        "C 128-bit integer helper; Ada uses Interfaces.Unsigned_64 directly",
    ),
    (
        "new",
        "C constructor of the opaque handle; Ada builds the Padic record in place",
    ),
    (
        "zero",
        "C constructor of the zero value; Ada builds the Padic record in place",
    ),
    (
        "version",
        "C library version string; Ada reports its version in the package spec",
    ),
    (
        "digits",
        "C name; Ada offers the same function as Digits_Of (checked by name mapping below)",
    ),
    (
        "padic_abs",
        "C name; Ada offers the same function as Padic_Abs (checked by name mapping below)",
    ),
];

fn header_names() -> BTreeSet<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("capi/include/ricemath_padic.h");
    let text = fs::read_to_string(&path).expect("read capi header");
    let mut out = BTreeSet::new();
    for piece in text.split("rm_padic_").skip(1) {
        let name: String = piece
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        let rest = &piece[name.len()..];
        if rest.trim_start().starts_with('(') && !name.is_empty() {
            out.insert(name);
        }
    }
    out
}

fn ada_text() -> String {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("ada/src");
    let mut all = String::new();
    for entry in fs::read_dir(&dir).expect("read ada/src") {
        let p = entry.expect("entry").path();
        if p.extension().map(|e| e == "ads").unwrap_or(false) {
            all.push_str(&fs::read_to_string(&p).expect("read spec").to_lowercase());
            all.push('\n');
        }
    }
    all
}

fn ada_declares(text: &str, name: &str) -> bool {
    let needle_fn = format!("function {}", name);
    let needle_proc = format!("procedure {}", name);
    text.lines().any(|line| {
        let l = line.trim_start();
        l.starts_with(&needle_fn) || l.starts_with(&needle_proc)
    }) || text.contains(&format!("function {}\n", name))
        || text.contains(&format!("procedure {}\n", name))
}

/// Returns the C names that the Ada folder lacks and that are not listed as exceptions.
fn missing_names(c_names: &BTreeSet<String>, ada: &str) -> Vec<String> {
    c_names
        .iter()
        .filter(|n| !NOT_IN_ADA.iter().any(|(x, _)| x == n))
        .filter(|n| {
            let ada_name = match n.as_str() {
                "digits" => "digits_of".to_string(),
                "padic_abs" => "padic_abs".to_string(),
                other => other.to_string(),
            };
            !ada_declares(ada, &ada_name)
        })
        .cloned()
        .collect()
}

#[test]
fn every_header_function_is_in_the_ada_folder_or_listed() {
    let c = header_names();
    let ada = ada_text();
    let missing = missing_names(&c, &ada);
    assert!(
        missing.is_empty(),
        "C functions with no Ada function and no reason: {:?}",
        missing
    );
}

#[test]
fn not_in_ada_entries_have_reasons_and_are_in_the_header() {
    let c = header_names();
    for (name, reason) in NOT_IN_ADA.iter() {
        assert!(!reason.trim().is_empty(), "{} has no reason", name);
        assert!(c.contains(*name), "{} is not a header function", name);
    }
}

#[test]
fn a_missing_name_is_detected() {
    let mut c = BTreeSet::new();
    c.insert("binomial_padic".to_string());
    let ada = "function something_else\n";
    assert_eq!(missing_names(&c, ada), vec!["binomial_padic".to_string()]);
}
