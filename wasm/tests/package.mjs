// The npm package @ricemath/padic: wasm/build-npm.sh, npm pack, install of the tarball, load().
// Usage: node --test wasm/tests/package.mjs
// The recorded results: RICEMATH_PADIC_RESULTS, else target/wasm/fixture_results.tsv (tools/gate.sh
// makes it), else the test runs the fixture_results example (the native build) once, which is slow.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { closeSync, existsSync, mkdtempSync, openSync, readFileSync, rmSync, writeFileSync, mkdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');
const pkgDir = path.join(root, 'wasm', 'js');
const run = (cmd, args, cwd = root) => execFileSync(cmd, args, { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });
const pkg = JSON.parse(readFileSync(path.join(pkgDir, 'package.json'), 'utf8'));

test('package.json is publishable and its version is the crate version', () => {
  assert.equal(pkg.private, undefined);
  assert.equal(pkg.name, '@ricemath/padic');
  const crate = /^version = "([^"]+)"$/m.exec(readFileSync(path.join(root, 'Cargo.toml'), 'utf8'));
  assert.ok(crate, 'root Cargo.toml has a version line');
  assert.equal(pkg.version, crate[1]);
  for (const f of ['padic.js', 'padic.d.ts', 'padic.wasm', 'README.md', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(pkg.files.includes(f), `files lists ${f}`);
  }
  assert.deepEqual(pkg.publishConfig, { access: 'public' });
  assert.equal(pkg.repository.directory, 'wasm/js');
});

test('package.json names the repository, homepage, bugs and keywords of the crate', () => {
  const cargo = readFileSync(path.join(root, 'Cargo.toml'), 'utf8');
  const repo = /^repository = "([^"]+)"$/m.exec(cargo);
  assert.ok(repo, 'root Cargo.toml has a repository line');
  const base = repo[1];
  assert.equal(pkg.repository.url, `git+${base}.git`, 'field repository.url must be "git+" + Cargo.toml repository + ".git"');
  assert.ok(pkg.homepage.startsWith(base), `field homepage must start with ${base}`);
  assert.ok(pkg.bugs.url.startsWith(base), `field bugs.url must start with ${base}`);
  assert.ok(Array.isArray(pkg.keywords) && pkg.keywords.includes('webassembly') && pkg.keywords.includes('wasm'), 'field keywords must include webassembly and wasm');
});

test('the copied files are git-ignored', () => {
  for (const f of ['padic.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    run('git', ['check-ignore', '-q', `wasm/js/${f}`]);
  }
});

/** First R line of the recorded fixture results: function, argument slots, result slots, status. */
function firstRow() {
  const made = path.join(root, 'target', 'wasm', 'fixture_results.tsv'); // made by tools/gate.sh
  let tsv = process.env.RICEMATH_PADIC_RESULTS || (existsSync(made) ? made : '');
  if (!tsv) {
    tsv = path.join(root, 'target', 'wasm', 'fixture_results.package.tsv');
    mkdirSync(path.dirname(tsv), { recursive: true });
    const fd = openSync(tsv, 'w');
    try {
      execFileSync('cargo', ['run', '--locked', '--quiet', '-p', 'ricemath-padic-wasm', '--example', 'fixture_results'],
        { cwd: root, stdio: ['ignore', fd, 'inherit'] });
    } finally {
      closeSync(fd);
    }
  }
  const line = readFileSync(tsv, 'utf8').split('\n').find(l => l.startsWith('R\t'));
  assert.ok(line, 'the fixture results have an R line');
  const [, , fn, , args, want, status] = line.split('\t');
  const slots = f => (f === '-' ? [] : f.split(','));
  return { fn: Number(fn), args: slots(args), want: slots(want), status: Number(status) };
}

/** Replay one recorded row through the ABI of a loaded module; returns status and result slots. */
function replay(m, row) {
  const abi = (name, ...a) => m.exports[`rm_padic_wasm_${name}`](...a);
  const ptr = abi('args', row.args.length);
  const input = new DataView(m.exports.memory.buffer);
  row.args.forEach((h, i) => input.setBigUint64(ptr + i * 8, BigInt(`0x${h}`), true));
  const status = abi('call', row.fn);
  const start = abi('result_ptr');
  const out = new DataView(m.exports.memory.buffer);
  const bits = Array.from({ length: abi('result_len') }, (_, i) => out.getBigUint64(start + i * 8, true).toString(16).padStart(16, '0'));
  return { status, bits: status === 0 ? bits : row.want };
}

test('npm pack tarball installs, and load() with and without bytes matches the fixture results', async () => {
  run('bash', [path.join(root, 'wasm', 'build-npm.sh'), '--locked']);
  assert.ok(existsSync(path.join(pkgDir, 'padic.wasm')), 'build-npm.sh wrote wasm/js/padic.wasm');
  const tmp = mkdtempSync(path.join(tmpdir(), 'padic-npm-'));
  try {
    const [packed] = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', tmp], pkgDir));
    const listed = packed.files.map(f => f.path).sort();
    assert.ok(listed.includes('padic.wasm'), `the tarball lists padic.wasm: ${listed}`);
    const allowed = new Set([...pkg.files, 'package.json']);
    assert.deepEqual(listed.filter(f => !allowed.has(f)), [], 'no file outside the "files" list');
    assert.deepEqual(listed, [...allowed].sort(), 'every file of the "files" list is packed');
    const unpacked = path.join(tmp, 'unpacked');
    mkdirSync(unpacked);
    run('tar', ['-xzf', path.join(tmp, packed.filename), '-C', unpacked]);
    for (const f of listed) {
      const text = readFileSync(path.join(unpacked, 'package', f), 'latin1');
      assert.ok(!text.includes('ricemath-padic-rust'), `tarball file ${f} must not contain the text "ricemath-padic-rust"`);
    }
    for (const f of ['LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
      assert.deepEqual(readFileSync(path.join(unpacked, 'package', f)), readFileSync(path.join(root, f)),
        `npm tarball ${f} matches the repository root`);
    }

    const app = path.join(tmp, 'app');
    mkdirSync(app);
    writeFileSync(path.join(app, 'package.json'), '{"private":true,"type":"module"}\n');
    run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', path.join(tmp, packed.filename)], app);
    writeFileSync(path.join(app, 'reexport.mjs'), "export * from '@ricemath/padic';\n");
    const padic = await import(pathToFileURL(path.join(app, 'reexport.mjs')).href);

    const row = firstRow();
    const want = { status: row.status, bits: row.want };
    const fromPackage = await padic.load();
    assert.deepEqual(replay(fromPackage, row), want, 'load() with no argument');
    assert.ok(fromPackage.functionNames.length > 0);
    const bytes = readFileSync(path.join(app, 'node_modules', '@ricemath', 'padic', 'padic.wasm'));
    const fromBytes = await padic.load(bytes);
    assert.deepEqual(replay(fromBytes, row), want, 'load(bytes)');
    assert.equal(fromPackage.version, fromBytes.version);
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
});
