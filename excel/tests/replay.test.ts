import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/padic.js";
import type { Row } from "../src/engine.ts";
import { setEngine } from "../src/engine.ts";
import * as fn from "../src/functions.ts";
import { fromNumber, hex, readResults, toNumber } from "./lib/fixtures.ts";
import type { ResultLine } from "./lib/fixtures.ts";

type Cell = number | string;
type Result = Cell | boolean | Row;
type Words = readonly bigint[];
const results =
  process.env.RICEMATH_PADIC_RESULTS ?? assert.fail("RICEMATH_PADIC_RESULTS is unset");
const wasm = process.env.RICEMATH_PADIC_WASM ?? assert.fail("RICEMATH_PADIC_WASM is unset");
const module = await load(await readFile(wasm));
setEngine(module);

const MAX = 9007199254740991n;
const cell = (n: bigint): Cell => (n > MAX || n < -MAX ? n.toString() : Number(n));
const num = (n: bigint): Cell => cell(BigInt.asUintN(64, n));
const signed = (n: bigint): Cell => cell(BigInt.asIntN(64, n));
const at = (a: Words, i: number): bigint => a[i] ?? 0n;
const small = (a: Words, i: number): number => toNumber(at(a, i));
const wide = (a: Words, i: number): Cell =>
  cell(BigInt.asIntN(128, at(a, i) | (at(a, i + 1) << 64n)));
const padic = (a: Words, i: number): Row => [
  [num(at(a, i)), small(a, i + 2), num(at(a, i + 1)), small(a, i + 3)],
];
const padics = (a: Words): Row =>
  Array.from({ length: a.length / 4 }, (_, i) => padic(a, 4 * i)[0] ?? []);
const col = (a: Words, from: number, map = signed): Row => a.slice(from).map((n) => [map(n)]);
const pu = (a: Words): Cell => num(at(a, 0));

/** Excel call per function name, from the argument words of the native replay. */
const bound: Record<string, (a: Words) => Result> = {
  new: (a) => fn.new(pu(a), small(a, 2), num(at(a, 1)), small(a, 3)),
  zero: (a) => fn.zero(pu(a), small(a, 1)),
  valuation: (a) => fn.valuation(pu(a), wide(a, 1)),
  rational_valuation: (a) => fn.rational_valuation(pu(a), wide(a, 1), wide(a, 3)),
  padic_abs: (a) => fn.padic_abs(pu(a), wide(a, 1), wide(a, 3)),
  factorial_valuation: (a) => fn.factorial_valuation(pu(a), num(at(a, 1))),
  binomial_valuation: (a) => fn.binomial_valuation(pu(a), num(at(a, 1)), num(at(a, 2))),
  factorial_unit: (a) => fn.factorial_unit(pu(a), num(at(a, 1)), small(a, 2)),
  factorial_padic: (a) => fn.factorial_padic(pu(a), num(at(a, 1)), small(a, 2)),
  binomial_padic: (a) => fn.binomial_padic(pu(a), num(at(a, 1)), num(at(a, 2)), small(a, 3)),
  nth_root_count: (a) => fn.nth_root_count(pu(a), num(at(a, 1))),
  pow: (a) => fn.pow(padic(a, 0), signed(at(a, 4))),
  from_integer: (a) => fn.from_integer(pu(a), wide(a, 1), small(a, 3)),
  from_rational: (a) => fn.from_rational(pu(a), wide(a, 1), wide(a, 3), small(a, 5)),
  from_digits: (a) => fn.from_digits(pu(a), small(a, 1), col(a, 2, num)),
  hensel_lift: (a) => fn.hensel_lift(pu(a), col(a, 3), num(at(a, 1)), small(a, 2)),
  hensel_lift_general: (a) =>
    fn.hensel_lift_general(pu(a), col(a, 4), num(at(a, 1)), small(a, 2), small(a, 3)),
  simple_roots: (a) => fn.simple_roots(pu(a), col(a, 2), small(a, 1)),
  roots_in_zp: (a) => fn.roots_in_zp(pu(a), col(a, 2), small(a, 1)),
  teichmuller: (a) => fn.teichmuller(pu(a), num(at(a, 1)), small(a, 2)),
};
type Any = (...x: unknown[]) => Result;
const group = (names: string[], args: (a: Words) => unknown[]): void => {
  for (const n of names) bound[n] = (a): Result => (fn[n as keyof typeof fn] as Any)(...args(a));
};
group(["add", "sub", "mul", "div", "hilbert_symbol", "unit_power"], (a) => [
  padic(a, 0),
  padic(a, 4),
]);
group(["neg", "inverse", "digits", "to_rational", "sqrt", "is_square"], (a) => [padic(a, 0)]);
group(["log", "exp", "principal_unit", "morita_gamma", "square_class"], (a) => [padic(a, 0)]);
group(["principal_root", "is_nth_power", "nth_root"], (a) => [padic(a, 0), num(at(a, 4))]);
group(["form_discriminant", "hasse_invariant", "is_isotropic"], (a) => [padics(a)]);
group(["mahler_coefficients", "mahler_values"], (a) => [padics(a)]);
group(["roots_mod_p", "newton_polygon", "root_valuations"], (a) => [pu(a), col(a, 1)]);
const f64 = (n: Cell | undefined): string => hex(fromNumber(Number(n)));
const u64 = (c: Cell | undefined): string => hex(BigInt(c ?? 0));
const PADIC = new Set(["add", "sub", "mul", "neg", "div", "inverse", "pow", "sqrt", "teichmuller"]);
["from_integer", "from_rational", "from_digits", "mahler_values", "hensel_lift"]
  .concat(["mahler_coefficients", "hensel_lift_general", "simple_roots", "roots_in_zp"])
  .forEach((n) => PADIC.add(n));
