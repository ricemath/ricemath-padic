import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/padic.js";
import type { Row } from "../src/engine.ts";
import { setEngine } from "../src/engine.ts";
import * as fn from "../src/functions.ts";
import { fromNumber, hex, readFixtureRows, readResults, toNumber } from "./lib/fixtures.ts";
import type { ResultLine } from "./lib/fixtures.ts";

type Cell = number | string;
type Result = Cell | boolean | Row;
const FILES = [
  "tests/fixtures/exact.tsv",
  ...["factorial", "general_hensel", "hilbert", "mahler", "newton", "nth_root"],
  ...["quadratic_form", "roots_in_zp", "unit_power"],
].map((f): string => (f.includes("/") ? f : `tests/data/${f}.tsv`));

const results = process.env.RICEMATH_PADIC_RESULTS;
assert.ok(results, "RICEMATH_PADIC_RESULTS must name the fixture results file");
const wasm = process.env.RICEMATH_PADIC_WASM;
assert.ok(wasm, "RICEMATH_PADIC_WASM must name the wasm module");
const module = await load(await readFile(wasm));
setEngine(module);

const unsigned = (n: bigint): Cell => (n > 9007199254740991n ? n.toString() : Number(n));
const signed = (n: bigint): Cell => {
  const v = BigInt.asIntN(64, n);
  return v > 9007199254740991n || v < -9007199254740991n ? v.toString() : Number(v);
};
const small = (n: bigint): number => toNumber(n);
const num = (n: bigint): Cell => unsigned(n);
function padic(a: readonly bigint[], at: number): Row {
  const [p = 0n, unit = 0n, val = 0n, prec = 0n] = a.slice(at, at + 4);
  return [[num(p), small(val), num(unit), small(prec)]];
}
function padics(a: readonly bigint[], at: number): Row {
  const rows: Row = [];
  for (let i = at; i < a.length; i += 4) rows.push(...padic(a, i));
  return rows;
}
const at = (a: readonly bigint[], i: number): bigint => a[i] ?? 0n;
const col = (a: readonly bigint[], from: number, map: (n: bigint) => Cell): Row =>
  a.slice(from).map((n): Cell[] => [map(n)]);

/** Excel call per function name, from the argument words of the native replay. */
const bound: Record<string, (a: readonly bigint[]) => Result> = {
  add: (a) => fn.add(padic(a, 0), padic(a, 4)),
  sub: (a) => fn.sub(padic(a, 0), padic(a, 4)),
  mul: (a) => fn.mul(padic(a, 0), padic(a, 4)),
  neg: (a) => fn.neg(padic(a, 0)),
  div: (a) => fn.div(padic(a, 0), padic(a, 4)),
  inverse: (a) => fn.inverse(padic(a, 0)),
  pow: (a) => fn.pow(padic(a, 0), signed(at(a, 4))),
  from_integer: (a) => fn.from_integer(num(at(a, 0)), wide(at(a, 1), at(a, 2)), small(at(a, 3))),
  from_rational: (a) =>
    fn.from_rational(
      num(at(a, 0)),
      wide(at(a, 1), at(a, 2)),
      wide(at(a, 3), at(a, 4)),
      small(at(a, 5)),
    ),
  digits: (a) => fn.digits(padic(a, 0)),
  from_digits: (a) => fn.from_digits(num(at(a, 0)), small(at(a, 1)), col(a, 2, num)),
  to_rational: (a) => fn.to_rational(padic(a, 0)),
  mahler_coefficients: (a) => fn.mahler_coefficients(padics(a, 0)),
  mahler_values: (a) => fn.mahler_values(padics(a, 0)),
  roots_mod_p: (a) => fn.roots_mod_p(num(at(a, 0)), col(a, 1, signed)),
  hensel_lift: (a) =>
    fn.hensel_lift(num(at(a, 0)), col(a, 3, signed), num(at(a, 1)), small(at(a, 2))),
  hensel_lift_general: (a) =>
    fn.hensel_lift_general(
      num(at(a, 0)),
      col(a, 4, signed),
      num(at(a, 1)),
      small(at(a, 2)),
      small(at(a, 3)),
    ),
  simple_roots: (a) => fn.simple_roots(num(at(a, 0)), col(a, 2, signed), small(at(a, 1))),
  newton_polygon: (a) => fn.newton_polygon(num(at(a, 0)), col(a, 1, signed)),
  root_valuations: (a) => fn.root_valuations(num(at(a, 0)), col(a, 1, signed)),
  roots_in_zp: (a) => fn.roots_in_zp(num(at(a, 0)), col(a, 2, signed), small(at(a, 1))),
  sqrt: (a) => fn.sqrt(padic(a, 0)),
  is_square: (a) => fn.is_square(padic(a, 0)),
  teichmuller: (a) => fn.teichmuller(num(at(a, 0)), num(at(a, 1)), small(at(a, 2))),
  hilbert_symbol: (a) => fn.hilbert_symbol(padic(a, 0), padic(a, 4)),
};
function wide(lo: bigint, hi: bigint): Cell {
  const n = BigInt.asIntN(128, lo | (hi << 64n));
  return n >= -9007199254740991n && n <= 9007199254740991n ? Number(n) : n.toString();
}

