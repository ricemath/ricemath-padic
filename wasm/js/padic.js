/** Exact integer values use bigint; small scalar fields use number. */
export const STATUS = Object.freeze({ OK: 0, INVALID_INPUT: 1, NO_VALUE: 2,
  NULL_POINTER: 3, PANIC: 4, UNKNOWN_ERROR: 5, BAD_CALL: 100 });

export class PadicError extends Error {
  /** @param {number} status @param {string} code @param {string} input @param {string} reason */
  constructor(status, code, input, reason) {
    super(`${code}${input ? ` (${input})` : ''}: ${reason}`);
    this.name = 'PadicError';
    this.status = status; this.code = code; this.input = input; this.reason = reason;
  }
}
/** Member, module name, argument names, wire types, result type. No function numbers. */
const members = [
  ['add', 'add', 'a b', 'v v', 'v'],
  ['sub', 'sub', 'a b', 'v v', 'v'],
  ['mul', 'mul', 'a b', 'v v', 'v'],
  ['div', 'div', 'a b', 'v v', 'v'],
  ['neg', 'neg', 'x', 'v', 'v'],
  ['inverse', 'inverse', 'x', 'v', 'v'],
  ['log', 'log', 'x', 'v', 'v'],
  ['exp', 'exp', 'x', 'v', 'v'],
  ['moritaGamma', 'morita_gamma', 'x', 'v', 'v'],
  ['sqrt', 'sqrt', 'x', 'v', 'v'],
  ['pow', 'pow', 'x e', 'v i', 'v'],
  ['isSquare', 'is_square', 'x', 'v', 'b'],
  ['teichmuller', 'teichmuller', 'p a prec', 'u u s', 'v'],
  ['fromInteger', 'from_integer', 'p n prec', 'u j s', 'v'],
  ['fromRational', 'from_rational', 'p num den prec', 'u j j s', 'v'],
  ['new', 'new', 'p val unit prec', 'u s u s', 'v'],
  ['zero', 'zero', 'p abs_prec', 'u s', 'v'],
  ['valuation', 'valuation', 'p n', 'u j', 's'],
  ['rationalValuation', 'rational_valuation', 'p num den', 'u j j', 's'],
  ['factorialValuation', 'factorial_valuation', 'p n', 'u u', 'u'],
  ['binomialValuation', 'binomial_valuation', 'p n k', 'u u u', 'u'],
  ['padicAbs', 'padic_abs', 'p num den', 'u j j', 'q'],
  ['digits', 'digits', 'x', 'v', 'u*'],
  ['fromDigits', 'from_digits', 'p val digits', 'u s u*', 'v'],
  ['toRational', 'to_rational', 'x', 'v', 'r'],
  ['rootsModP', 'roots_mod_p', 'p coeffs', 'u i*', 'u*'],
  ['henselLift', 'hensel_lift', 'p a0 prec coeffs', 'u u s i*', 'v'],
  ['simpleRoots', 'simple_roots', 'p prec coeffs', 'u s i*', 'v*'],
  ['mahlerCoefficients', 'mahler_coefficients', 'values', 'v*', 'v*'],
  ['mahlerValues', 'mahler_values', 'coeffs', 'v*', 'v*'],
  ['henselLiftGeneral', 'hensel_lift_general', 'p a0 k prec coeffs', 'u u s s i*', 'v'],
  ['newtonPolygon', 'newton_polygon', 'p coeffs', 'u i*', 'd*'],
  ['rootValuations', 'root_valuations', 'p coeffs', 'u i*', 't*'],
  ['rootsInZp', 'roots_in_zp', 'p prec coeffs', 'u s i*', 'v*'],
  ['factorialUnit', 'factorial_unit', 'p n prec', 'u u s', 'v'],
  ['factorialPadic', 'factorial_padic', 'p n prec', 'u u s', 'v'],
  ['binomialPadic', 'binomial_padic', 'p n k prec', 'u u u s', 'v'],
  ['principalUnit', 'principal_unit', 'x', 'v', 'v'],
  ['unitPower', 'unit_power', 'x a', 'v v', 'v'],
  ['principalRoot', 'principal_root', 'x n', 'v u', 'v'],
  ['nthRootCount', 'nth_root_count', 'p n', 'u u', 'u'],
  ['isNthPower', 'is_nth_power', 'x n', 'v u', 'b'],
  ['nthRoot', 'nth_root', 'x n', 'v u', 'v'],
  ['hilbertSymbol', 'hilbert_symbol', 'a b', 'v v', 's'],
  ['squareClass', 'square_class', 'x', 'v', 'j'],
  ['formDiscriminant', 'form_discriminant', 'diag', 'v*', 'j'],
  ['hasseInvariant', 'hasse_invariant', 'diag', 'v*', 's'],
  ['isIsotropic', 'is_isotropic', 'diag', 'v*', 'b'],
];
/** @param {string} reason @returns {never} */
function bad(reason) { throw new PadicError(100, 'bad_call', '', reason); }
/** @param {unknown} value @param {number} bits @param {boolean} signed */
function integer(value, bits, signed) {
  if (typeof value !== 'bigint') return bad('integer arguments must be bigint');
  const bound = 1n << BigInt(bits - (signed ? 1 : 0));
  if (value < (signed ? -bound : 0n) || value >= bound) return bad('integer out of range');
  return value;
}
/** @param {string} type @param {unknown} value @returns {(number | bigint)[]} */
function encode(type, value) {
  if (type.endsWith('*')) {
    if (!Array.isArray(value)) return bad('list argument must be an array');
    return value.flatMap(v => encode(type.slice(0, -1), v));
  }
  if (type === 'v') {
    if (!value || typeof value !== 'object') return bad('expected a p-adic object');
    const v = /** @type {import('./padic.js').Padic} */ (value);
    return [...encode('u', v.p), ...encode('u', v.unit), ...encode('s', v.val), ...encode('s', v.prec)];
  }
  if (type === 's') {
    if (typeof value !== 'number' || !Number.isInteger(value)) return bad('expected an integer number');
    return [value];
  }
  const n = integer(value, type === 'j' ? 128 : 64, type !== 'u');
  return type === 'j' ? [BigInt.asUintN(64, n), BigInt.asUintN(64, n >> 64n)] : [BigInt.asUintN(64, n)];
}

