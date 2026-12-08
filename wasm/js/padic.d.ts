/** Exact p-adic normal form; val and prec are small integer numbers. */
export type Padic = Readonly<{ p: bigint; unit: bigint; val: number; prec: number }>;
export type Vertex = Readonly<{ degree: number; valuation: number }>;
export type RootValuation = Readonly<{ numerator: bigint; denominator: bigint; multiplicity: number }>;
export type Rational = readonly [bigint, bigint];
export type Result = Padic | Vertex | RootValuation | bigint | number | boolean | readonly Result[];
export declare const STATUS: Readonly<{ OK: 0; INVALID_INPUT: 1; NO_VALUE: 2; NULL_POINTER: 3; PANIC: 4; UNKNOWN_ERROR: 5; BAD_CALL: 100 }>;
export declare class PadicError extends Error {
  status: number;
  code: string;
  input: string;
  reason: string;
  constructor(status: number, code: string, input: string, reason: string);
}
export interface Functions {
  call(name: string, args: readonly unknown[]): Result;
  add(a: Padic, b: Padic): Padic;
  sub(a: Padic, b: Padic): Padic;
  mul(a: Padic, b: Padic): Padic;
  div(a: Padic, b: Padic): Padic;
  neg(x: Padic): Padic;
  inverse(x: Padic): Padic;
  log(x: Padic): Padic;
  exp(x: Padic): Padic;
  moritaGamma(x: Padic): Padic;
  sqrt(x: Padic): Padic;
  pow(x: Padic, e: bigint): Padic;
  isSquare(x: Padic): boolean;
  teichmuller(p: bigint, a: bigint, prec: number): Padic;
  fromInteger(p: bigint, n: bigint, prec: number): Padic;
  fromRational(p: bigint, num: bigint, den: bigint, prec: number): Padic;
  new(p: bigint, val: number, unit: bigint, prec: number): Padic;
  zero(p: bigint, abs_prec: number): Padic;
  valuation(p: bigint, n: bigint): number;
  rationalValuation(p: bigint, num: bigint, den: bigint): number;
  factorialValuation(p: bigint, n: bigint): bigint;
  binomialValuation(p: bigint, n: bigint, k: bigint): bigint;
  padicAbs(p: bigint, num: bigint, den: bigint): Rational;
  digits(x: Padic): readonly bigint[];
  fromDigits(p: bigint, val: number, digits: readonly bigint[]): Padic;
  toRational(x: Padic): Rational;
  rootsModP(p: bigint, coeffs: readonly bigint[]): readonly bigint[];
  henselLift(p: bigint, a0: bigint, prec: number, coeffs: readonly bigint[]): Padic;
  simpleRoots(p: bigint, prec: number, coeffs: readonly bigint[]): readonly Padic[];
  mahlerCoefficients(values: readonly Padic[]): readonly Padic[];
  mahlerValues(coeffs: readonly Padic[]): readonly Padic[];
  henselLiftGeneral(p: bigint, a0: bigint, k: number, prec: number, coeffs: readonly bigint[]): Padic;
  newtonPolygon(p: bigint, coeffs: readonly bigint[]): readonly Vertex[];
  rootValuations(p: bigint, coeffs: readonly bigint[]): readonly RootValuation[];
  rootsInZp(p: bigint, prec: number, coeffs: readonly bigint[]): readonly Padic[];
  factorialUnit(p: bigint, n: bigint, prec: number): Padic;
  factorialPadic(p: bigint, n: bigint, prec: number): Padic;
  binomialPadic(p: bigint, n: bigint, k: bigint, prec: number): Padic;
  principalUnit(x: Padic): Padic;
  unitPower(x: Padic, a: Padic): Padic;
  principalRoot(x: Padic, n: bigint): Padic;
  nthRootCount(p: bigint, n: bigint): bigint;
  isNthPower(x: Padic, n: bigint): boolean;
  nthRoot(x: Padic, n: bigint): Padic;
  hilbertSymbol(a: Padic, b: Padic): number;
  squareClass(x: Padic): bigint;
  formDiscriminant(diag: readonly Padic[]): bigint;
  hasseInvariant(diag: readonly Padic[]): number;
  isIsotropic(diag: readonly Padic[]): boolean;
}
export interface Module {
  version: string;
  exports: WebAssembly.Exports;
  functionNames: readonly string[];
  f64: Functions;
}
/** File name of the packaged module, next to padic.js. */
export declare const WASM_FILE: 'padic.wasm';
/** With no argument, loads the packaged padic.wasm (Node: node:fs, browser: fetch). */
export declare function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Module>;
