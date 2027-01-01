//! Regression checks for lint standard v1, using only the gate's Python standard library.

#[cfg(test)]
mod common;

use std::io::{self, Write};
use std::process::Command;

mod tool_present;

use tool_present::tool_present;

/// Given conditional lint attributes, every exception and forbidden allow is observed.
#[test]
fn conditional_lint_attributes_are_all_checked() {
    if !tool_present("python3", "--version") {
        return;
    }
    let output = match Command::new("python3")
        .args(["-I", "-c", CHECK])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
    {
        Ok(output) => output,
        Err(error) => {
            let _ = writeln!(io::stderr(), "SKIP: python3 cannot start: {error}");
            return;
        }
    };
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

const CHECK: &str = r###"
import pathlib
import runpy
import tempfile

checker = runpy.run_path('tools/lint/check_lints.py')
attributes = checker['attributes']
source = '#[cfg_attr(test, expect(dead_code, reason = "test"), allow(unused_imports))]'
assert attributes(source) == [
    ('expect', 'dead_code, reason = "test"'), ('allow', 'unused_imports')]
source = '#[cfg_attr(test, cfg_attr(unix, allow(dead_code)), expect(unused, reason = "test"))]'
assert [kind for kind, _ in attributes(source)] == ['allow', 'expect']
source = '#![expect(dead_code, reason = "a ) and allow(unused) [ text")]'
assert attributes(source) == [('expect', 'dead_code, reason = "a ) and allow(unused) [ text"')]
source = '#[expect(dead_code, reason = r##"a ) and allow(unused) [ text"##)]'
assert attributes(source) == [('expect', 'dead_code, reason = r##"a ) and allow(unused) [ text"##')]
with tempfile.TemporaryDirectory() as temporary:
    root = pathlib.Path(temporary)
    (root / 'src').mkdir()
    (root / 'src/lib.rs').write_text(
        '#[cfg_attr(test, expect(dead_code, reason = "test"), allow(unused_imports))]')
    faults = []
    counts = checker['rule_3_4'](root, faults)
    assert counts == {'src/lib.rs': 1}, counts
    assert faults == ['src/lib.rs: holds an allow lint attribute'], faults
"###;

/// Given this file and the lint baseline, when the checker reads them, then no
/// `dead_code` expect is counted and this file is absent from the baseline.
#[test]
fn this_file_has_no_counted_dead_code_expect() {
    if !tool_present("python3", "--version") {
        return;
    }
    let output = match Command::new("python3")
        .args(["-I", "-c", NO_DEAD_CODE])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
    {
        Ok(output) => output,
        Err(error) => {
            let _ = writeln!(io::stderr(), "SKIP: python3 cannot start: {error}");
            return;
        }
    };
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

const NO_DEAD_CODE: &str = r"
import pathlib
import runpy
checker = runpy.run_path('tools/lint/check_lints.py')
root = pathlib.Path('.')
text = (root / 'tests/lint_standard.rs').read_text(encoding='utf-8')
dead = [
    body
    for kind, body in checker['attributes'](text)
    if kind == 'expect' and 'dead_code' in body.split('reason', 1)[0]
]
assert dead == [], dead
faults = []
baseline = checker['read_baseline'](root, faults)
assert faults == [], faults
assert 'tests/lint_standard.rs' not in baseline
full, _total = checker['check'](root)
assert full == [], full
";

/// Given no Ruff on PATH, when the checker resolves it, then it records a failure.
#[test]
fn missing_ruff_is_a_fault() {
    if !tool_present("python3", "--version") {
        return;
    }
    let output = Command::new("python3")
        .args([
            "-I",
            "-c",
            r"
import os
import pathlib
import runpy
checker = runpy.run_path('tools/lint/check_lints.py')
os.environ['PATH'] = ''
faults = []
assert checker['ruff_pairs'](pathlib.Path('.'), faults) is None
assert faults == ['MISSING TOOL: ruff'], faults
",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 starts");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[path = "random_inputs/mod.rs"]
mod random_inputs;
