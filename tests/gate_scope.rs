//! Runs the self-test of the review gate scope (`tools/gate_scope.py`). The crate package has no
//! `tools/`; standalone package users may run without repository tools.
use std::path::Path;
use std::process::Command;

/// The rules of `tools/gate_scope.py` pass their own self-test.
#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.is_file() {
        assert_ne!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref(),
            Ok("1"),
            "gate requires tools/gate_scope.py"
        );
        eprintln!("tools/gate_scope.py is not in this package");
        return;
    }
    let Ok(out) = Command::new("python3")
        .arg("-I")
        .arg(&script)
        .arg("--self-test")
        .current_dir(root)
        .output()
    else {
        assert_ne!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref(),
            Ok("1"),
            "MISSING TOOL: python3"
        );
        eprintln!("python3 is not installed");
        return;
    };
    assert!(
        out.status.success(),
        "gate_scope self-test failed: {}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
