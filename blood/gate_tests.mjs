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
  ]) assert.throws(() => validateSummary(text, 2));
  assert.throws(() => validateSummary('', 0));
});
