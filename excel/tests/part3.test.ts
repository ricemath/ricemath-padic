import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/padic.js";
import type { Result } from "../../wasm/js/padic.js";
import { setEngine, toRow } from "../src/engine.ts";
import * as fn from "../src/functions.ts";
const module = await load(
  await readFile(process.env.RICEMATH_PADIC_WASM ?? assert.fail("wasm unset")),
);
setEngine(module);
const cell = (n: bigint): number | string =>
  n > BigInt(Number.MAX_SAFE_INTEGER) || n < BigInt(Number.MIN_SAFE_INTEGER)
    ? n.toString()
    : Number(n);
function excel(v: Result): unknown {
  if (typeof v === "bigint") return cell(v);
  if (Array.isArray(v)) return [v.map((n) => cell(n as bigint))];
  if (typeof v === "object" && "p" in v) return toRow(v);
  return v;
}
// Given two valid inputs per member, when dispatched, then every returned bit matches the wrapper.
await test("Given part 3 inputs, when dispatched, then wrapper values match exactly", () => {
  for (const p of [2n, 5n]) {
    const x = module.f64.fromInteger(p, 1n + p * p, 6);
    const a = module.f64.fromInteger(p, 2n, 6);
    const e = module.f64.fromInteger(p, p * p, 6);
    const cases: [string, unknown[], unknown[]][] = [
      ["square_class", [x], [toRow(x)]],
      ...["form_discriminant", "hasse_invariant", "is_isotropic"].map(
        (n): [string, unknown[], unknown[]] => [n, [[x, a]], [[...toRow(x), ...toRow(a)]]],
      ),
      ...["log", "principal_unit", "morita_gamma"].map((n): [string, unknown[], unknown[]] => [
        n,
        [x],
        [toRow(x)],
      ]),
      ["exp", [e], [toRow(e)]],
      ["unit_power", [x, a], [toRow(x), toRow(a)]],
      ...["principal_root", "is_nth_power", "nth_root"].map((n): [string, unknown[], unknown[]] => [
        n,
        [x, 3n],
        [toRow(x), 3],
      ]),
      ["nth_root_count", [p, 3n], [Number(p), 3]],
      ["valuation", [p, -16n], [Number(p), -16]],
      ["rational_valuation", [p, -16n, 25n], [Number(p), -16, 25]],
      ["padic_abs", [p, -16n, 25n], [Number(p), -16, 25]],
      ["factorial_valuation", [p, 20n], [Number(p), 20]],
      ["binomial_valuation", [p, 20n, 3n], [Number(p), 20, 3]],
      ...["factorial_unit", "factorial_padic"].map((n): [string, unknown[], unknown[]] => [
        n,
        [p, 20n, 4],
        [Number(p), 20, 4],
      ]),
      ["binomial_padic", [p, 20n, 3n, 4], [Number(p), 20, 3, 4]],
    ];
    for (const [name, native, args] of cases) {
      const member = name.replace(/_([a-z])/gu, (_, c: string): string => c.toUpperCase());
      const dispatch = Reflect.get(fn, name) as (...a: unknown[]) => unknown;
      assert.equal(typeof dispatch, "function", `missing ${member}`);
      const wrapper = Reflect.get(module.f64, member) as (...a: unknown[]) => Result;
      assert.deepEqual(dispatch(...args), excel(wrapper(...native)), name);
    }
  }
});
await test("Given invalid module inputs, when dispatched, then Excel reports NUM", () => {
  for (const [name, args] of [
    ["square_class", [[[2, 0, 1, 1]]]],
    ["exp", [[[5, 0, 1, 4]]]],
    ["valuation", [4, 1]],
    ["factorial_unit", [5, 10, 0]],
  ] as const) {
    const dispatch = Reflect.get(fn, name) as (...a: unknown[]) => unknown;
    assert.throws(() => dispatch(...args), /#NUM!/u, name);
  }
});
await test("Given integer boundaries, when dispatched, then exact text and rejection are preserved", () => {
  const dispatch = Reflect.get(fn, "factorial_valuation") as (
    p: number,
    n: number | string,
  ) => unknown;
  const n = (1n << 64n) - 1n;
  assert.equal(dispatch(2, n.toString()), cell(module.f64.factorialValuation(2n, n)));
  for (const n of [NaN, Infinity, 1.5, -1, 2 ** 53, (1n << 64n).toString()])
    assert.throws(() => dispatch(2, n), /#NUM!/u);
});
