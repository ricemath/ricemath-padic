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

const TOOLS = ["c++", "cargo", "cc", "clang-tidy", "cppcheck", "g++", "gcc", "go", "gofumpt", "goimports", "golangci-lint", "mh_lint", "mh_metric", "mh_style", "mkoctfile", "node", "octave", "perl", "perlcritic", "perltidy", "prove", "python3", "R", "Rscript", "ruff", "rustup", "staticcheck", "tsc", "java", "javac", "javadoc", "jar", "dotnet", "pyright", "maturin", "x86_64-w64-mingw32-gcc", "wine", "gprbuild", "gprls", "gnatformat", "gnatcheck", "gnatprove", "fpm", "gfortran", "cobc", "kotlinc", "php", "swift", "swiftc", "make", "podchecker", "gofmt", "pkg-config", "bash", "sh", "git", "find", "sort", "grep", "sed", "awk", "diff", "cmp", "cp", "mkdir", "mktemp", "readlink", "dirname", "basename", "cat", "tail", "head", "tee", "touch", "cut", "ln", "env", "tar"];
const TARGETS = ["thumbv7em-none-eabihf", "wasm32-unknown-unknown", "x86_64-pc-windows-gnu"];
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
      body = '#!/bin/sh\nif [ "$2" = --version ]; then exit 0; fi\necho "unexpected cargo invocation"\nexit 73\n';
    } else if (tool === 'python3') {
      body = '#!/bin/sh\ncase "$*" in *mpmath*) echo 1.3.0;; esac\nexit 0\n';
    } else if (tool === 'rustup') {
      body = rustupBody ?? `#!/bin/sh\n${targets}\n`;
    }
    writeExe(dir, tool, body);
  }
  for (const name of ['@types/node', 'typescript-eslint', 'eslint']) {
    fs.mkdirSync(path.join(dir, '.local/share/ricemath-js-tools/node_modules', name), { recursive: true });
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
  const prefix = fs.readFileSync(gatePath, 'utf8').split('python3 -I tools/parts.py --write')[0];
  return runFile('/bin/bash', ['-c', prefix, gatePath], { HOME: bin, PATH: bin });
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
      assertClosed(result, `MISSING TOOL: ${tool}`);
    });
  });
}