/** File name of the module packaged next to this file (wasm/build-npm.sh copies it here). */
export const WASM_FILE = 'padic.wasm';
/** Read the packaged module: node:fs for a file: URL (Node), fetch for any other URL (browser).
 * The node: specifiers are variables, so a browser bundler does not resolve them.
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packaged() {
  const url = new URL(WASM_FILE, import.meta.url);
  if (url.protocol === 'file:') {
    const fsName = 'node:fs/promises', urlName = 'node:url';
    const { readFile } = await import(fsName);
    const { fileURLToPath } = await import(urlName);
    return /** @type {ArrayBufferView} */ (await readFile(fileURLToPath(url)));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: HTTP ${response.status}`);
  return response.arrayBuffer();
}
/** Instantiate local bytes or a compiled module. With no argument, load the packaged padic.wasm.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 * @returns {Promise<import('./padic.js').Module>}
 */
export async function load(source) {
  if (source === undefined) source = await packaged();
  const module = source instanceof WebAssembly.Module ? source : await WebAssembly.compile(
    source instanceof ArrayBuffer ? source : new Uint8Array(new Uint8Array(source.buffer, source.byteOffset, source.byteLength)));
  const instance = await WebAssembly.instantiate(module, {});
  const exports = instance.exports;
  const memory = /** @type {WebAssembly.Memory} */ (exports['memory']);
  /** @param {string} name @param {number[]} args @returns {number} */
  const abi = (name, ...args) => /** @type {Function} */ (exports[`rm_padic_wasm_${name}`])(...args);
  const decoder = new TextDecoder();
  /** @param {number} ptr @returns {string} */
  const text = ptr => {
    const bytes = new Uint8Array(memory.buffer);
    let end = ptr; while (bytes[end] !== 0 && end < bytes.length) end++;
    return decoder.decode(bytes.subarray(ptr, end));
  };
  const count = abi('function_count');
  const functionNames = Object.freeze(Array.from({ length: count }, (_, i) => text(abi('function_name', i))));
  /** @param {string} name @param {readonly unknown[]} args */
  const call = (name, args) => {
    const index = functionNames.indexOf(name);
    const row = members.find(row => row[1] === name);
    if (index < 0 || !row) return bad(`unknown function: ${name}`);
    const [, , names, types, result] = row;
    if (!Array.isArray(args) || args.length !== names.split(' ').length) return bad(`expected arguments: ${names}`);
    const slots = types.split(' ').flatMap((type, i) => encode(type, args[i]));
    if (slots.length > 16777216) return bad('argument list exceeds limit');
    const ptr = abi('args', slots.length);
    if (!ptr && slots.length) return bad('argument allocation failed');
    const input = new DataView(memory.buffer);
    slots.forEach((v, i) => typeof v === 'bigint' ? input.setBigUint64(ptr + i * 8, v, true) : input.setFloat64(ptr + i * 8, v, true));
    const status = abi('call', index);
    if (status !== 0) {
      const detail = abi('error_ptr');
      throw new PadicError(status, text(abi('status_name', status)), text(detail + 48), text(detail + 80));
    }
    const start = abi('result_ptr'), length = abi('result_len');
    const view = new DataView(memory.buffer);
    let offset = start;
    /** @param {string} type @returns {import('./padic.js').Result} */
    const read = type => {
      if (type.endsWith('*')) {
        const values = []; while (offset < start + length * 8) values.push(read(type.slice(0, -1)));
        return Object.freeze(values);
      }
      if (type === 'v') return Object.freeze({ p: big(), unit: big(), val: small(), prec: small() });
      if (type === 'd') return Object.freeze({ degree: small(), valuation: small() });
      if (type === 't') return Object.freeze({ numerator: BigInt.asIntN(64, big()), denominator: big(), multiplicity: small() });
      if (type === 'r' || type === 'q') return Object.freeze([read(type === 'r' ? 'j' : 'h'), read(type === 'r' ? 'j' : 'h')]);
      if (type === 'j' || type === 'h') { const n = big() | (big() << 64n); return type === 'j' ? BigInt.asIntN(128, n) : n; }
      if (type === 'u') return big();
      if (type === 'b') return small() !== 0;
      return small();
    };
    const big = () => { const n = view.getBigUint64(offset, true); offset += 8; return n; };
    const small = () => { const n = view.getFloat64(offset, true); offset += 8; return n; };
    return read(result);
  };
  const f64 = Object.freeze(Object.assign({ call }, Object.fromEntries(members.map(([member, name]) =>
    [member, /** @param {unknown[]} args */ (...args) => call(name, args)]))));
  return { version: text(abi('version')), exports, functionNames,
    f64: /** @type {import('./padic.js').Functions} */ (/** @type {unknown} */ (f64)) };
}
