import { readFileSync } from "node:fs";

/** One `R` line of the results file: f64 words as bigint bit patterns. */
export type ResultLine = Readonly<{
  kind: string;
  number: number;
  args: readonly bigint[];
  out: string;
  status: number;
}>;

const view = new DataView(new ArrayBuffer(8));
export const toNumber = (bits: bigint): number => (view.setBigUint64(0, bits), view.getFloat64(0));
export const fromNumber = (x: number): bigint => (view.setFloat64(0, x), view.getBigUint64(0));
export const hex = (bits: bigint): string =>
  BigInt.asUintN(64, bits).toString(16).padStart(16, "0");
/** A `-` field is none; it is never parsed as hex. */
const words = (f = "-"): bigint[] => (f === "-" ? [] : f.split(",").map((h) => BigInt(`0x${h}`)));
/** Tab fields of a file; empty and `#` lines are skipped. */
export function dataLines(path: string): string[][] {
  const lines = readFileSync(path, "utf8").split("\n");
  return lines.filter((l) => l !== "" && !l.startsWith("#")).map((l) => l.split("\t"));
}
/** Read the `R` lines; only f64 bit patterns are kept. */
export function readResults(path: string): ResultLine[] {
  return dataLines(path)
    .filter((f) => f[0] === "R")
    .map((f) => ({
      kind: f[1] ?? "",
      number: Number(f[2]),
      args: words(f[4]),
      out: f[5] ?? "-",
      status: Number(f[6]),
    }));
}
