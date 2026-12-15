// The npm page wasm/js/README.md: the Node example runs on the built module, the sections are in order,
// every link is absolute. Usage: node --test wasm/tests/readme.mjs (needs target/wasm/padic.wasm from tools/gate.sh,
// or wasm/js/padic.wasm from wasm/build-npm.sh).
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');
const readme = readFileSync(path.join(root, 'wasm', 'js', 'README.md'), 'utf8');
const lines = readme.split('\n');

const SECTIONS = ['# @ricemath/padic, for JavaScript and TypeScript', '## Install', '## Quick start', '## Functions',
  '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes'];

/** Heading lines, outside code blocks. */
function headings(text) {
  let fenced = false;
  const found = [];
  for (const l of text.split('\n')) {
    if (l.startsWith('```')) fenced = !fenced;
    else if (!fenced && /^#{1,2} /.test(l)) found.push(l);
  }
  return found;
}

/** The text of the first code block after the heading "## Quick start". */
function nodeExample(text) {
  const start = text.indexOf('\n## Quick start\n');
  assert.ok(start >= 0, 'README has the section "## Quick start"');
  const open = text.indexOf('```js\n', start);
  assert.ok(open >= 0, 'the section has a js code block');
  const close = text.indexOf('\n```', open + 6);
  return text.slice(open + 6, close + 1);
}

/** The expected output: the comment after each console.log(...) line. */
function expectedOutput(code) {
  return code.split('\n').flatMap(l => {
    const m = /^\s*console\.log\(.*\);\s*\/\/ (.*)$/.exec(l);
    return m ? [m[1]] : [];
  });
}

test('the sections are in the order of the row', () => {
  assert.deepEqual(headings(readme), SECTIONS);
});

test('every link starts with https:// and no line names the old repository', () => {
  const bad = [];
  lines.forEach((l, i) => {
    if (l.includes('ricemath-padic-rust')) bad.push(`line ${i + 1} names ricemath-padic-rust: ${l}`);
    for (const m of l.matchAll(/\]\(([^)]*)\)/g)) {
      if (!m[1].startsWith('https://') && !m[1].startsWith('#')) bad.push(`line ${i + 1} has a link that does not start with https://: ${m[1]}`);
    }
    for (const m of l.matchAll(/\b[a-z][a-z0-9+.-]*:\/\/\S*/g)) {
      if (!m[0].startsWith('https://')) bad.push(`line ${i + 1} has a URL that is not https://: ${m[0]}`);
    }
  });
  assert.deepEqual(bad, []);
});

test('the first Node example runs on the built package and prints its expected output', () => {
  const code = nodeExample(readme);
  const want = expectedOutput(code);
  assert.ok(want.length >= 3, 'the example has expected output in comments');
  const built = [path.join(root, 'wasm', 'js', 'padic.wasm'), path.join(root, 'target', 'wasm', 'padic.wasm')].find(existsSync);
  assert.ok(built, 'padic.wasm exists (tools/gate.sh builds target/wasm/padic.wasm)');
  const tmp = mkdtempSync(path.join(tmpdir(), 'padic-readme-'));
  try {
    copyFileSync(path.join(root, 'wasm', 'js', 'padic.js'), path.join(tmp, 'padic.js'));
    copyFileSync(built, path.join(tmp, 'padic.wasm'));
    writeFileSync(path.join(tmp, 'package.json'), '{"type":"module"}\n');
    assert.ok(code.includes("from '@ricemath/padic'"), 'the example imports @ricemath/padic');
    writeFileSync(path.join(tmp, 'example.mjs'), code.replace("from '@ricemath/padic'", "from './padic.js'"));
    const out = execFileSync(process.execPath, [path.join(tmp, 'example.mjs')], { encoding: 'utf8' });
    assert.deepEqual(out.trimEnd().split('\n'), want);
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
});

test('each function has a section, and each example block prints the text block after it', () => {
  const built = [path.join(root, 'wasm', 'js', 'padic.wasm'), path.join(root, 'target', 'wasm', 'padic.wasm')].find(existsSync);
  assert.ok(built, 'padic.wasm exists');
  const dts = readFileSync(path.join(root, 'wasm', 'js', 'padic.d.ts'), 'utf8');
  const names = [...dts.matchAll(/^  (\w+)\(.*\): .+;$/gm)].map(m => m[1]);
  const block = /\n {2}```js\n([\s\S]*?)\n {2}```\n\n {2}```text\n([\s\S]*?)\n {2}```\n/g;
  const examples = [...readme.matchAll(/\n### `(\w+)`\n([\s\S]*?)(?=\n### |\n#### |\n## )/g)];
  const bySection = new Map(examples.map(m => [m[1], m[2]]));
  for (const n of names) assert.ok(bySection.has(n), `README has a section for ${n}`);
  const unindent = t => t.split('\n').map(l => l.slice(2)).join('\n');
  const tmp = mkdtempSync(path.join(tmpdir(), 'padic-readme-fn-'));
  try {
    copyFileSync(path.join(root, 'wasm', 'js', 'padic.js'), path.join(tmp, 'padic.js'));
    copyFileSync(built, path.join(tmp, 'padic.wasm'));
    writeFileSync(path.join(tmp, 'package.json'), '{"type":"module"}\n');
    const cases = [];
    for (const [name, text] of bySection) {
      const m = [...text.matchAll(block)];
      assert.equal(m.length, 1, `section ${name} has one example block and one output block`);
      cases.push([name, unindent(m[0][1]), unindent(m[0][2])]);
    }
    const script = ["import { load } from './padic.js';", 'const { f64 } = await load();',
      "const show = value => JSON.stringify(value, (_, v) => typeof v === 'bigint' ? v.toString() : v);",
      ...cases.map(([name, code], i) => `console.log('@@${i}');\n{\n${code}\n}`)].join('\n');
    writeFileSync(path.join(tmp, 'examples.mjs'), script);
    const out = execFileSync(process.execPath, [path.join(tmp, 'examples.mjs')], { encoding: 'utf8' });
    const got = out.split(/^@@\d+\n/m).slice(1).map(t => t.trimEnd());
    assert.equal(got.length, cases.length);
    cases.forEach(([name, , want], i) => assert.equal(got[i], want, `example of ${name}`));
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
});
