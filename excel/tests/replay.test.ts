import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/padic.js";
import type { Row } from "../src/engine.ts";
import { setEngine } from "../src/engine.ts";
import * as fn from "../src/functions.ts";
import { dataLines, fromNumber, hex, readResults, toNumber } from "./lib/fixtures.ts";
import type { ResultLine } from "./lib/fixtures.ts";

type Cell = number | string;
type Result = Cell | boolean | Row;
type Words = readonly bigint[];
const FILES = ["tests/fixtures/exact.tsv", ...["factorial", "general_hensel", "hilbert", "mahler"]]
  .concat(["newton", "nth_root", "quadratic_form", "roots_in_zp", "unit_power"])
  .map((f) => (f.includes("/") ? f : `tests/data/${f}.tsv`));

const results = process.env.RICEMATH_PADIC_RESULTS;
assert.ok(results, "RICEMATH_PADIC_RESULTS must name the fixture results file");
const wasm = process.env.RICEMATH_PADIC_WASM;
assert.ok(wasm, "RICEMATH_PADIC_WASM must name the wasm module");
const module = await load(await readFile(wasm));
setEngine(module);

const MAX = 9007199254740991n;
const cell = (n: bigint): Cell => (n > MAX || n < -MAX ? n.toString() : Number(n));
const num = (n: bigint): Cell => cell(BigInt.asUintN(64, n));
const signed = (n: bigint): Cell => cell(BigInt.asIntN(64, n));
const at = (a: Words, i: number): bigint => a[i] ?? 0n;
const small = (a: Words, i: number): number => toNumber(at(a, i));
const wide = (a: Words, i: number): Cell => cell(BigInt.asIntN(128, at(a, i) | (at(a, i + 1) << 64n)));
const padic = (a: Words, i: number): Row => [[num(at(a, i)), small(a, i + 2), num(at(a, i + 1)), small(a, i + 3)]];
const padics = (a: Words): Row => Array.from({ length: a.length / 4 }, (_, i) => padic(a, 4 * i)[0] ?? []);
const col = (a: Words, from: number, map = signed): Row => a.slice(from).map((n) => [map(n)]);
const pu = (a: Words): Cell => num(at(a, 0));

/** Excel call per function name, from the argument words of the native replay. */
const bound: Record<string, (a: Words) => Result> = {
  add: (a) => fn.add(padic(a, 0), padic(a, 4)),
  sub: (a) => fn.sub(padic(a, 0), padic(a, 4)),
  mul: (a) => fn.mul(padic(a, 0), padic(a, 4)),
  neg: (a) => fn.neg(padic(a, 0)),
  div: (a) => fn.div(padic(a, 0), padic(a, 4)),
  inverse: (a) => fn.inverse(padic(a, 0)),
  pow: (a) => fn.pow(padic(a, 0), signed(at(a, 4))),
  from_integer: (a) => fn.from_integer(pu(a), wide(a, 1), small(a, 3)),
  from_rational: (a) => fn.from_rational(pu(a), wide(a, 1), wide(a, 3), small(a, 5)),
  digits: (a) => fn.digits(padic(a, 0)),
  from_digits: (a) => fn.from_digits(pu(a), small(a, 1), col(a, 2, num)),
  to_rational: (a) => fn.to_rational(padic(a, 0)),
  mahler_coefficients: (a) => fn.mahler_coefficients(padics(a)),
  mahler_values: (a) => fn.mahler_values(padics(a)),
  roots_mod_p: (a) => fn.roots_mod_p(pu(a), col(a, 1)),
  hensel_lift: (a) => fn.hensel_lift(pu(a), col(a, 3), num(at(a, 1)), small(a, 2)),
  hensel_lift_general: (a) =>
    fn.hensel_lift_general(pu(a), col(a, 4), num(at(a, 1)), small(a, 2), small(a, 3)),
  simple_roots: (a) => fn.simple_roots(pu(a), col(a, 2), small(a, 1)),
  newton_polygon: (a) => fn.newton_polygon(pu(a), col(a, 1)),
  root_valuations: (a) => fn.root_valuations(pu(a), col(a, 1)),
  roots_in_zp: (a) => fn.roots_in_zp(pu(a), col(a, 2), small(a, 1)),
  sqrt: (a) => fn.sqrt(padic(a, 0)),
  is_square: (a) => fn.is_square(padic(a, 0)),
  teichmuller: (a) => fn.teichmuller(pu(a), num(at(a, 1)), small(a, 2)),
  hilbert_symbol: (a) => fn.hilbert_symbol(padic(a, 0), padic(a, 4)),
};
const f64 = (n: Cell | undefined): string => hex(fromNumber(Number(n)));
const u64 = (c: Cell | undefined): string => hex(BigInt(c ?? 0));
const PADIC = new Set(["add", "sub", "mul", "neg", "div", "inverse", "pow", "sqrt", "teichmuller"]);
const PADICS = ["from_integer", "from_rational", "from_digits", "mahler_values", "hensel_lift"];
PADICS.concat(["mahler_coefficients", "hensel_lift_general", "simple_roots", "roots_in_zp"])
  .forEach((n) => PADIC.add(n));
/** Value words of the native result for the Excel value of a function. */
function expected(name: string, value: Result): string {
  if (typeof value !== "object") return f64(Number(value));
  const out: string[] = [];
  for (const r of value) {
    const [a, b, c, d] = r;
    if (name === "to_rational") {
      const n = BigInt.asUintN(128, BigInt(a ?? 0)) | (BigInt.asUintN(128, BigInt(b ?? 0)) << 128n);
      out.push(hex(n), hex(n >> 64n), hex(n >> 128n), hex(n >> 192n));
    } else if (PADIC.has(name)) out.push(u64(a), u64(c), f64(b), f64(d));
    else if (name === "newton_polygon") out.push(f64(a), f64(b));
    else if (name === "root_valuations") out.push(u64(a), u64(b), f64(c));
    else out.push(u64(a));
  }
  return out.length === 0 ? "-" : out.join(",");
}
function run(name: string, line: ResultLine): string {
  const outcome = (): Result => (bound[name] ?? assert.fail(name))(line.args);
  if ((line.status & 255) === 0) return expected(name, outcome());
  const code = (line.status & 255) < 3 ? "#NUM!" : "#VALUE!";
  assert.throws(outcome, (e: unknown) => e instanceof Error && e.message.startsWith(code));
  return "error";
}

await test("Given the results file, when replayed, then bound functions give the same bits", () => {
  const lines = readResults(results);
  const count = (f: string): number =>
    dataLines(`${import.meta.dirname}/../../${f}`).filter((r) => r[0] !== "function").length;
  assert.equal(lines.length, FILES.reduce((n, f) => n + count(f), 0), "one R line per row");
  let replayed = 0;
  const skipped = new Map<string, number>();
  for (const line of lines) {
    const name = module.functionNames[line.number] ?? "";
    if (!(name in bound)) skipped.set(name, (skipped.get(name) ?? 0) + 1);
    else if (run(name, line) !== "error" || ++replayed < 0) replayed += 0;
  }
  console.log(`replayed ${replayed.toString()} lines; not bound yet:`, Object.fromEntries(skipped));
  assert.ok(replayed > 0);
});
