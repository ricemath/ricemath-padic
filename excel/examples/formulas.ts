import * as fn from "../src/functions.ts";
import type { Row } from "../src/engine.ts";

type Arg = number | string | Row;
type Value = number | string | boolean | Row;
type Handler = (...args: never[]) => Value;

function cell(value: number | string): string {
  return typeof value === "number" ? String(Number(value.toPrecision(12))) : value;
}
function display(value: Value): string {
  if (typeof value === "boolean") return value ? "TRUE" : "FALSE";
  return Array.isArray(value)
    ? value.map((row: (number | string)[]): string => row.map(cell).join(" | ")).join(" ; ")
    : cell(value);
}
function split(text: string, separator: string): string[] {
  const parts: string[] = [];
  let depth = 0;
  let start = 0;
  for (let i = 0; i < text.length; i++) {
    const c = text.charAt(i);
    if (c === "{") depth++;
    if (c === "}") depth--;
    if (c === separator && depth === 0) {
      parts.push(text.slice(start, i));
      start = i + 1;
    }
  }
  parts.push(text.slice(start));
  return parts;
}
function parseArg(text: string): Arg {
  const t = text.trim();
  if (t.startsWith("{") && t.endsWith("}")) {
    return split(t.slice(1, -1), ";").map((row: string): (number | string)[] =>
      row.split(",").map((c: string): number | string => {
        const v = c.trim();
        return v.startsWith('"') ? v.slice(1, -1) : Number(v);
      }),
    );
  }
  return t.startsWith('"') ? t.slice(1, -1) : Number(t);
}

/** Evaluate one formula such as `=PADIC.VALUATION(5,3125)` and return the cells as text. */
export function evaluate(formula: string): string {
  const match = /^=PADIC\.([A-Z_]+)\((.*)\)$/u.exec(formula);
  if (!match) throw new Error(`not a PADIC formula: ${formula}`);
  const name = (match[1] ?? "").toLowerCase();
  const handlers = fn as unknown as Record<string, Handler | undefined>;
  const handler = handlers[name];
  if (!handler) throw new Error(`unknown function: ${name}`);
  const args = split(match[2] ?? "", ",").map(parseArg);
  try {
    return display((handler as (...a: Arg[]) => Value)(...args));
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    return error.message;
  }
}
