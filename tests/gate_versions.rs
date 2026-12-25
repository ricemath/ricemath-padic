//! Tests of the gate step that compares the Python package version with the crate version (needs
//! `python3`, as the gate does). The script under test is read from `tools/gate.sh`. The crates.io
//! package has no `tools/`: there the tests do nothing.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Output};
use std::{fs, io};

mod tool_present;

use tool_present::tool_present;

const STEP: &str =
    "step \"Python package version equals the crate version\"\npython3 -I - <<'PY'\n";

/// Runs the gate step in a scratch tree with these two versions. `None`: there is no gate here.
fn check(name: &str, crate_version: &str, python_version: &str) -> io::Result<Option<Output>> {
    if !tool_present("python3", "--version") {
        return Ok(None);
    }
    let gate = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate.sh");
    if !gate.exists() {
        return Ok(None);
    }
    let gate = fs::read_to_string(gate)?;
    let script = gate
        .split_once(STEP)
        .and_then(|(_, rest)| rest.split_once("\nPY\n"))
        .map(|(script, _)| script)
        .ok_or_else(|| io::Error::other("tools/gate.sh has no version step"))?;
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::create_dir_all(root.join("python"))?;
    fs::write(
        root.join("Cargo.toml"),
        format!("[package]\nversion = \"{crate_version}\"\n"),
    )?;
    fs::write(
        root.join("python/pyproject.toml"),
        format!("[project]\nversion = \"{python_version}\"\n"),
    )?;
    match Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(root)
        .output()
    {
        Ok(output) => Ok(Some(output)),
        Err(error) => {
            let _ = writeln!(std::io::stderr(), "SKIP: python3 cannot start: {error}");
            Ok(None)
        }
    }
}

#[test]
fn equal_versions_pass() -> io::Result<()> {
    // Given equal versions, when the gate step runs, then it passes.
    if let Some(out) = check("gate_versions_equal", "1.2.3", "1.2.3")? {
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    Ok(())
}

#[test]
fn different_python_version_fails() -> io::Result<()> {
    // Given a Python version that differs from the crate, when the gate step runs, then it fails.
    if let Some(out) = check("gate_versions_differ", "1.2.3", "1.2.2")? {
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(1), "{err}");
        assert!(
            err.contains("version 1.2.2 differs from Cargo.toml version 1.2.3"),
            "{err}"
        );
    }
    Ok(())
}
