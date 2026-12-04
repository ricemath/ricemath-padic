import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
const root = path.resolve(import.meta.dirname, "../..");
function sandbox(): string {
  const dir = mkdtempSync(path.join(tmpdir(), "padic-addin-"));
  cpSync(path.join(root, "excel"), path.join(dir, "excel"), { recursive: true });
  return dir;
}
function run(dir: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, [path.join(dir, "excel/tools/addin.mjs"), ...args], {
    cwd: dir,
    encoding: "utf8",
  });
}
function edit(dir: string, file: string, before: string, after: string): void {
  const target = path.join(dir, "excel", file);
  writeFileSync(target, readFileSync(target, "utf8").replace(before, after));
}
await test("Given metadata, when checked, then every documented function is present", () => {
  const check = run(root, "functions-json", "--check");
  assert.equal(check.status, 0, String(check.stderr));
  const metadata = JSON.parse(
    readFileSync(path.join(root, "excel/generated/functions.json"), "utf8"),
  ) as {
    functions: { id: string }[];
  };
  const source = readFileSync(path.join(root, "excel/src/functions.ts"), "utf8");
  const ids = [...source.matchAll(/@customfunction (\w+)/gu)].map((m) => m[1]);
  assert.deepEqual(metadata.functions.map((f) => f.id).sort(), ids.sort());
});
await test("Given changed param text, when checked, then the function and differing line are reported", () => {
  const dir = sandbox();
  edit(dir, "src/functions.ts", "@param a Dimensionless", "@param a Changed dimensionless");
  const check = run(dir, "functions-json", "--check");
  assert.notEqual(check.status, 0);
  assert.match(String(check.stderr), /ADD.*line/iu);
});
await test("Given missing documentation, when generated, then the function is named", () => {
  for (const before of [
    "Sum known to the smaller absolute precision.",
    "@param a Dimensionless p-adic row [p, val, unit, prec]; prime p, |val| <= 2^30, p^prec <= 2^62.",
  ]) {
    const dir = sandbox();
    edit(dir, "src/functions.ts", before, before.startsWith("@param") ? "@param a" : "");
    const check = run(dir, "functions-json");
    assert.notEqual(check.status, 0);
    assert.match(String(check.stderr), /ADD/u);
  }
});
await test("Given a manifest, when checked, then wrong namespace and missing resources fail", () => {
  assert.equal(run(root, "check-manifest").status, 0);
  for (const [before, after] of [
    ['DefaultValue="PADIC"', 'DefaultValue="WRONG"'],
    ["functions.html", "missing.html"],
    ["</OfficeApp>", "</Broken>"],
  ]) {
    assert.ok(before && after);
    const dir = sandbox();
    edit(dir, "manifest.xml", before, after);
    assert.notEqual(run(dir, "check-manifest").status, 0);
  }
});
await test("Given registration, when inspected, then its map has exactly the metadata ids", () => {
  const source = readFileSync(path.join(root, "excel/src/register.ts"), "utf8");
  const ids = [...source.matchAll(/^  (\w+): fn\./gmu)].map((m) => m[1]).sort();
  const metadata = JSON.parse(
    readFileSync(path.join(root, "excel/generated/functions.json"), "utf8"),
  ) as { functions: { id: string }[] };
  assert.deepEqual(ids, metadata.functions.map((f) => f.id).sort());
});
