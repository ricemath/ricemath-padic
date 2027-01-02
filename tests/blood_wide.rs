//! Static checks of `tests/features/padic_blood_wide.feature`. No program is started.

use std::fs;
use std::path::Path;

fn read(path: &str) -> Option<String> {
    if !Path::new("blood/padic").is_dir() {
        println!("blood/ is absent: the check is skipped");
        return None;
    }
    Some(fs::read_to_string(path).unwrap())
}

#[test]
fn wide_type_is_private_and_tested() {
    let Some(src) = read("blood/padic/wide.blood") else {
        return;
    };
    assert!(src.contains("priv struct Wide"));
    assert!(!src.contains("pub struct Wide") && !src.contains("pub fn wide"));
    for f in [
        "wide_add",
        "wide_sub",
        "wide_mul64",
        "wide_checked_mul",
        "wide_div",
    ] {
        assert!(src.contains(&format!("priv fn {f}")), "{f}");
    }
    let tests = read("blood/padic/wide_tests.blood").unwrap();
    assert!(tests.contains("carry borrow") && tests.contains("division"));
    assert!(tests.contains("std.u64.MAX"));
}

#[test]
fn no_native_library_in_blood_folder() {
    let Some(_) = read("blood/padic/wide.blood") else {
        return;
    };
    for name in ["wide.blood", "wide_tests.blood", "package.blood"] {
        let text = fs::read_to_string(format!("blood/padic/{name}")).unwrap();
        assert!(!text.contains("extern") && !text.contains("ffi"), "{name}");
    }
}
