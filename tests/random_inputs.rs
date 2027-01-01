//! Random-input checker contract tests, exercised through its standard-library self-test.

#[cfg(test)]
mod common;

use std::process::Command;

#[test]
fn random_input_contract() {
    let output = Command::new("python3")
        .args(["-I", "tools/random_check.py", "--self-test"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 is required for the random-input checker");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("random check: self-test passed"));
}
