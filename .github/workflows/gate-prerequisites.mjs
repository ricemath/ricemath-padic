// Proves tools/gate.sh fails closed when a prerequisite is missing, and that
// workflow `uses:` lines are pinned by a full commit hash.
import { execFile } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { fileURLToPath } from 'node:url';

const scriptPath = fileURLToPath(import.meta.url);
const repoRoot = path.resolve(path.dirname(scriptPath), '..', '..');
const gatePath = path.join(repoRoot, 'tools', 'gate.sh');

const TOOLS = [
  'c++', 'cargo', 'cc', 'clang-tidy', 'cppcheck', 'g++', 'gcc', 'go', 'gofumpt',
  'goimports', 'golangci-lint', 'mh_lint', 'mh_metric', 'mh_style', 'mkoctfile',
  'node', 'octave', 'perl', 'perlcritic', 'perltidy', 'prove',
  'python3', 'R', 'Rscript', 'ruff', 'rustup', 'staticcheck', 'tsc',
];
const TARGETS = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown'];
const PINNED_SHA = '0123456789abcdef0123456789abcdef01234567';

// uses: OWNER/REPO[/PATH]@ + 40 hex digits + ' # TAG'
const PINNED_USES = /^\s*(?:-\s*)?uses:\s+[A-Za-z0-9_.-]+(?:\/[A-Za-z0-9_.-]+)+@[0-9a-fA-F]{40} # \S+\s*$/;

const FILE_GUARD = /SKIPPED: no C files|SKIPPED: no JavaScript files|SKIPPED: setuptools or wheel is not installed|excel\/manifest\.xml|excel\/tools\/addin\.mjs/;

const ITEM3_STEPS = [
  'C lint v1',
  'JavaScript lint v1',
  'Python lint v1',
  'no_std build for a microcontroller target (thumbv7em-none-eabihf)',
  'C library: C99 smoke test',
  'C library: no_std static library for thumbv7em-none-eabihf',
  'C library: example of docs/c-api.md, static and shared library, output as in the document',
  'Go: build, vet, standard library only (go/)',
  'Go: gofumpt -l and goimports -l print nothing',
  'Go: staticcheck and golangci-lint',
  'Go: tests with the race detector, benchmarks once',
  'Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x',
  'Perl: perlcritic severity 3 with perl/.perlcriticrc',
  'Perl: perltidy -st shows no change',
  'Perl: tests under prove',
  'WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build',
  'WebAssembly: example of docs/wasm.md, output as in the document',
  'Python: ruff check and ruff format --check (python/)',
  'Python: package tests under pytest (ctypes over the C library)',
  'MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)',
  'MATLAB: MEX gateway C lint',
  'MATLAB: mkoctfile --mex build and Octave tests',
  'Excel: functions.json matches the JSDoc',
  'Excel: tsc --strict --noEmit',
  'Excel: eslint (typescript-eslint strict) and prettier --check',
  'Excel: manifest check',
  'Excel: custom functions under Node over the wasm module',
  'Excel: add-in build',
  'XLL: capi static library (windows-gnu)',
  'XLL: cross build with -Werror',
  'XLL: clang-tidy and cppcheck',
  'XLL: UDF harness under wine',
];

function checkWorkflowDir(dir) {
  const errors = [];
  if (!fs.existsSync(dir)) return errors;
  const names = fs.readdirSync(dir).filter((name) => name.endsWith('.yml')).sort();
  for (const name of names) {
    const lines = fs.readFileSync(path.join(dir, name), 'utf8').split('\n');
    for (let i = 0; i < lines.length; i++) {
      const raw = lines[i];
      const trimmed = raw.trim();
      if (trimmed === '' || trimmed.startsWith('#')) continue;
      if (!/(?:^|\s)uses:/.test(raw)) continue;
      if (!PINNED_USES.test(raw)) {
        errors.push(`${name}:${i + 1}: uses line is not pinned by a full commit hash: ${trimmed}`);
      }
    }
  }
  return errors;
}

