// Given native Blood packages, when integration contracts change, then the gate rejects them.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { validateSummary } from './check_modules.mjs';

test('fresh test summary requires matching nonzero execution counts', () => {
  validateSummary('picked=2 executed=2 passed=2 failed=0 skipped=0 refused=0', 2);
  for (const text of [
    'executed=0 cached=2',
    'picked=2 executed=1 passed=1 failed=0 skipped=1 refused=0',
    'picked=2 executed=2 passed=2 failed=0 skipped=0',
    'picked=2 executed=2 passed=2 failed=0 skipped=0 refused=0 cached=2',
    'picked=1 executed=2 passed=2 failed=0 skipped=0 refused=0',
    'picked=2 executed=2 passed=1 failed=1 skipped=0 refused=0',
    'picked=2 executed=2 passed=2 failed=0 skipped=0 refused=1',
    'picked=2 executed=0 passed=0 failed=0 skipped=0 refused=0',
    'picked=2 executed=2 passed=2 failed=0 skipped=0 refused=0 refused=0',
    'picked=2 executed=2 passed=2 failed=0 skipped=0 refused=0\npicked=2 executed=2 passed=2 failed=0 skipped=0 refused=0',
  ]) assert.throws(() => validateSummary(text, 2));
  assert.throws(() => validateSummary('', 0));
});

import { cpSync, mkdtempSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { resolve, join } from 'node:path';
import { spawnSync } from 'node:child_process';
import { validateRepository, uncomment } from './check_modules.mjs';

const root = resolve(import.meta.dirname, '..');
const quiet = (fn) => {
  const log = console.log;
  console.log = () => {};
  try { return fn(); } finally { console.log = log; }
};

test('native package enforcement names every offending file', () => {
  mkdirSync(join(root, 'target/blood'), { recursive: true });
  const temp = mkdtempSync(join(root, 'target/blood/contracts-'));
  cpSync(join(root, 'blood'), join(temp, 'blood'), {
    recursive: true, filter: (path) => !path.split('/').includes('.blood'),
  });
  cpSync(join(root, 'src'), join(temp, 'src'), { recursive: true });
  cpSync(join(root, 'Cargo.toml'), join(temp, 'Cargo.toml'));
  assert(quiet(() => validateRepository(temp)) > 0);
  const variants = [
    ['workspace.blood', (s) => s.replace(', toolchain: "0.0.25"', '')],
    ['workspace.blood', (s) => s.replace('0.0.25', '0.0.24')],
    ['padic/package.blood', (s) => s.replace('0.1.2', '0.1.1')],
    ['padic/package.blood', (s) => s.replace('caps: []', 'caps: [.Fs]')],
    ['padic/package.blood', (s) => s.replace(', caps: []', '')],
    ...['deps: []', 'test_deps: []', 'ffi: []'].map((field) =>
      ['padic/package.blood', (s) => s.replace('caps: []', `caps: [], ${field}`)]),
    ['check/package.blood', (s) => s.replace('name: "check"', 'name: "check", ffi: []')],
    ['bench/package.blood', (s) => s.replace('caps: []', 'caps: [], ffi: []')],
    ['bench/main.blood', (s) => `${s}\nextern fn foreign()\n`],
    ['padic/convert.blood', (s) => `${s}\nextern fn foreign()\n`],
    ['check/main.blood', (s) => s.replace('"to_rational",', '')],
    ['check/main.blood', (s) => s.replace('ricemath_padic.digits(', 'ricemath_padic.digits_omitted(')],
    ['check/main.blood', (s) => `${s}\nextern service Foreign {}\n`],
    ['padic/convert.blood', (s) => `${s}\nneeds { std.sys.Fs }\n`],
    ...'exp exp2 expm1 ln log1p log2 log10 pow sin cos sin_cos tan asin acos atan atan2 sinh cosh tanh cbrt hypot erf erfc'.split(' ').map((name) =>
      ['padic/convert_tests.blood', (s) => `${s}\nstd.math.${name}(1)\n`]),
  ];
  for (const [name, change] of variants) {
    const path = join(temp, 'blood', name);
    const original = readFileSync(path, 'utf8');
    writeFileSync(path, change(original));
    try {
      assert.throws(() => quiet(() => validateRepository(temp)),
        (err) => err.message.includes(`blood/${name}`), name);
    } finally { writeFileSync(path, original); }
  }
  const source = join(temp, 'blood/padic/convert.blood');
  writeFileSync(source, `${readFileSync(source, 'utf8')}\n// extern fn allowed_comment()\n/* std.sys.Fs exp(1) */\n`);
  assert(quiet(() => validateRepository(temp)) > 0);
});

test('missing compiler fails before a Blood build or pass', () => {
  const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
  const requireTools = gate.match(/^require_tools\(\) \{[\s\S]*?^\}/m)[0];
  const result = spawnSync('/bin/bash', ['-euc', `
${requireTools}
JS_TOOLS=/nonexistent
step() { printf '%s\\n' "$*"; }
. tools/gate.d/26-step-3.sh
`], { cwd: root, encoding: 'utf8', timeout: 1000, env: { PATH: '/nonexistent' } });
  assert.equal(result.status, 1);
  assert.match(result.stderr, /MISSING TOOL: blood/);
  assert(!/skipped|pass/i.test(result.stdout));
});

test('comments and strings cannot create forbidden source tokens', () => {
  assert.equal(uncomment('// extern\n/* ffi: [] */\n"extern"', false).trim(), '');
});


test('Blood scope and gate ordering retain the native step and cache ignores', () => {
  const scope = readFileSync(join(root, 'tools/gate_scope.py'), 'utf8');
  assert(scope.includes('"blood": (r"Blood", ("blood/",), ("blood",)),'));
  const parts = readdirSync(join(root, 'tools/gate.d')).sort();
  const blood = parts.filter((name) => /^step "Blood/.test(
    readFileSync(join(root, 'tools/gate.d', name), 'utf8')));
  assert.deepEqual(blood, ['26-step-3.sh']);
  assert(parts.indexOf(blood[0]) > parts.indexOf('20-language-functions.sh'));
  assert(parts.indexOf(blood[0]) < parts.indexOf('30-lint-script.sh'));
  const ignores = readFileSync(join(root, '.gitignore'), 'utf8');
  for (const pattern of ['blood/.blood/', 'blood/*/.blood/']) assert(ignores.includes(pattern));
});

test('a public name of src/ with no twin and no entry on the page is named', async () => {
  const { missingNames } = await import('./check_names.mjs');
  assert.deepEqual(missingNames(root), []);
  const temp = mkdtempSync(join(root, 'target/blood/names-'));
  cpSync(join(root, 'blood'), join(temp, 'blood'), { recursive: true, filter: (path) => !path.split('/').includes('.blood') });
  cpSync(join(root, 'src'), join(temp, 'src'), { recursive: true });
  const module = join(temp, 'src/arith.rs');
  writeFileSync(module, `${readFileSync(module, 'utf8')}\npub fn brand_new_name(x: u8) -> u8 { x }\n`);
  assert.deepEqual(missingNames(temp), ['brand_new_name']);
});
