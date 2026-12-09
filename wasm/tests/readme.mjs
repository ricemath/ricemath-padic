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

const SECTIONS = ['# @ricemath/padic', '## Install', '## Example (Node)', '## Example (browser)', '## Functions',
  '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence'];

/** Heading lines, outside code blocks. */
function headings(text) {
  let fenced = false;
  const found = [];
  for (const l of text.split('\n')) {
    if (l.startsWith('```')) fenced = !fenced;
    else if (!fenced && l.startsWith('#')) found.push(l);
  }
  return found;
}

/** The text of the first code block after the heading "## Example (Node)". */
function nodeExample(text) {
  const start = text.indexOf('\n## Example (Node)\n');
  assert.ok(start >= 0, 'README has the section "## Example (Node)"');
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
      if (!m[1].startsWith('https://')) bad.push(`line ${i + 1} has a link that does not start with https://: ${m[1]}`);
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
