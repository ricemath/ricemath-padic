//! Oracle route and deterministic sampling contracts without optional Python packages.

#[cfg(test)]
mod common;
mod tool_present;

use std::io::{self, Write};
use tool_present::tool_present;

#[test]
fn oracle_routes_and_seeded_sampling_keep_their_results() {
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
import ast
import pathlib
import random
from collections.abc import Callable
from dataclasses import dataclass
from types import SimpleNamespace

# Given isolated generator helpers, when routes run, then their results and order stay exact.
source = pathlib.Path('tools/oracle/gen_fixtures.py').read_text()
names = {'FixtureRandom', 'Routes', 'Row', 'add_row', 'pad', 'show', 'rand_unit', 'rand_padic'}
nodes = [n for n in ast.parse(source).body
         if isinstance(n, (ast.FunctionDef, ast.ClassDef)) and n.name in names]
assert {n.name for n in nodes} == names
exec(compile(ast.Module(body=nodes, type_ignores=[]), '<oracle helpers>', 'exec'))

class Fail(Exception):
    def __init__(self, kind):
        self.kind = kind

F = SimpleNamespace(Fail=Fail, max_precision=lambda p: 4)
ROWS = []
COUNT = {'s': 0, 'x': 0}
calls = []
def route(name, result=7, error=None):
    def run():
        calls.append(name)
        if error is not None:
            raise Fail(error)
        return result
    return run

def record(routes):
    add_row('example', 'case', 3, [(0, 1, 2), True], routes)

record(Routes(route('o'), route('s'), route('x')))
assert calls == ['o', 's', 'x']
assert ROWS[-1] == Row('example', 'case', 3, '0:1:2;1', '-', '7', '7')
assert COUNT == {'s': 1, 'x': 1}
record(Routes(route('o', result=False)))
assert ROWS[-1].o == '0' and ROWS[-1].x == '-'
for error in ('NoValue', 'InvalidInput:p'):
    calls.clear()
    record(Routes(route('o', error=error), route('s', error=error), route('x')))
    assert calls == (['o', 's'] if error == 'NoValue' else ['o'])
    assert ROWS[-1].error == error and ROWS[-1].o == '-'
for second, exception in ((route('s', error='InvalidInput:p'), AssertionError),
                          (route('s'), SystemExit)):
    try:
        record(Routes(route('o', error='NoValue'), second))
    except exception:
        pass
    else:
        raise AssertionError('route disagreement accepted')
for routes in (Routes(route('o'), route('s', result=8)),
               Routes(route('o'), None, route('x', result=8))):
    try:
        record(routes)
    except SystemExit:
        pass
    else:
        raise AssertionError('successful route disagreement accepted')

# Given the fixed seed, when fixture sampling runs, then the original PRNG stream is retained.
RNG = FixtureRandom(20261201)
reference = random.Random(20261201)
for _ in range(100):
    assert RNG.random() == reference.random()
    assert RNG.randrange(1, 3**8) == reference.randrange(1, 3**8)
    assert RNG.randint(-5, 8) == reference.randint(-5, 8)
RNG.seed(20261201)
reference.seed(20261201)
for _ in range(20):
    r = reference.randint(1, 4)
    v = reference.randint(-5, 8)
    while True:
        unit = reference.randrange(1, 3**r)
        if unit % 3:
            break
    assert rand_padic(3) == (v, unit, r)

# Given a fixture sampler, when it selects units, then rejection preserves the seeded stream.
for p in (2, 3, 101):
    RNG.seed(20261201)
    reference.seed(20261201)
    for r in (1, 2, 4):
        for _ in range(20):
            unit = reference.randrange(1, p**r)
            while unit % p == 0:
                unit = reference.randrange(1, p**r)
            assert RNG.unit(p, r) == unit
    assert RNG.getstate() == reference.getstate()
";
