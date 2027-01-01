// Repository contract checks for the native Blood package; no compiler store is opened here.
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const read = (path) => readFileSync(join(root, path), 'utf8');
const compact = (text) => text.replace(/\s+/g, '');
assert.equal(compact(read('blood/workspace.blood')),
  'Workspace{members:["padic","check"],toolchain:"0.0.25"}');
assert.equal(compact(read('blood/padic/package.blood')),
  'Package{name:"ricemath_padic",version:"0.1.2",caps:[]}');
assert.equal(compact(read('blood/check/package.blood')),
  'Package{name:"check"entry:"check.main"deps:[Dep{name:"ricemath_padic"}]caps:[.Env,.Fs,.Stdio]}');
console.log('Workspace manifests: pass');

for (const module of ['error', 'padic', 'modular', 'convert', 'valuation']) {
  const rust = read(`src/${module}.rs`).split('#[cfg(test)]')[0];
  const blood = read(`blood/padic/${module}.blood`);
  assert(blood.startsWith('namespace ricemath_padic\n'));
  for (const [, name] of rust.matchAll(/pub (?:const )?fn (\w+)\(/g)) {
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
const forbidden = /\b(?:exp|exp2|expm1|ln|log1p|log2|log10|pow|sin|cos|sin_cos|tan|asin|acos|atan|atan2|sinh|cosh|tanh|cbrt|hypot|erf|erfc)\s*\(/;
for (const path of files('blood').filter((path) => path.endsWith('.blood'))) {
  const code = read(path).replace(/\/\/[^\n]*/g, '');
  assert(!/\bextern\b|\bffi\s*:/.test(code), path);
  if (path.startsWith('blood/padic/') && !path.endsWith('_tests.blood')) {
    assert(!/std\.sys\./.test(code), path);
    assert(!forbidden.test(code), path);
  }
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
