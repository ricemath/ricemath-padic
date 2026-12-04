import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/padic.js";
import { setEngine } from "../src/engine.ts";
import type { Row } from "../src/engine.ts";
import * as fn from "../src/functions.ts";

const wasm = process.argv[2];
if (!wasm) throw new Error("Usage: node excel/examples/example.ts <module.wasm>");
setEngine(await load(await readFile(wasm)));

type Value = number | string | Row;
function cell(value: number | string): string {
  return typeof value === "number" ? String(Number(value.toPrecision(12))) : value;
}
function display(value: Value): string {
  return Array.isArray(value)
    ? value.map((row: (number | string)[]): string => row.map(cell).join(" | ")).join(" ; ")
    : cell(value);
}
function print(formula: string, evaluate: () => Value): void {
  try {
    console.log(`${formula} => ${display(evaluate())}`);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    console.log(`${formula} => ${error.message}`);
  }
}

console.log("Formula => Cells (12 significant digits; | across, ; down)");
print("=PADIC.FROM_RATIONAL(7,1,2,5)", (): Row => fn.from_rational(7, 1, 2, 5));
print("=PADIC.ADD({7,0,2,4},{7,0,3,4})", (): Row => fn.add([[7, 0, 2, 4]], [[7, 0, 3, 4]]));
print("=PADIC.SQRT({7,0,4,4})", (): Row => fn.sqrt([[7, 0, 4, 4]]));
print("=PADIC.VALUATION(5,3125)", (): number => fn.valuation(5, 3125));
print("=PADIC.MORITA_GAMMA({7,0,3,4})", (): Row => fn.morita_gamma([[7, 0, 3, 4]]));
print("=PADIC.VALUATION(4,1)", (): number => fn.valuation(4, 1));
print("=PADIC.NEW(7,0,1,4)", (): Row => fn.new_value(7, 0, 1, 4));
