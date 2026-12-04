import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import type { TestContext } from "node:test";
import { load, PadicError } from "../../wasm/js/padic.js";
import type { Padic } from "../../wasm/js/padic.js";
import { call, engine, setEngine, setErrorFactory, toRow } from "../src/engine.ts";
import { add, sub, neg, mul } from "../src/functions.ts";

await test("Given no engine, when read, then initialization fails", (): void => {
  assert.throws((): unknown => engine(), /engine.*initialized/u);
});
const wasm = process.env.RICEMATH_PADIC_WASM;
assert.ok(wasm, "RICEMATH_PADIC_WASM must name the wasm module");
const module = await load(await readFile(wasm));
setEngine(module);

await test("Given p-adic rows, when dispatched, then wrapper bits match", async (t: TestContext): Promise<void> => {
  const values = [
    module.f64.fromInteger(5n, 7n, 4),
    module.f64.fromInteger(5n, 0n, 4),
    module.f64.fromInteger(2n, -1n, 62),
  ];
  for (const a of values) {
    await t.test(`prime ${a.p.toString()}, unit ${a.unit.toString()}`, (): void => {
      const row = toRow(a);
      assert.deepEqual(neg(row), toRow(module.f64.neg(a)));
      for (const [dispatch, member] of [
        [add, (a: Padic, b: Padic): Padic => module.f64.add(a, b)],
        [sub, (a: Padic, b: Padic): Padic => module.f64.sub(a, b)],
        [mul, (a: Padic, b: Padic): Padic => module.f64.mul(a, b)],
      ] as const) {
        assert.deepEqual(dispatch(row, row), toRow(member(a, a)));
      }
    });
  }
});

await test("Given invalid input, when dispatched, then NUM names the input", (): void => {
  const a = toRow(module.f64.fromInteger(5n, 1n, 4));
  const b = toRow(module.f64.fromInteger(7n, 1n, 4));
  assert.throws((): unknown => add(a, b), /#NUM!.*b/u);
  for (const value of [NaN, Infinity, 1.5, Number.MAX_SAFE_INTEGER + 1]) {
    assert.throws((): unknown => neg([[5, value, 1, 4]]), /#NUM!.*x.val/u);
  }
  assert.throws((): unknown => neg([]), /#NUM!.*x/u);
  assert.throws((): unknown => neg([[5, 0, "1.5", 4]]), /#NUM!.*x.unit/u);
});

await test("Given error kinds, when called, then mapping and factory preserve details", (): void => {
  for (const [kind, code] of [
    ["invalid_input", "#NUM!"],
    ["no_value", "#NUM!"],
    ["panic", "#VALUE!"],
  ] as const) {
    assert.throws(
      (): unknown =>
        call((): never => {
          throw new PadicError(1, kind, "a", "reason");
        }),
      new RegExp(`${code}.*a.*reason`, "u"),
    );
  }
  const original = new Error("other exception");
  assert.throws(
    (): unknown =>
      call((): never => {
        throw original;
      }),
    (error: unknown): boolean => error === original,
  );
  setErrorFactory(
    (code: string, message: string): Error => new Error(`factory ${code} ${message}`),
  );
  assert.throws(
    (): unknown =>
      call((): never => {
        throw new PadicError(2, "no_value", "x", "overflow");
      }),
    /factory #NUM!.*x.*overflow/u,
  );
});

await test("Given a large integer, when returned, then decimal text keeps every bit", (): void => {
  const x: Padic = module.f64.fromInteger(2n, -1n, 62);
  assert.equal(toRow(x)[0]?.[2], x.unit.toString());
});
