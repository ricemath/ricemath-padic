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
/** A `-` field is none; it is never parsed as hex. */
export function words(field: string): bigint[] {
  return field === "-" ? [] : field.split(",").map((h): bigint => BigInt(`0x${h}`));
}
export function toNumber(bits: bigint): number {
  view.setBigUint64(0, bits);
  return view.getFloat64(0);
}
export function fromNumber(value: number): bigint {
  view.setFloat64(0, value);
  return view.getBigUint64(0);
}
export function hex(bits: bigint): string {
  return BigInt.asUintN(64, bits).toString(16).padStart(16, "0");
}
function dataLines(path: string): string[][] {
  return readFileSync(path, "utf8")
    .split("\n")
    .filter((line): boolean => line !== "" && !line.startsWith("#"))
    .map((line): string[] => line.split("\t"));
}
/** Read the `R` lines; only f64 bit patterns are kept. */
export function readResults(path: string): ResultLine[] {
  return dataLines(path)
    .filter((f): boolean => f[0] === "R")
    .map(
      (f): ResultLine => ({
        kind: f[1] ?? "",
        number: Number(f[2]),
        args: words(f[4] ?? "-"),
        out: f[5] ?? "-",
        status: Number(f[6]),
      }),
    );
}
/** Fixture rows without the header line. */
export function readFixtureRows(path: string): string[][] {
  return dataLines(path).filter((f, i): boolean => !(i === 0 && f[0] === "function"));
}
