//! docs/benchmarks.md names the processor family, rustc, the date and the command, and says that the ratio depends on the processor.
//! The page is read at run time; when the crate is unpacked without `docs/`, the test has nothing to check and returns.

use std::path::Path;

fn page() -> Option<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/benchmarks.md");
    std::fs::read_to_string(path).ok()
}

#[test]
fn benchmark_page_names_environment_and_command() {
    let Some(text) = page() else {
        return;
    };
    assert!(text.contains("Processor family:"), "no processor family");
    assert!(text.contains("rustc:"), "no rustc version");
    assert!(text.contains("Date of the runs:"), "no date");
    assert!(
        text.contains("`cargo test --release --lib bench_pow_mod -- --ignored --nocapture`"),
        "no command"
    );
}

#[test]
fn benchmark_page_says_ratio_depends_on_processor_with_range() {
    let Some(text) = page() else {
        return;
    };
    assert!(
        text.contains("The ratio depends on the processor"),
        "no processor sentence"
    );
    assert!(text.contains("1.9 to 2.2"), "measured range missing");
    assert!(
        text.contains("about 1.7 times"),
        "newer processor range missing"
    );
}
