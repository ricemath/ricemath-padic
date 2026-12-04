import { PadicError } from "../../wasm/js/padic.js";
import type { Module, Padic } from "../../wasm/js/padic.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
export type Row = (number | string)[][];
type ErrorFactory = (code: ExcelErrorCode, message: string) => unknown;
let current: Module | undefined;
let errorFactory: ErrorFactory = (code, message): Error => new Error(`${code}: ${message}`);

export function setEngine(value: Module): void {
  current = value;
}
export function engine(): Module {
  if (!current) throw new Error("Excel engine is not initialized");
  return current;
}
export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof PadicError)) throw error;
    const code = error.code === "invalid_input" || error.code === "no_value" ? "#NUM!" : "#VALUE!";
    throw errorFactory(code, `${error.input}: ${error.reason}`);
  }
}
function invalid(input: string): never {
  throw new PadicError(1, "invalid_input", input, "expected an exact integer in range");
}
function integer(
  value: number | string | undefined,
  input: string,
  min: bigint,
  max: bigint,
): bigint {
  if (value === undefined) return invalid(input);
  if (
    typeof value === "number"
      ? !Number.isSafeInteger(value)
      : typeof value !== "string" || !/^-?\d+$/u.test(value)
  )
    return invalid(input);
  const result = BigInt(value);
  if (result < min || result > max) return invalid(input);
  return result;
}
/** Read a one-row normal form in field order p, val, unit, prec. */
export function fromRow(value: Row, input: string): Padic {
  const row = value[0];
  if (value.length !== 1 || row?.length !== 4) return invalid(input);
  const p = integer(row[0], `${input}.p`, 2n, (1n << 64n) - 1n);
  const val = Number(integer(row[1], `${input}.val`, -(1n << 30n), 1n << 30n));
  const unit = integer(row[2], `${input}.unit`, 0n, (1n << 62n) - 1n);
  const prec = Number(integer(row[3], `${input}.prec`, 0n, 62n));
  return engine().f64.call("new", [p, val, unit, prec]) as Padic;
}
/** Return p, val, unit, prec; integers beyond the safe double range use decimal text. */
export function toRow(value: Padic): Row {
  const cell = (n: bigint): number | string =>
    n > BigInt(Number.MAX_SAFE_INTEGER) ? n.toString() : Number(n);
  return [[cell(value.p), value.val, cell(value.unit), value.prec]];
}
