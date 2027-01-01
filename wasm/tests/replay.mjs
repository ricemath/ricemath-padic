// Replays the R lines of fixture_results (native build) through the module; bits must be equal.
// Usage: node replay.mjs <padic.wasm> <fixture_results.tsv>
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { load, PadicError } from '../js/padic.js';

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

// The fresh draw: tests/sverif/generated/fresh_points.tsv, replayed by function name with exact equality.
// The module has no output capacity, so a row whose expected error is a too-small `out` is counted as
// skipped, and so is a function that the module does not export.
const freshPath = fileURLToPath(new URL('../../tests/sverif/generated/fresh_points.tsv', import.meta.url));
if (!existsSync(freshPath)) {
  console.log('fresh_points.tsv absent: replay skipped');
} else {
  const int = t => BigInt(t);
  const nums = t => t.split(',').map(int);
  const mkPadic = (p, t) => {
    const [body, q] = t.split('@');
    const [val, unit, prec] = body.split(':');
    return { p: q ? int(q) : p, unit: int(unit), val: Number(val), prec: Number(prec) };
  };
  const shape = {
    valuation: (p, a) => [p, int(a[0])],
    rational_valuation: (p, a) => [p, int(a[0]), int(a[1])],
    factorial_valuation: (p, a) => [p, int(a[0])],
    binomial_valuation: (p, a) => [p, int(a[0]), int(a[1])],
    padic_abs: (p, a) => [p, int(a[0]), int(a[1])],
    nth_root_count: (p, a) => [p, int(a[0])],
    from_integer: (p, a) => [p, int(a[0]), Number(a[1])],
    from_rational: (p, a) => [p, int(a[0]), int(a[1]), Number(a[2])],
    teichmuller: (p, a) => [p, int(a[0]), Number(a[1])],
    factorial_unit: (p, a) => [p, int(a[0]), Number(a[1])],
    pow: (p, a) => [mkPadic(p, a[0]), int(a[1])],
    is_nth_power: (p, a) => [mkPadic(p, a[0]), int(a[1])],
    nth_root: (p, a) => [mkPadic(p, a[0]), int(a[1])],
    digits: (p, a) => [mkPadic(p, a[0])],
    from_digits: (p, a) => [p, Number(a[0]), a.slice(1).map(int)],
    roots_mod_p: (p, a) => [p, nums(a[0])],
    hensel_lift: (p, a) => [p, int(a[1]), Number(a[2]), nums(a[0])],
    hensel_lift_general: (p, a) => [p, int(a[1]), Number(a[2]), Number(a[3]), nums(a[0])],
    simple_roots: (p, a) => [p, Number(a[1]), nums(a[0])],
    roots_in_zp: (p, a) => [p, Number(a[1]), nums(a[0])],
    newton_polygon: (p, a) => [p, nums(a[0])],
    mahler_coefficients: (p, a) => [a[0].split(',').map(t => mkPadic(p, t))],
    mahler_values: (p, a) => [a[0].split(',').map(t => mkPadic(p, t))],
    form_discriminant: (p, a) => [a[0].split(',').map(t => mkPadic(p, t))],
    hasse_invariant: (p, a) => [a[0].split(',').map(t => mkPadic(p, t))],
    is_isotropic: (p, a) => [a[0].split(',').map(t => mkPadic(p, t))],
  };
  const padicText = v => `${v.val}:${v.unit}:${v.prec}`;
  const show = (name, v) => {
    if (typeof v === 'boolean') return v ? '1' : '0';
    if (Array.isArray(v)) {
      if (name === 'padic_abs' || name === 'to_rational') return v.join(';');
      const rows = v.map(x => (typeof x === 'object' ? (x.degree === undefined ? padicText(x) : `${x.degree}:${x.valuation}`) : String(x)));
      if (name === 'roots_in_zp') {
        return v.map(x => String(x.unit * (x.p ** BigInt(x.val)))).join(';') || '-';
      }
      return rows.join(';') || '-';
    }
    if (v && typeof v === 'object') return padicText(v);
    return String(v);
  };
  const camel = s => s.split('_').map(w => w[0].toUpperCase() + w.slice(1)).join('');
  const names = new Set(m.functionNames);
  const skipped = new Set();
  let fresh = 0;
  for (const line of readFileSync(freshPath, 'utf8').split('\n')) {
    if (!line || line.startsWith('#') || line.startsWith('function\t')) continue;
    const [name, , p, args, error, want] = line.split('\t');
    if (!names.has(name) || error.endsWith(':out')) { skipped.add(name); continue; }
    const a = args.split(';');
    const prime = int(p);
    let input;
    if (shape[name]) input = shape[name](prime, a);
    else if (a[0].includes(':')) input = a.map(t => mkPadic(prime, t));
    else { skipped.add(name); continue; }
    fresh++;
    let got = '-', fault = '-';
    try { got = show(name, f.call(name, input)); } catch (e) {
      if (!(e instanceof PadicError)) throw e;
      fault = camel(e.code) + (e.input ? `:${e.input}` : '');
    }
    if (got !== want || fault !== error) diffs.push(`fresh ${name} ${args}: ${got}/${fault} != ${want}/${error}`);
  }
  if (fresh === 0) diffs.push('no fresh row replayed');
  console.log(`wasm fresh replay: ${fresh} rows; skipped functions or capacity rows: ${[...skipped].join(',')}`);
}
if (diffs.length) {
  console.error(diffs.slice(0, 20).join('\n'));
  console.error(`wasm replay: ${diffs.length} differences`);
  process.exit(1);
}
console.log(`wasm replay: ${rows} fixture rows with equal bits`);
