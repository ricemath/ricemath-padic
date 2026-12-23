// Registry decisions are exercised with fake HTTP responses; these tests never publish.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { centralExists, requireSecrets, requireTag } from './publish.mjs';

test('Central accepts only the exact Cargo version tag', () => {
  requireTag('v0.1.2', '0.1.2');
  for (const tag of ['main', 'v0.1.3', 'c-v0.1.2', '']) {
    assert.throws(() => requireTag(tag, '0.1.2'), /tag must be v0.1.2/);
  }
});

test('Central distinguishes existing, absent, and failed registry checks', async () => {
  for (const [status, exists] of [[200, true], [404, false]]) {
    assert.equal(await centralExists('0.1.2', async (url, options) => {
      assert.equal(url, 'https://repo.maven.apache.org/maven2/com/ricemath/ricemath-padic/0.1.2/ricemath-padic-0.1.2.pom');
      assert.equal(options.method, 'HEAD');
      return { status };
    }), exists);
  }
  for (const status of [401, 429, 500]) {
    await assert.rejects(centralExists('0.1.2', async () => ({ status })), /Maven Central lookup failed/);
  }
  await assert.rejects(centralExists('0.1.2', async () => { throw new Error('offline'); }), /offline/);
});

test('Publication fails clearly for absent secrets without printing secret values', () => {
  assert.throws(() => requireSecrets({}), /Missing maven-central secrets: MAVEN_CENTRAL_USERNAME/);
  assert.throws(() => requireSecrets({ MAVEN_CENTRAL_USERNAME: 'private-value' }), (error) => {
    assert.ok(!error.message.includes('private-value'));
    assert.match(error.message, /MAVEN_CENTRAL_PASSWORD/);
    return true;
  });
  requireSecrets(Object.fromEntries(['MAVEN_CENTRAL_USERNAME', 'MAVEN_CENTRAL_PASSWORD',
    'MAVEN_GPG_PRIVATE_KEY', 'MAVEN_GPG_PASSPHRASE'].map((name) => [name, 'configured'])));
});
