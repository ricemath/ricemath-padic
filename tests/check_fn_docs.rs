//! Tests of the gate script `tools/lint/check_fn_docs.py` (needs `python3`, as the gate does).

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::{fs, io};

mod tool_present;

use tool_present::tool_present;

/// Runs the script on the crate root `root`. Returns `None` after a SKIP line when python3 cannot start.
fn check(root: &Path) -> Option<Output> {
    if !tool_present("python3", "--version") {
        return None;
    }
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint/check_fn_docs.py");
    match Command::new("python3")
        .arg("-I")
        .arg(script)
        .arg(root)
        .output()
    {
        Ok(output) => Some(output),
        Err(error) => {
            let _ = writeln!(std::io::stderr(), "SKIP: python3 cannot start: {error}");
            None
        }
    }
}

/// Writes `source` as `src/deep/a.rs` of a scratch crate root and returns the root.
fn scratch(name: &str, source: &str) -> io::Result<PathBuf> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::create_dir_all(root.join("src/deep"))?;
    fs::write(root.join("src/deep/a.rs"), source)?;
    Ok(root)
}

#[test]
fn the_crate_passes() {
    let Some(out) = check(Path::new(env!("CARGO_MANIFEST_DIR"))) else {
        return;
    };
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn missing_sections_are_reported() -> io::Result<()> {
    let source = "\
/// A.
///
/// ```
/// # Usage
/// ```
/// # Examples
#[must_use]
pub const fn a() -> u8 {
    0
}

/// B.
/// # Usage
/// # Examples
/// # See also
pub fn b(
    x: [u8; 2],
) -> Result<u8, ()> {
    Err(())
}
";
    let Some(out) = check(&scratch("fn_docs_bad", source)?) else {
        return Ok(());
    };
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{err}");
    assert!(
        err.contains("src/deep/a.rs:8: pub fn a: missing # Usage, # See also\n"),
        "{err}"
    );
    assert!(
        err.contains("src/deep/a.rs:16: pub fn b: missing # Errors\n"),
        "{err}"
    );
    Ok(())
}

#[test]
fn complete_sections_pass() -> io::Result<()> {
    let source = "\
/// A.
/// # Usage
/// # Examples
/// # See also
// A plain comment and a long attribute do not end the block.
#[cfg_attr(
    test,
    must_use
)]
pub fn a(f: fn() -> Result<u8, ()>) -> u8 {
    0
}

pub(crate) fn private() {}
";
    let Some(out) = check(&scratch("fn_docs_good", source)?) else {
        return Ok(());
    };
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(())
}
