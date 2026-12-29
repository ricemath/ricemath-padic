// Given no gprbuild on PATH, when the Ada gate runs, then it fails and names gprbuild.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import test from 'node:test';

const root = path.resolve(import.meta.dirname, '../..');

test('missing gprbuild fails the Ada gate and leaves ada clean', () => {
  const bin = fs.mkdtempSync(path.join(os.tmpdir(), 'padic-ada-gate-'));
  try {
    fs.symlinkSync('/usr/bin/find', path.join(bin, 'find'));
    const before = spawnSync('git', ['status', '--short', '--', 'ada/'], { cwd: root, encoding: 'utf8' });
    assert.equal(before.status, 0, before.stderr);
    const result = spawnSync('/bin/bash', ['ada/gate.sh'], {
      cwd: root, env: { ...process.env, PATH: bin, HOME: bin }, encoding: 'utf8', timeout: 5000,
    });
    assert.notEqual(result.status, 0, result.stdout + result.stderr);
    assert.match(result.stdout + result.stderr, /gprbuild/);
    assert.match(result.stdout + result.stderr, /must be installed/);
    assert.equal((result.stdout + result.stderr).includes('SKIPPED: gprbuild'), false);
    const after = spawnSync('git', ['status', '--short', '--', 'ada/'], { cwd: root, encoding: 'utf8' });
    assert.equal(after.status, 0, after.stderr);
    assert.equal(after.stdout, before.stdout);
  } finally {
    fs.rmSync(bin, { recursive: true, force: true });
  }
});

// Given an installed builder that fails, when the gate runs, then it fails without a skip.
test('an Ada build failure stops the gate', () => {
  const bin = fs.mkdtempSync(path.join(os.tmpdir(), 'padic-ada-failure-'));
  try {
    fs.writeFileSync(path.join(bin, 'gprbuild'), '#!/bin/sh\nexit 23\n', { mode: 0o755 });
    const result = spawnSync('/bin/bash', ['ada/gate.sh'], {
      cwd: root, env: { ...process.env, PATH: bin, HOME: bin }, encoding: 'utf8', timeout: 5000,
    });
    assert.equal(result.status, 23, result.stdout + result.stderr);
    assert.equal(result.stdout.includes('SKIPPED:'), false);
  } finally {
    fs.rmSync(bin, { recursive: true, force: true });
  }
});