[
  "log",
  "exp",
  "principal_unit",
  "morita_gamma",
  "unit_power",
  "principal_root",
  "nth_root",
  "factorial_unit",
  "factorial_padic",
  "binomial_padic",
  "new",
  "zero",
].forEach((n) => PADIC.add(n));
const WIDE = new Set(["square_class", "form_discriminant"]);
const UNSIGNED = new Set(["factorial_valuation", "binomial_valuation", "nth_root_count"]);
const wideBits = (n: Cell): string => `${hex(BigInt(n))},${hex(BigInt(n) >> 64n)}`;
/** Value words of the native result for the Excel value of a function. */
function expected(name: string, value: Result): string {
  if (typeof value !== "object") {
    if (WIDE.has(name)) return wideBits(value as Cell);
    return UNSIGNED.has(name) ? u64(value as Cell) : f64(Number(value));
  }
  const out: string[] = [];
  for (const r of value) {
    const [a, b, c, d] = r;
    if (name === "to_rational" || name === "padic_abs") {
      for (const c of r) {
        const n = BigInt.asUintN(128, BigInt(c));
        out.push(hex(n), hex(n >> 64n));
      }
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

const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
const ids = [...source.matchAll(/@customfunction (\w+)/gu)].map((m) => m[1]);
function coverage(members: string[], tags = ids): void {
  for (const member of members.filter((n) => n !== "call")) {
    const name = member.replace(/[A-Z]/gu, (c) => `_${c.toLowerCase()}`);
    assert.equal(typeof Reflect.get(fn, name), "function", `missing custom function: ${member}`);
    assert.ok(name in bound, `missing replay binding: ${member}`);
    assert.equal(
      tags.filter((id) => id === name.toUpperCase()).length,
      1,
      `custom function ID: ${member}`,
    );
  }
}
await test("Given a missing custom function, when coverage runs, then it names the member", () => {
  assert.throws(() => {
    coverage(["missingMember"]);
  }, /missingMember/u);
  assert.throws(() => {
    coverage(["log"], []);
  }, /log/u);
});
await test("Given wrapper members, when checked, then each has a custom function", () => {
  coverage(Object.keys(module.f64));
});
await test("Given the results file, when replayed, then every R line has equal bits", () => {
  const lines = readResults(results);
  for (const line of lines) {
    const name =
      module.functionNames[line.number] ??
      assert.fail(`unknown function ${line.number.toString()}`);
    assert.ok(name in bound, `missing replay binding: ${name}`);
    assert.equal(run(name, line), (line.status & 255) === 0 ? line.out : "error", name);
  }
  console.log(`replayed ${lines.length.toString()} lines with equal bits`);
  assert.ok(lines.length > 0);
});