const f64 = (n: number): string => hex(fromNumber(n));
const u64 = (c: Cell | undefined): string => hex(BigInt(c ?? 0));
const PADIC = new Set([
  ...["add", "sub", "mul", "neg"],
  ...["div", "inverse", "pow", "from_integer", "from_rational", "from_digits", "mahler_values"],
  ...["mahler_coefficients", "hensel_lift", "hensel_lift_general", "simple_roots", "sqrt"],
  ...["roots_in_zp", "teichmuller"],
]);
/** Value words of the native result for the Excel value of a function. */
function expected(name: string, value: Result): string {
  const rows = typeof value === "object" ? value : [];
  const out: string[] = [];
  if (typeof value === "boolean") out.push(f64(Number(value)));
  else if (typeof value === "number") out.push(f64(value));
  else if (name === "to_rational")
    for (const c of rows[0] ?? []) {
      const n = BigInt.asUintN(128, BigInt(c));
      out.push(hex(n), hex(n >> 64n));
    }
  else
    for (const r of rows) {
      const [a, b, c] = r;
      if (PADIC.has(name)) out.push(u64(a), u64(c), f64(Number(b)), f64(Number(r[3])));
      else if (name === "newton_polygon") out.push(f64(Number(a)), f64(Number(b)));
      else if (name === "root_valuations") out.push(u64(a), u64(b), f64(Number(c)));
      else out.push(u64(a));
    }
  return out.length === 0 ? "-" : out.join(",");
}
function run(name: string, line: ResultLine): string {
  const outcome = (): Result => {
    const f = bound[name];
    assert.ok(f);
    return f(line.args);
  };
  if ((line.status & 255) !== 0) {
    const code = (line.status & 255) < 3 ? "#NUM!" : "#VALUE!";
    assert.throws(
      outcome,
      (e: unknown): boolean => e instanceof Error && e.message.startsWith(code),
    );
    return "error";
  }
  return expected(name, outcome());
}

await test("Given the results file, when replayed, then bound functions give the same bits", () => {
  const lines = readResults(results);
  const rows = FILES.reduce(
    (n, f): number => n + readFixtureRows(`${import.meta.dirname}/../../${f}`).length,
    0,
  );
  assert.equal(lines.length, rows, "every fixture row has one R line");
  let replayed = 0;
  const skipped = new Map<string, number>();
  for (const line of lines) {
    const name = module.functionNames[line.number] ?? "";
    if (!(name in bound)) {
      skipped.set(name, (skipped.get(name) ?? 0) + 1);
      continue;
    }
    const got = run(name, line);
    if (got !== "error") assert.equal(got, line.out, `${name} ${line.kind}`);
    replayed += 1;
  }
  console.log(`replayed ${replayed.toString()} lines; not bound yet:`, Object.fromEntries(skipped));
  assert.ok(replayed > 0);
});