const flagAt = process.argv.indexOf('--check-workflows');
if (flagAt !== -1) {
  const dir = process.argv[flagAt + 1] ?? path.join(repoRoot, '.github', 'workflows');
  const errors = checkWorkflowDir(dir);
  if (errors.length > 0) {
    for (const error of errors) process.stderr.write(`gate: ERROR: ${error}\n`);
    process.exit(1);
  }
  process.exit(0);
}

function writeExe(dir, name, body) {
  const file = path.join(dir, name);
  fs.writeFileSync(file, body, { mode: 0o755 });
  fs.chmodSync(file, 0o755);
}

function fillBin(dir, { missing = null, rustupBody = null } = {}) {
  const targets = TARGETS.map((name) => `echo "${name}"`).join('\n');
  for (const tool of TOOLS) {
    if (tool === missing) continue;
    let body = '#!/bin/sh\nexit 0\n';
    if (tool === 'cargo') {
      body = '#!/bin/sh\necho "unexpected cargo invocation"\nexit 73\n';
    } else if (tool === 'rustup') {
      body = rustupBody ?? `#!/bin/sh\n${targets}\n`;
    }
    writeExe(dir, tool, body);
  }
}

function runFile(cmd, args, env) {
  return new Promise((resolve) => {
    execFile(cmd, args, { cwd: repoRoot, env, encoding: 'utf8', timeout: 20000 }, (err, stdout, stderr) => {
      const status = err ? (typeof err.code === 'number' ? err.code : 1) : 0;
      resolve({ status, out: `${stdout || ''}${stderr || ''}` });
    });
  });
}

function runGate(bin) {
  return runFile('/bin/bash', ['tools/gate.sh'], { HOME: bin, PATH: bin });
}

function assertClosed(result, needle) {
  assert.equal(result.status, 1, result.out);
  assert.ok(result.out.includes(needle), result.out);
  assert.equal(result.out.includes('SKIPPED'), false, result.out);
  assert.equal(result.out.includes('GATE GREEN'), false, result.out);
  assert.equal(result.out.includes('unexpected cargo invocation'), false, result.out);
}

function withBin(run) {
  const bin = fs.mkdtempSync(path.join(os.tmpdir(), 'gate-prerequisites-'));
  return Promise.resolve()
    .then(() => run(bin))
    .finally(() => fs.rmSync(bin, { recursive: true, force: true }));
}

function stepBodies(text) {
  const parts = text.split('\nstep "');
  const steps = [];
  for (let i = 1; i < parts.length; i++) {
    const quote = parts[i].indexOf('"');
    steps.push({ name: parts[i].slice(0, quote), body: parts[i].slice(quote + 1) });
  }
  return steps;
}

async function checkReleaseFiles(change = () => {}) {
  const step = stepBodies(fs.readFileSync(gatePath, 'utf8'))
    .find(({ name }) => name === 'release files: CITATION.cff and .zenodo.json');
  assert.ok(step, 'release-file gate step exists');
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'gate-release-'));
  try {
    for (const name of ['CITATION.cff', '.zenodo.json']) {
      fs.copyFileSync(path.join(repoRoot, name), path.join(dir, name));
    }
    change(dir);
    return await new Promise((resolve) => {
      execFile('/bin/bash', ['-euc', step.body], {
        cwd: dir, encoding: 'utf8', timeout: 5000,
      }, (err, stdout, stderr) => {
        resolve({ status: err ? 1 : 0, out: `${stdout}${stderr}` });
      });
    });
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
}

test('release files: real metadata passes', async () => {
  const result = await checkReleaseFiles();
  assert.equal(result.status, 0, result.out);
});

