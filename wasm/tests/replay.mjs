// Replays the R lines of fixture_results (native build) through the module; bits must be equal.
// Usage: node replay.mjs <padic.wasm> <fixture_results.tsv>
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load } from '../js/padic.js';

const [wasmPath, tsvPath] = process.argv.slice(2);
const bytes = readFileSync(wasmPath);
const module = await WebAssembly.compile(bytes);
const imports = WebAssembly.Module.imports(module);
assert.deepEqual(imports, [], `the module must have no imports: ${JSON.stringify(imports)}`);
const m = await load(module);
const abi = (name, ...a) => m.exports[`rm_padic_wasm_${name}`](...a);
const memory = m.exports.memory;
const text = ptr => {
  const b = new Uint8Array(memory.buffer);
  let end = ptr;
  while (b[end] !== 0) end++;
  return new TextDecoder().decode(b.subarray(ptr, end));
};
const hex = v => v.toString(16).padStart(16, '0');
const slots = field => (field === '-' ? [] : field.split(','));

const diffs = [];
const seen = new Set();
let rows = 0;
let end = -1;
const note = (line, what) => diffs.push(`${what}: ${line.slice(0, 160)}`);
for (const line of readFileSync(tsvPath, 'utf8').split('\n')) {
  if (line.startsWith('END ')) { end = Number(line.slice(4)); continue; }
  if (!line.startsWith('R\t')) continue;
  const [, , fn, , args, want, status, detail] = line.split('\t');
  const input = slots(args);
  const ptr = abi('args', input.length);
  const view = new DataView(memory.buffer);
  input.forEach((h, i) => view.setBigUint64(ptr + i * 8, BigInt(`0x${h}`), true));
  const got = abi('call', Number(fn));
  rows++;
  seen.add(Number(fn));
  if (got !== Number(status)) { note(line, `status ${got}`); continue; }
  const field = got === 0 ? '-' : text(abi('error_ptr') + 48) || '-';
  if (field !== detail) { note(line, `detail ${field}`); continue; }
  const n = abi('result_len');
  const start = abi('result_ptr');
  const out = new DataView(memory.buffer);
  const result = Array.from({ length: n }, (_, i) => hex(out.getBigUint64(start + i * 8, true)));
  if (result.join(',') !== slots(want).join(',')) note(line, `bits ${result.join(',').slice(0, 60)}`);
}
for (let f = 0; f < m.functionNames.length; f++) {
  // Constructors 15 and 16 are reserved by the ABI and have no fixture rows.
  if (f === 15 || f === 16) {
    abi('args', 0);
    if (abi('call', f) !== 100 || abi('result_len') !== 0) diffs.push(`reserved function ${f} was accepted`);
    continue;
  }
  if (!seen.has(f)) diffs.push(`function ${f} (${m.functionNames[f]}) has no line`);
}
if (rows !== end) diffs.push(`count ${rows} differs from END ${end}`);

// Named members against the generic call.
const f = m.f64;
const x = f.fromInteger(7n, 10n, 4);
const y = f.fromInteger(7n, 3n, 4);
for (const [member, name, args] of [['add', 'add', [x, y]], ['valuation', 'valuation', [7n, -98n]],
  ['hilbertSymbol', 'hilbert_symbol', [x, y]]]) {
  try {
    assert.deepStrictEqual(f[member](...args), f.call(name, args));
  } catch (e) {
    diffs.push(`member ${member} differs from call: ${e.message.split('\n')[0]}`);
  }
}
if (diffs.length) {
  console.error(diffs.slice(0, 20).join('\n'));
  console.error(`wasm replay: ${diffs.length} differences`);
  process.exit(1);
}
console.log(`wasm replay: ${rows} fixture rows with equal bits`);
