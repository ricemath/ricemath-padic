// Repository contract checks for the native Blood package; no compiler store is opened here.
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

// Keep strings for manifest comparison, but erase them for source token checks.
export function uncomment(text, strings = true) {
  return text.replace(/"(?:\\.|[^"\\])*"|\/\*[\s\S]*?\*\/|\/\/[^\n]*/g,
    (token) => token.startsWith('"') && strings ? token : ' '.repeat(token.length));
}

export function validateSummary(text, count) {
  assert(count > 0, 'Blood: no source tests');
  const summaries = [...text.matchAll(/\bpicked=\d+[^\r\n]*/g)];
  assert.equal(summaries.length, 1, 'Blood: missing or ambiguous test summary');
  const fields = [...summaries[0][0].matchAll(/(\w+)=(\d+)/g)];
  const values = Object.fromEntries(fields.map(([, key, value]) => [key, Number(value)]));
  assert.equal(fields.length, Object.keys(values).length, 'Blood: repeated summary field');
  for (const key of ['picked', 'executed', 'passed'])
    assert.equal(values[key], count, `Blood: ${key} must equal ${count}`);
  for (const key of ['failed', 'skipped', 'refused'])
    assert.equal(values[key], 0, `Blood: ${key} must be zero`);
  assert(!/\bcached=[1-9]\d*/.test(text), 'Blood: cached tests are refused');
}

export function validateRepository(root) {
  const read = (path) => readFileSync(join(root, path), 'utf8');
  const compact = (text) => uncomment(text).replace(/\s+/g, '');
  const version = read('Cargo.toml').match(/^version\s*=\s*"([^"]+)"/m)[1];
  assert.equal(compact(read('blood/workspace.blood')),
    'Workspace{members:["padic","check","example","bench"],toolchain:"0.0.25"}', 'blood/workspace.blood');
  assert.equal(compact(read('blood/padic/package.blood')),
    `Package{name:"ricemath_padic",version:"${version}",caps:[]}`, 'blood/padic/package.blood');
  assert.equal(compact(read('blood/check/package.blood')),
    'Package{name:"check"entry:"check.main"deps:[Dep{name:"ricemath_padic"}]caps:[.Env,.Fs,.Stdio]}',
    'blood/check/package.blood');
  assert.equal(compact(read('blood/example/package.blood')),
    'Package{name:"example"entry:"example.main"deps:[Dep{name:"ricemath_padic"}]caps:[.Stdio]}',
    'blood/example/package.blood');
  // The benchmark member is compiled by `blood check` only; it has no entry, no capability and no ffi.
  assert.equal(compact(read('blood/bench/package.blood')),
    'Package{name:"bench"deps:[Dep{name:"ricemath_padic"}]caps:[]}', 'blood/bench/package.blood');
  console.log('Workspace manifests: pass');

  const replay = read('blood/check/main.blood');
  const known = replay.match(/pub const KNOWN:[\s\S]*?= \[([\s\S]*?)\]/)[1];
  const knownNames = [...known.matchAll(/"([^"]+)"/g)].map((match) => match[1]);
  for (const module of ['error', 'padic', 'modular', 'convert', 'valuation', 'gamma', 'arith', 'expansion', 'roots', 'logexp']) {
    const rust = read(`src/${module}.rs`).split('#[cfg(test)]')[0];
    const blood = read(`blood/padic/${module}.blood`);
    assert(blood.startsWith('namespace ricemath_padic\n'));
    for (const [, name] of rust.matchAll(/pub (?:const )?fn (\w+)\(/g)) {
      if (['gamma', 'arith', 'expansion', 'roots', 'logexp'].includes(module)) {
        assert(knownNames.includes(name), `blood/check/main.blood: missing ${name}`);
        assert(replay.includes(`ricemath_padic.${name}(`), `blood/check/main.blood: no call for ${name}`);
      }
      assert(new RegExp(`pub fn (?:Padic\\.)?${name}\\(`).test(blood), `${module}: ${name}`);
    }
    // Error reasons are part of the interface; each literal from a Rust error constructor survives.
    for (const [, reason] of rust.matchAll(/(?:invalid\(\s*"[^"]+",\s*|no_value\(\s*)"([^"]+)"/g)) {
      assert(blood.includes(JSON.stringify(reason)), `${module}: ${reason}`);
    }
    assert(read(`blood/padic/${module}_tests.blood`).includes('test "'));
  }
  assert.match(read('blood/padic/wide.blood'), /priv struct Wide \{ hi: u64, lo: u64 \}/);
  assert(!/pub fn/.test(read('blood/padic/wide.blood')));
  assert.match(read('blood/padic/wide_tests.blood'), /carry borrow/);
  assert.match(read('blood/padic/wide_tests.blood'), /division/);
  console.log('Native module interfaces and test presence: pass');

  function files(folder) {
    return readdirSync(join(root, folder), { withFileTypes: true }).flatMap((entry) => {
      const path = `${folder}/${entry.name}`;
      return entry.isDirectory() ? files(path) : [path];
    });
  }
  // `pow` and `exp` are also names of ported p-adic functions, so they are forbidden only as a std.math
  // name or as a method call; every other libm name is forbidden as any call.
  const names = 'exp|exp2|expm1|ln|log1p|log2|log10|pow|sin|cos|sin_cos|tan|asin|acos|atan|atan2|sinh|cosh|tanh|cbrt|hypot|erf|erfc';
  const forbidden = new RegExp(`\\b(?:exp2|expm1|ln|log1p|log2|log10|sin|cos|sin_cos|tan|asin|acos|atan|atan2|sinh|cosh|tanh|cbrt|hypot|erf|erfc)\\s*\\(|\\bstd\\s*\\.\\s*math\\s*\\.\\s*(?:${names})\\b|\\.\\s*(?:exp|pow)\\s*\\(`);
  for (const path of files('blood').filter((path) => path.endsWith('.blood'))) {
    const code = uncomment(read(path), false);
    assert(!/\bextern\b|\bffi\s*:/.test(code), path);
    if (path.startsWith('blood/padic/') && !path.endsWith('_tests.blood')) {
      assert(!/\bstd\s*\.\s*sys\s*\./.test(code), path);
    }
    if (path.startsWith('blood/padic/')) assert(!forbidden.test(code), path);
  }
  console.log('Native implementation boundaries: pass');
  const bugs = read('blood/COMPILER-BUGS.md');
  assert(bugs.startsWith('# Blood compiler faults\n'));
  assert(!bugs.includes('<!-- user-page -->'));
  for (const section of ['Purpose', 'Section parts', 'Language limit: native 128-bit integers',
    'Source', 'Package', 'Commands', 'Environment', 'Expected', 'Actual', 'Workaround', 'Notes']) {
    assert(bugs.includes(section), section);
  }
  console.log('Compiler fault record: pass');
  console.log('Module change guardrails: check operates only on named repository paths');

  return files('blood').filter((path) => path.endsWith('.blood')).reduce((count, path) =>
    count + [...uncomment(read(path)).matchAll(/^\s*test\s+"/gm)].length, 0);
}

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const count = validateRepository(root);
  if (process.argv[2] === '--summary') validateSummary(readFileSync(0, 'utf8'), count);
  console.log(`Blood source tests: ${count}`);
}