test('CI runs setup, prerequisite tests and the gate for pushes and pull requests', () => {
  const workflow = fs.readFileSync(path.join(repoRoot, '.github/workflows/ci.yml'), 'utf8');
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\n/m);
  assert.match(workflow, /^concurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n  cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}\n/m);
  assert.match(workflow, /permissions:\n  contents: read\n/);
  assert.match(workflow, /jobs:\n  gate:\n    runs-on: ubuntu-24\.04\n/);
  assert.match(workflow, /^    container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[0-9a-f]{64}\n/m);
  assert.match(workflow, /^      - uses: actions\/checkout@[0-9a-f]{40} # v\S+\n        with:\n          fetch-depth: 0\n/m);
  assert.match(workflow, /^      - run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"\n/m);
  const runs = [...workflow.matchAll(/^      - run: (.+)$/gm)].map((match) => match[1]);
  assert.deepEqual(runs, [
    'git config --global --add safe.directory "$GITHUB_WORKSPACE"',
    'bash .github/workflows/gate-setup.sh',
    'node --test .github/workflows/gate-prerequisites.mjs',
    'nice -n 10 tools/gate.sh',
  ]);
  assert.deepEqual(checkWorkflowDir(path.join(repoRoot, '.github/workflows')), []);
});

for (const [field, value] of [
  ['title', 'other-project'], ['license', 'MIT'],
  ['publication_date', '2026-12-04'], ['doi', null],
  ['creators', [{ name: 'Rice, Kevin J.', orcid: 'filled' }]],
]) {
  test(`release files: invalid Zenodo ${field} fails`, async () => {
    const result = await checkReleaseFiles((dir) => {
      const target = path.join(dir, '.zenodo.json');
      const data = JSON.parse(fs.readFileSync(target, 'utf8'));
      data[field] = value;
      fs.writeFileSync(target, JSON.stringify(data));
    });
    assert.equal(result.status, 1, result.out);
  });
}

test('release files: explicitly empty citation owner fields pass', async () => {
  const result = await checkReleaseFiles((dir) => {
    fs.appendFileSync(path.join(dir, 'CITATION.cff'), '\norcid: ""\ndoi: ""\ndate-released: ""\n');
  });
  assert.equal(result.status, 0, result.out);
});

for (const field of ['orcid', 'date-released']) {
  test(`release files: filled citation ${field} fails`, async () => {
    const result = await checkReleaseFiles((dir) => {
      fs.appendFileSync(path.join(dir, 'CITATION.cff'), `\n    ${field}: "filled"\n`);
    });
    assert.equal(result.status, 1, result.out);
    assert.ok(result.out.includes(field), result.out);
  });
}

for (const file of ['CITATION.cff', '.zenodo.json']) {
  test(`release files: filled doi in ${file} fails`, async () => {
    const result = await checkReleaseFiles((dir) => {
      const target = path.join(dir, file);
      if (file.endsWith('.json')) {
        const data = JSON.parse(fs.readFileSync(target, 'utf8'));
        data.doi = '10.0000/test';
        fs.writeFileSync(target, JSON.stringify(data));
      } else {
        fs.appendFileSync(target, '\ndoi: "10.0000/test"\n');
      }
    });
    assert.equal(result.status, 1, result.out);
    assert.match(result.out, /doi/);
  });
}

for (const tool of TOOLS) {
  test(`missing tool ${tool} fails closed before cargo`, async () => {
    await withBin(async (bin) => {
      fillBin(bin, { missing: tool });
      const result = await runGate(bin);
      assertClosed(result, `required tool ${tool} is not installed`);
    });
  });
}

for (const target of TARGETS) {
  test(`missing Rust target ${target} fails closed`, async () => {
    await withBin(async (bin) => {
      const listed = TARGETS.filter((name) => name !== target).map((name) => `echo "${name}"`).join('\n');
      fillBin(bin, { rustupBody: `#!/bin/sh\n${listed}\n` });
      const result = await runGate(bin);
      assertClosed(result, `required Rust target ${target} is not installed`);
      assert.ok(result.out.includes(`rustup target add ${target}`), result.out);
    });
  });
}

