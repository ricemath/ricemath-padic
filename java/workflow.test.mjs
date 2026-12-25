// Offline publication contract checks; the project gate also checks every action pin.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

const workflow = readFileSync('.github/workflows/maven.yml', 'utf8');
const archives = readFileSync('.github/workflows/c-release.yml', 'utf8');

test('Maven publishes only version tags from its protected environment after replay', () => {
  assert.match(workflow, /tags: \['v\*'\]/);
  assert.match(workflow, /workflow_dispatch:/);
  const publish = workflow.split('\n  publish:\n')[1];
  assert.ok(publish);
  assert.match(publish, /needs: \[assemble, replay\]/);
  assert.match(publish, /if: github.event_name == 'push' && startsWith\(github.ref, 'refs\/tags\/v'\)/);
  assert.match(publish, /environment: maven-central/);
  assert.match(publish, /node java\/publish.mjs/);
  for (const line of workflow.split('\n').filter((line) => line.includes('uses:'))) {
    assert.match(line, /uses: (actions\/(checkout|upload-artifact|download-artifact)|dtolnay\/rust-toolchain)@[0-9a-f]{40} # /);
  }
  assert.doesNotMatch(workflow, /uses: ricemath\//);
});

test('Maven native and replay jobs use exactly the C archive runner matrix', () => {
  // Maven ships the 5 original baseline runners, not Windows on Arm64 or the processor-level builds.
  const targets = [...archives.matchAll(/- target: (\S+)\n\s+os: (\S+)\n(?:\s+\w+: \S+\n)*?\s+level: baseline\n/g)]
    .filter(([, target]) => target !== 'aarch64-pc-windows-msvc');
  assert.equal(targets.length, 5);
  for (const [, target, runner] of targets) {
    assert.match(workflow, new RegExp(`target: ${target}\\n\\s+os: ${runner}`));
    assert.ok(workflow.includes(runner));
  }
  assert.match(workflow, /cargo build --offline --locked --release -j 2/);
  assert.match(workflow, /merge-multiple: true/);
  assert.match(workflow, /mvn -B -f java\/pom.xml package/);
  assert.match(workflow, /-cp "\$product\$\{separator\}target\/java-replay"/);
  assert.match(workflow, /-Djava.library.path=/);
  assert.match(workflow, /env -u RICEMATH_PADIC_LIB/);
});
