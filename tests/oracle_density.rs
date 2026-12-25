//! Density controls and integer grids are checked without optional oracle packages.

#[cfg(test)]
mod common;
mod tool_present;

use std::io::{self, Write};
use tool_present::tool_present;

/// Given the generator, expanding grids retains anchors and refuses protected outputs.
#[test]
fn density_controls_and_grids() {
    if !tool_present("python3", "--version") {
        return;
    }
    let output = match std::process::Command::new("python3")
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

const CHECK: &str = r"
import argparse
import ast
import contextlib
import heapq
import io
import pathlib
import random
import sys
import tempfile
from itertools import pairwise
from types import SimpleNamespace

source = pathlib.Path('tools/oracle/gen_fixtures.py').read_text()
names = {'grid', 'padic_grid', 'polynomial_grid', 'options', 'add_dense_rows'}
tree = ast.parse(source)
functions = [node for node in tree.body if isinstance(node, ast.FunctionDef) and node.name in names]
assert {node.name for node in functions} == names
exec(compile(ast.Module(body=functions, type_ignores=[]), '<density helpers>', 'exec'))
FIX = pathlib.Path('tests/fixtures').resolve()
DENSITY = [1]
anchors = [8, -10, 0, 8]
assert grid(anchors) == anchors
DENSITY[0] = 10
expanded = grid(anchors)
assert set(expanded) == set(range(-10, 9))
assert expanded[:len(anchors)] == anchors
assert len(set(grid([0, 1000]))) == 20
pairs = [(1, 3), (10, 20)]
assert set(pairs) <= set(grid(pairs))
assert len(grid(pairs)) == 20
assert grid([1]) == [1]
for prime in (2, 3, 101):
    anchors = [(0, 1, 4), (2, prime**4 - 1, 4), (7, 0, 0)]
    expanded = padic_grid(prime, anchors)
    assert set(anchors) <= set(expanded)
    assert len(expanded) == min(30, 2 * (prime**4 - prime**3) + 1)
    assert all(u == 0 or (0 < u < prime**r and u % prime) for _, u, r in expanded)
    assert expanded == padic_grid(prime, anchors)
assert len(polynomial_grid({'square': [-2, 0, 1]})) > 1
polys = polynomial_grid({'bounds': [-(2**63), 2**63 - 1, 1]})
assert all(-(2**63) <= c < 2**63 for poly in polys.values() for c in poly)

sys.argv = ['generator', '--date', '2026-12-01']
args, out = options()
assert args.density == 1 and out == FIX
for extra in (['--density', '0'], ['--density', '-1'], ['--density', '1.5'],
              ['--density', '10'], ['--density', '10', '--out', str(FIX)],
              ['--density', '10', '--out', str(FIX / 'nested')]):
    sys.argv = ['generator', '--date', '2026-12-01', *extra]
    with contextlib.redirect_stderr(io.StringIO()):
        try:
            options()
        except SystemExit as error:
            assert error.code == 2
        else:
            raise AssertionError(extra)
sys.argv = ['generator', '--date', '2026-12-01', '--density', '10', '--out', 'target/dense']
args, out = options()
assert args.density == 10 and out == pathlib.Path('target/dense').resolve()
with tempfile.TemporaryDirectory() as temporary:
    destination = pathlib.Path(temporary)
    for name in ('exact.tsv', 'MANIFEST'):
        link = destination / name
        link.symlink_to(FIX / name)
        sys.argv = ['generator', '--date', '2026-12-01', '--density', '10', '--out', temporary]
        with contextlib.redirect_stderr(io.StringIO()):
            try:
                options()
            except SystemExit as error:
                assert error.code == 2
            else:
                raise AssertionError('protected file symlink accepted')
        link.unlink()


RNG = random.Random(20261201)
ROWS = [SimpleNamespace(fn='example', p=3, args='1', case='base')]
def family():
    ROWS.extend([SimpleNamespace(fn='example', p=3, args=str(n), case='sample')
                 for n in (1, 2, 2, 3)])
add_dense_rows(10, (family,))
assert [row.args for row in ROWS] == ['1', '2', '3']
assert ROWS[0].case == 'base' and ROWS[1].case == 'sample_dense'
";