test('failing rustup cannot list installed Rust targets', async () => {
  await withBin(async (bin) => {
    fillBin(bin, { rustupBody: '#!/bin/sh\nexit 9\n' });
    const result = await runGate(bin);
    assertClosed(result, 'cannot list installed Rust targets');
  });
});

test('named steps have no tool or target skip, and every SKIPPED line is a file guard', () => {
  const text = fs.readFileSync(gatePath, 'utf8');
  const steps = stepBodies(text);
  assert.deepEqual(steps.map((step) => step.name).filter((name) => ITEM3_STEPS.includes(name)), ITEM3_STEPS);
  for (const name of ITEM3_STEPS) {
    const body = steps.find((step) => step.name === name).body;
    for (const line of body.split('\n')) {
      if (!line.includes('SKIPPED')) continue;
      assert.match(line, FILE_GUARD, `${name}: ${line}`);
    }
    assert.equal(body.includes('have '), false, name);
    assert.equal(body.includes('have_go'), false, name);
    assert.equal(body.includes('rustup target list'), false, name);
  }
  const race = steps.find((step) => step.name === 'Go: tests with the race detector, benchmarks once').body;
  assert.equal(race.includes('CGO_ENABLED=0'), false);
  assert.ok(race.includes('CGO_ENABLED=1'));
  for (const line of text.split('\n')) {
    if (!line.includes('SKIPPED')) continue;
    assert.match(line, FILE_GUARD, line);
  }
  assert.equal(text.includes('have()'), false);
  assert.doesNotMatch(text, /\bhave\s+(?:["']?\$|[\w-]+\s*(?:;|&&))/);
  assert.equal(text.includes('have_go'), false);
  assert.ok(text.includes(`for tool in ${TOOLS.join(' ')}; do`));
});

test('an unpinned uses line fails the workflow pin check', async () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'gate-workflows-'));
  try {
    fs.writeFileSync(path.join(dir, 'ci.yml'), 'steps:\n  - uses: actions/checkout@v4\n');
    const result = await runFile(process.execPath, [scriptPath, '--check-workflows', dir], { HOME: dir, PATH: dir });
    assert.equal(result.status, 1, result.out);
    assert.ok(result.out.includes('@v4'), result.out);
    assert.ok(result.out.includes('not pinned'), result.out);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test('a pinned uses line passes the workflow pin check', async () => {
  assert.equal(PINNED_SHA.length, 40);
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'gate-workflows-'));
  try {
    const yml = [
      'steps:',
      `  - uses: actions/checkout@${PINNED_SHA} # v4`,
      `  - uses: actions/setup-node/cache@${PINNED_SHA} # v4.2.2`,
      '',
    ].join('\n');
    fs.writeFileSync(path.join(dir, 'ci.yml'), yml);
    const result = await runFile(process.execPath, [scriptPath, '--check-workflows', dir], { HOME: dir, PATH: dir });
    assert.equal(result.status, 0, result.out);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

function packageList() {
  return new Promise((resolve, reject) => {
    execFile('cargo', ['package', '--list', '--allow-dirty', '--offline'], {
      cwd: repoRoot, encoding: 'utf8', timeout: 30000,
    }, (err, stdout) => (err ? reject(err) : resolve(stdout)));
  });
}

async function checkCratePackage(list, exitCode = 0) {
  const step = stepBodies(fs.readFileSync(gatePath, 'utf8'))
    .find(({ name }) => name === 'crates.io package: file list and size');
  assert.ok(step, 'crates.io package gate step exists');
  const bin = fs.mkdtempSync(path.join(os.tmpdir(), 'gate-crate-'));
  try {
    fs.writeFileSync(path.join(bin, 'list.txt'), list);
    writeExe(bin, 'cargo', `#!/bin/sh\ncat '${path.join(bin, 'list.txt')}'\nexit ${exitCode}\n`);
    return await new Promise((resolve) => {
      execFile('/bin/bash', ['-euc', step.body], {
        cwd: repoRoot, encoding: 'utf8', timeout: 30000,
        env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
      }, (err, stdout, stderr) => {
        resolve({ status: err ? 1 : 0, out: `${stdout}${stderr}` });
      });
    });
  } finally {
    fs.rmSync(bin, { recursive: true, force: true });
  }
}

test('crates.io package: the list of this repository passes', async () => {
  const result = await checkCratePackage(await packageList());
  assert.equal(result.status, 0, result.out);
  assert.match(result.out, /crates\.io package: \d+ files, archive \d+ bytes/);
});

test('crates.io package: an extra path fails and the message names it', async () => {
  const result = await checkCratePackage(`${await packageList()}tools/gate.sh\n`);
  assert.equal(result.status, 1, result.out);
  assert.match(result.out, /path tools\/gate\.sh is not allowed/);
});

test('crates.io package: a list without LICENSE-MIT fails', async () => {
  const list = (await packageList()).split('\n').filter((line) => line !== 'LICENSE-MIT').join('\n');
  const result = await checkCratePackage(list);
  assert.equal(result.status, 1, result.out);
  assert.match(result.out, /required file LICENSE-MIT/);
});

test('crates.io package: a failing cargo fails', async () => {
  const result = await checkCratePackage('', 1);
  assert.equal(result.status, 1, result.out);
  assert.match(result.out, /cargo package --list failed/);
});

function checkReleaseWorkflow(text) {
  assert.match(text, /^name: release$/m);
  assert.match(text, /^on:\n {2}push:\n {4}tags: \["v\*"\]\n {2}workflow_dispatch:\n/m);
  assert.doesNotMatch(text, /pull_request|branches:/);
  assert.match(text, /^permissions:\n {2}contents: read\n/m);
  assert.doesNotMatch(text, /secrets\./);
  const jobs = text.split(/^ {2}(?=[a-z-]+:\n)/m);
  const publish = jobs.find((job) => job.startsWith('publish-crate:'));
  const check = jobs.find((job) => job.startsWith('check:'));
  assert.ok(publish && check, 'jobs check and publish-crate exist');
  assert.match(publish, /needs: check/);
  assert.match(publish, /if: startsWith\(github\.ref, 'refs\/tags\/v'\)/);
  assert.match(publish, /environment: crates-io/);
  assert.match(publish, /permissions:\n {6}contents: read\n {6}id-token: write\n/);
  assert.match(check, /cargo package --locked/);
  assert.doesNotMatch(check, /tools\/gate\.sh|gate-setup/);
  assert.match(publish, /run: cargo publish --locked/);
  assert.match(publish, /if: steps\.exists\.outputs\.found == 'false'/);
  assert.match(publish, /CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}/);
  const uses = text.split('\n').filter((line) => /^\s*(?:-\s*)?uses:/.test(line));
  assert.ok(uses.length > 0);
  for (const line of uses) assert.match(line, PINNED_USES, line);
}

const releaseText = () => fs.readFileSync(path.join(repoRoot, '.github/workflows/release.yml'), 'utf8');

test('release workflow: tag trigger, organisation token, crates-io environment, pins', () => {
  checkReleaseWorkflow(releaseText());
});

test('release workflow: a stored secret reference fails the check', () => {
  const text = releaseText().replace('      - run: cargo fetch --locked\n',
    '      - run: echo ${{ secrets.CARGO_REGISTRY_TOKEN }}\n      - run: cargo fetch --locked\n');
  assert.throws(() => checkReleaseWorkflow(text));
});

test('release workflow: a check job that runs the full gate fails the check', () => {
  const text = releaseText().replace('      - run: cargo fetch --locked\n',
    '      - run: tools/gate.sh\n      - run: cargo fetch --locked\n');
  assert.throws(() => checkReleaseWorkflow(text));
});

async function checkWheelsPublish(change = () => {}) {
  const step = stepBodies(fs.readFileSync(gatePath, 'utf8'))
    .find(({ name }) => name.startsWith('wheels.yml: py-v* trigger'));
  assert.ok(step, 'wheels.yml gate step exists');
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'gate-wheels-'));
  try {
    fs.mkdirSync(path.join(dir, '.github', 'workflows'), { recursive: true });
    const target = path.join(dir, '.github', 'workflows', 'wheels.yml');
    fs.copyFileSync(path.join(repoRoot, '.github', 'workflows', 'wheels.yml'), target);
    change(target);
    return await new Promise((resolve) => {
      execFile('/bin/bash', ['-euc', step.body], {
        cwd: dir, encoding: 'utf8', timeout: 5000,
      }, (err, stdout, stderr) => {
        resolve({ status: err ? 1 : 0, out: `${stdout}${stderr}` });
      });
    });
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
}

test('wheels.yml: wheel import checks read the package name from env', () => {
  // Given both replay steps, when read, then each imports the package set in env.
  const text = fs.readFileSync(path.join(repoRoot, '.github', 'workflows', 'wheels.yml'), 'utf8');
  const checks = text.split('\n').filter((line) => line.includes(' -c ') && line.includes('_COMPILED'));
  assert.equal(checks.length, 2, 'image and native builds both check the compiled module');
  for (const line of checks) {
    assert.ok(line.includes('os.environ["LIB_PYTHON_PACKAGE"]'), line);
    assert.ok(line.includes('importlib.import_module(name)'), line);
    assert.ok(line.includes('== name + "._native_pyo3"'), line);
    assert.ok(!line.includes('pyrmathpadic'), line);
  }
});

test('wheels.yml: the real workflow passes the publish check', async () => {
  const result = await checkWheelsPublish();
  assert.equal(result.status, 0, result.out);
});

test('wheels.yml: a workflow without the publish job fails the check', async () => {
  const result = await checkWheelsPublish((target) => {
    const text = fs.readFileSync(target, 'utf8');
    fs.writeFileSync(target, text.slice(0, text.indexOf('\n  publish:\n')) + '\n');
  });
  assert.equal(result.status, 1, result.out);
  assert.match(result.out, /no publish job/);
});

test('wheels.yml: a v* tag trigger fails the check', async () => {
  const result = await checkWheelsPublish((target) => {
    const text = fs.readFileSync(target, 'utf8');
    fs.writeFileSync(target, text.replace("tags: ['py-v*']", "tags: ['v*']"));
  });
  assert.equal(result.status, 1, result.out);
  assert.match(result.out, /py-v\*/);
});

test('wheels.yml: id-token in a build job fails the check', async () => {
  const result = await checkWheelsPublish((target) => {
    const text = fs.readFileSync(target, 'utf8');
    fs.writeFileSync(target, text.replace('  wheels:\n    name:', '  wheels:\n    permissions:\n      id-token: write\n    name:'));
  });
  assert.equal(result.status, 1, result.out);
  assert.match(result.out, /id-token/);
});

test('a workflows directory with no workflow passes the pin check', async () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'gate-workflows-'));
  try {
    const result = await runFile(process.execPath, [scriptPath, '--check-workflows', dir], { HOME: dir, PATH: dir });
    assert.equal(result.status, 0, result.out);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

// Given gate requirements, when setup runs, then each requirement has a provider.
async function setupCalls(change = (text) => text) {
  return withBin(async (bin) => {
    const script = path.join(bin, 'workflows', 'gate-setup.sh');
    fs.mkdirSync(path.dirname(script));
    fs.writeFileSync(script, change(fs.readFileSync(path.join(repoRoot, '.github/workflows/gate-setup.sh'), 'utf8')));
    writeExe(bin, 'sudo', '#!/bin/sh\nexec "$@"\n');
    for (const name of ['apt-get', 'rustup', 'npm', 'python3', 'go', 'cargo']) {
      writeExe(bin, name, `#!${process.execPath}\nprocess.stdout.write(JSON.stringify([${JSON.stringify(name)}, ...process.argv.slice(2)]) + '\\n');\n`);
    }
    const result = await runFile('/bin/bash', [script], { HOME: bin, PATH: bin, GITHUB_PATH: path.join(bin, "github-path") });
    assert.equal(result.status, 0, result.out);
    assert.ok(fs.readFileSync(path.join(bin, "github-path"), "utf8").includes("/.local/share/ricemath-js-tools/node_modules/.bin"));
    return result.out.trim().split('\n').map((line) => JSON.parse(line));
  });
}

function setupErrors(calls) {
  const errors = [];
  const gate = fs.readFileSync(gatePath, 'utf8');
  const ci = fs.readFileSync(path.join(repoRoot, '.github/workflows/ci.yml'), 'utf8');
  const installed = new Set();
  const packages = new Set();
  const targets = new Set();
  const fetched = new Set();
  const aptTools = {
    'build-essential': ['c++', 'cc', 'g++', 'gcc'],
    'clang-tidy': ['clang-tidy'], cppcheck: ['cppcheck'],
    'libperl-critic-perl': ['perlcritic'], perltidy: ['perltidy'],
    octave: ['octave'], 'liboctave-dev': ['mkoctfile'],
    'gcc-mingw-w64-x86-64': ['x86_64-w64-mingw32-gcc'], wine: ['wine'],
    'r-base-core': ['R', 'Rscript'],
  };
  const pipTools = { ruff: ['ruff'], maturin: ['maturin'], 'miss-hit': ['mh_lint'],
    'miss-hit-core': ['mh_style', 'mh_metric'] };
  let aptUpdate = false;
  for (const [tool, ...args] of calls) {
    if (tool === 'apt-get' && args.includes('update')) aptUpdate = true;
    if (tool === 'apt-get' && args.includes('install')) {
      if (!aptUpdate) errors.push('apt-get update must precede install');
      if (!args.includes('--no-install-recommends')) errors.push('apt-get needs --no-install-recommends');
      for (const arg of args.filter((arg) => !arg.startsWith('-') && arg !== 'install')) {
        packages.add(arg);
        for (const name of aptTools[arg] ?? []) installed.add(name);
      }
    }
    if (tool === 'python3' && args.includes('pip') && args.includes('install')) {
      for (const arg of args.filter((arg) => !arg.startsWith('-') && !['pip', 'install'].includes(arg))) {
        if (!/^[\w-]+==\d+\.\d+\.\d+$/.test(arg)) errors.push(`Python package needs a fixed version: ${arg}`);
        const name = arg.split('==')[0];
        packages.add(name);
        for (const binary of pipTools[name] ?? []) installed.add(binary);
      }
    }
    if (tool === 'npm' && args.includes('install')) {
      if (!args.includes('--prefix') || !args.some((arg) => arg.endsWith('/.local/share/ricemath-js-tools'))) {
        errors.push('npm packages must use the gate JS_TOOLS prefix');
      }
      for (const arg of args.filter((arg) => /@\d/.test(arg))) {
        if (!/@\d+\.\d+\.\d+$/.test(arg)) errors.push(`npm package needs a fixed version: ${arg}`);
        const name = arg.slice(0, arg.lastIndexOf('@'));
        packages.add(name);
        if (name === 'typescript') installed.add('tsc');
        if (['eslint', 'prettier'].includes(name)) installed.add(name);
      }
    }
    if (tool === 'go' && args[0] === 'install') {
      for (const arg of args.slice(1)) {
        if (!/@v\d+\.\d+\.\d+$/.test(arg)) errors.push(`Go tool needs a fixed version: ${arg}`);
        installed.add(arg.split('@')[0].split('/').at(-1));
      }
    }
    if (tool === 'rustup' && args[0] === 'target' && args[1] === 'add') {
      for (const arg of args.slice(2)) targets.add(arg);
    }
    if (tool === 'cargo' && args[0] === 'fetch') {
      if (!args.includes('--locked')) errors.push('cargo fetch needs --locked');
      const at = args.indexOf('--manifest-path');
      fetched.add(at === -1 ? 'Cargo.toml' : args[at + 1]);
    }
  }
  // Ubuntu 24.04 supplies shell utilities, Python, Perl, prove and podchecker.
  for (const name of ['python3', 'perl', 'prove', 'podchecker']) installed.add(name);
  if (/toolchain: 1\.100\.1/.test(ci) && /components: clippy, rustfmt/.test(ci)) {
    installed.add('cargo'); installed.add('rustup');
  }
  if (/node-version: 22/.test(ci)) installed.add('node');
  if (/go-version: '1\.26\.11'/.test(ci)) installed.add('go');
  const required = gate.match(/for tool in ([^;]+); do/)[1].split(' ');
  required.push(...[...gate.matchAll(/excel_tool (\w+)/g)].map((match) => match[1]));
  required.push(gate.match(/^XLL_CC=(.+)$/m)[1], 'wine', 'maturin', 'podchecker');
  for (const name of new Set(required)) {
    if (!installed.has(name)) errors.push(`setup does not install tool ${name}`);
  }
  for (const name of ['pytest', 'miss-hit-core', 'libtest2-suite-perl', 'python3-venv',
    'python3-pip', 'typescript-eslint', '@types/node']) {
    if (!packages.has(name)) errors.push(`setup does not install package ${name}`);
  }
  const requiredTargets = [...gate.matchAll(/^require_target ([\w-]+)$/gm)].map((match) => match[1]);
  requiredTargets.push(gate.match(/^XLL_TARGET=(.+)$/m)[1]);
  for (const name of requiredTargets) {
    if (!targets.has(name)) errors.push(`setup does not install Rust target ${name}`);
  }
  // The root workspace covers capi and wasm; pyo3 has its own lockfile.
  for (const name of ['Cargo.toml', 'python/pyo3/Cargo.toml']) {
    if (!fetched.has(name)) errors.push(`setup does not fetch lockfile for ${name}`);
  }
  return errors;
}

test('runner setup covers every gate prerequisite with fixed package versions', async () => {
  assert.deepEqual(setupErrors(await setupCalls()), []);
});

for (const [entry, diagnostic] of [
  ['miss-hit==0.9.44', 'mh_lint'], ['miss-hit-core==0.9.44', 'mh_style'],
  ['octave', 'octave'], ['liboctave-dev', 'mkoctfile'], ['r-base-core', 'Rscript'],
  ['gcc-mingw-w64-x86-64', 'x86_64-w64-mingw32-gcc'], ['wine', 'wine'],
  ['maturin==1.16.0', 'maturin'], ['eslint@9.39.5', 'eslint'],
  ['prettier@3.10.2', 'prettier'], ['typescript-eslint@8.74.0', 'typescript-eslint'],
  ['@types/node@22.20.7', '@types/node'], ['python3-venv', 'python3-venv'],
  ['x86_64-pc-windows-gnu', 'x86_64-pc-windows-gnu'],
]) {
  test(`removing setup entry ${entry} fails and names ${diagnostic}`, async () => {
    const calls = await setupCalls((text) => text.replace(entry, ''));
    assert.ok(setupErrors(calls).some((error) => error.includes(diagnostic)), diagnostic);
  });
}

test('removing the pyo3 fetch fails and names its lockfile', async () => {
  const calls = await setupCalls((text) => text.replace(/^cargo fetch .*python\/pyo3\/Cargo.toml\n/m, ''));
  assert.ok(setupErrors(calls).some((error) => error.includes('python/pyo3/Cargo.toml')));
});
