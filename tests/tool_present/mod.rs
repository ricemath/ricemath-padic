//! Helper: does a program start? Used by tests that need a program other than Rust.

/// True when `program` starts. In the gate a missing program is an error, not a skip.
/// The SKIP line is a test diagnostic, so the `print_stderr` lint is allowed here.
#[expect(clippy::print_stderr, reason = "the SKIP line is a test diagnostic")]
pub(crate) fn tool_present(program: &str, version_argument: &str) -> bool {
    let starts = std::process::Command::new(program)
        .arg(version_argument)
        .output()
        .is_ok_and(|o| o.status.success());
    assert!(
        starts || std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
        "the gate needs {program}"
    );
    if !starts {
        eprintln!("SKIP: {program} is not installed");
    }
    starts
}
