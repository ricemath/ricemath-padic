//! Assistant descriptions cover the Python API, examples, and question search.

#[cfg(test)]
mod common;

use std::process::Command;

fn checker(mode: Option<&str>) {
    let mut command = Command::new("python3");
    command
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env("PYTHONPATH", "python")
        .args(["tools/check_assistant.py", "pyrmathpadic"]);
    if let Some(mode) = mode {
        command.arg(mode);
    }
    let output = command.output().expect("run the assistant checker");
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
    checker(Some("--self-test"));
}

#[test]
fn questions_examples_and_package_copy_match() {
    // Given every question and example, when checked, then all match the package.
    checker(None);
}