for (const target of TARGETS) {
  test(`missing Rust target ${target} fails closed`, async () => {
    await withBin(async (bin) => {
      const listed = TARGETS.filter((name) => name !== target).map((name) => `echo "${name}"`).join('\n');
      fillBin(bin, { rustupBody: `#!/bin/sh\n${listed}\n` });
      const result = await runGate(bin);
      assertClosed(result, `MISSING TOOL: ${target}`);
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
  assert.ok(text.includes('require_tools '));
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

// Given the gate workflow, when it is read, then setup runs before the gate in the shared image.
test('gate job runs in the shared image with a full checkout and safe.directory', () => {
  const workflow = fs.readFileSync(path.join(repoRoot, '.github/workflows/ci.yml'), 'utf8');
  const image = workflow.match(/image: ghcr\.io\/ricemath\/ricemath-gate@sha256:([0-9a-f]{64})\n/);
  assert.ok(image, 'the job uses the image by its sha256 digest');
  assert.equal(image[1], 'ad930e5e98f76171649eafdd00cad7a1fdb547d96f7a3e5f65a85d20c2404bc9');
  assert.doesNotMatch(workflow, /dtolnay|setup-node|setup-go|apt-get|rustup|npm install|pip install|go install/);
});

test('gate job checkout has fetch-depth 0', () => {
  const workflow = fs.readFileSync(path.join(repoRoot, '.github/workflows/ci.yml'), 'utf8');
  assert.match(workflow, /^      - uses: actions\/checkout@[0-9a-f]{40} # v\S+\n        with:\n          fetch-depth: 0\n/m);
  assert.doesNotMatch(workflow, /fetch-depth: [1-9]/);
});

test('gate job sets safe.directory for the workspace before setup', () => {
  const workflow = fs.readFileSync(path.join(repoRoot, '.github/workflows/ci.yml'), 'utf8');
  const safe = workflow.indexOf('git config --global --add safe.directory "$GITHUB_WORKSPACE"');
  const setup = workflow.indexOf('bash .github/workflows/gate-setup.sh');
  assert.ok(safe > 0 && setup > safe, 'safe.directory line comes before setup');
});

test('gate-setup.sh installs no tool and only fetches lockfiles', () => {
  const setup = fs.readFileSync(path.join(repoRoot, '.github/workflows/gate-setup.sh'), 'utf8');
  for (const pattern of [/apt-get/, /\bsudo\b/, /rustup/, /npm\s+install/, /\bpip\b/, /\bgo\s+install/,
    /setup-/, /\bwget\b|\bcurl\b/]) {
    assert.doesNotMatch(setup, pattern, String(pattern));
  }
  const fetches = setup.split('\n').filter((line) => /\bcargo\s+fetch\b/.test(line));
  assert.deepEqual(fetches.length, 1);
  assert.match(fetches[0], /cargo fetch --locked --manifest-path/);
  assert.match(setup, /git ls-files '\*Cargo\.lock'/);
});

test('gate-setup.sh runs only cargo fetch when cargo is the only tool on PATH', async () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'gate-setup-'));
  try {
    const bin = path.join(dir, 'bin');
    fs.mkdirSync(bin);
    const log = path.join(dir, 'calls.log');
    writeExe(bin, 'cargo', `#!/bin/sh\necho "$@" >> ${JSON.stringify(log)}\n`);
    writeExe(bin, 'git', `#!/bin/sh\nif [ "$1" = ls-files ]; then echo Cargo.lock; fi\n`);
    const result = await runFile('/bin/bash', [path.join(repoRoot, '.github/workflows/gate-setup.sh')],
      { HOME: dir, PATH: `${bin}:${process.env.PATH}` });
    assert.equal(result.status, 0, result.out);
    const calls = fs.readFileSync(log, 'utf8').trim().split('\n');
    assert.deepEqual(calls, ['fetch --locked --manifest-path ./Cargo.toml']);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test('removing the pyo3 fetch from the lockfile list is caught', () => {
  const setup = fs.readFileSync(path.join(repoRoot, '.github/workflows/gate-setup.sh'), 'utf8');
  assert.match(setup, /git ls-files '\*Cargo\.lock'/, 'all tracked Cargo.lock files are fetched by the loop');
});

// Given several missing tools, the startup check reports each before any build.
test('startup reports all missing tools together', async () => {
  await withBin(async (bin) => {
    const result = await runGate(bin);
    for (const tool of TOOLS) assertClosed(result, `MISSING TOOL: ${tool}`);
  });
});

test('gate and child scripts have no missing-tool SKIPPED lines', () => {
  for (const file of ['tools/gate.sh', 'ada/gate.sh', 'kotlin/gate.sh',
    'php/gate.sh', 'swift/gate.sh', 'vb/gate.sh']) {
    assert.doesNotMatch(fs.readFileSync(path.join(repoRoot, file), 'utf8'), /SKIPPED/);
  }
});

// Given all prerequisites, startup reaches its boundary without invoking a build.
test('complete prerequisite set passes startup', async () => {
  await withBin(async (bin) => {
    fillBin(bin);
    const result = await runGate(bin);
    assert.equal(result.status, 0, result.out);
    assert.equal(result.out, '');
  });
});

for (const [tool, body, expected] of [
  ['cargo', 'exit 1', ['rustfmt', 'clippy']],
  ['python3', 'exit 1', ['Python module pytest', 'Python module pip', 'Python module venv', 'mpmath (version 1.3.0)']],
  ['perl', 'exit 1', ['Perl module Test2::V0']],
  ['Rscript', 'exit 1', ['R package testthat', 'R package codetools']],
  ['php', 'exit 1', ['PHP extension ffi']],
]) {
  test(`missing ${tool} components fail startup`, async () => {
    await withBin(async (bin) => {
      fillBin(bin);
      writeExe(bin, tool, `#!/bin/sh\n${body}\n`);
      const result = await runGate(bin);
      for (const name of expected) assertClosed(result, `MISSING TOOL: ${name}`);
    });
  });
}

for (const name of ['@types/node', 'typescript-eslint', 'eslint']) {
  test(`missing Node package ${name} fails startup`, async () => {
    await withBin(async (bin) => {
      fillBin(bin);
      fs.rmdirSync(path.join(bin, '.local/share/ricemath-js-tools/node_modules', name));
      assertClosed(await runGate(bin), `MISSING TOOL: Node package ${name}`);
    });
  });
}

for (const [file, tool] of [
  ['ada/gate.sh', 'gprbuild'], ['kotlin/gate.sh', 'kotlinc'],
  ['php/gate.sh', 'php'], ['swift/gate.sh', 'swift'], ['vb/gate.sh', 'dotnet'],
  ['fortran/gate.sh', 'cargo'], ['cobol/gate.sh', 'cargo'],
]) {
  test(`child ${file} fails when ${tool} is absent`, async () => {
    await withBin(async (bin) => {
      fs.symlinkSync('/usr/bin/dirname', path.join(bin, 'dirname'));
      const result = await runFile('/bin/bash', [file], { HOME: bin, PATH: bin });
      assertClosed(result, `MISSING TOOL: ${tool}`);
    });
  });
}
