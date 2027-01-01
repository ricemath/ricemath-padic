//! Random-input checker contract tests, exercised through its standard-library self-test.

#[cfg(test)]
#[path = "../common/mod.rs"]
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

#[test]
fn gate_rejects_missing_python() {
    let output = Command::new("bash")
        .args([
            "-c",
            "set -euo pipefail; step() { :; }; PATH=/nonexistent; . tools/gate.d/40-random-inputs.sh",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("bash is required for the gate");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("MISSING TOOL: python3"));
}

#[test]
fn gate_rejects_an_empty_table() {
    let output = Command::new("bash")
        .args(["-c", EMPTY_TABLE])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("bash is required for the gate");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("random check: table has no case"));
}

const EMPTY_TABLE: &str = r#"
set -euo pipefail
step() { :; }
python3() {
    if [ "${2:-}" = tools/random_check.py ]; then
        if [ "${3:-}" = --table ]; then
            printf '# seed 17\n' > "$4"
        fi
        return 0
    fi
    command python3 "$@"
}
. tools/gate.d/40-random-inputs.sh
"#;

#[test]
fn cli_rejects_a_missing_library() {
    let output = Command::new("python3")
        .args([
            "-I",
            "tools/random_check.py",
            "--library",
            "target/nonexistent-random-check-library.so",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 is required for the random-input checker");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("missing C library"));
}
