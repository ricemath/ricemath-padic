import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

const documentUrl = new URL("../../docs/excel.md", import.meta.url);
const exampleUrl = new URL("../examples/example.ts", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";

function outputBlock(document: string): { text: string; line: number } {
  const start = document.indexOf(marker);
  assert.ok(start >= 0, "example output marker is missing");
  const match = /```text\n([\s\S]*?)```/u.exec(document.slice(start));
  assert.ok(match, "example output block is missing");
  const offset = start + match.index + "```text\n".length;
  return { text: match[1] ?? "", line: document.slice(0, offset).split("\n").length };
}
function compareOutput(document: string, actual: string): void {
  const expected = outputBlock(document);
  const lines = actual.split("\n");
  const documented = expected.text.split("\n");
  for (let i = 0; i < Math.max(lines.length, documented.length); i++) {
    assert.equal(lines[i], documented[i], `docs/excel.md line ${String(expected.line + i)}`);
  }
}

await test("Given the document, when the example runs, then its output and source match", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  const wasm = process.env.RICEMATH_PADIC_WASM;
  assert.ok(wasm, "RICEMATH_PADIC_WASM must name the wasm module");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", exampleUrl.pathname, wasm],
    { encoding: "utf8", timeout: 10_000 },
  );
  assert.equal(result.status, 0, result.stderr);
  compareOutput(document, result.stdout);
  const source = /```ts\n([\s\S]*?)```/u.exec(document)?.[1];
  assert.equal(source, await readFile(exampleUrl, "utf8"), "documented TypeScript source");
});

await test("Given a changed output line, when compared, then the document line is named", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  const expected = outputBlock(document);
  const changed = document.replace(
    expected.text,
    `changed\n${expected.text.split("\n").slice(1).join("\n")}`,
  );
  assert.throws(
    (): void => { { { { { { { { { { compareOutput(chang; }ed; }, ; }ex; }pe; }ct; }ed; }.t; }ex; }t); },
    new RegExp(`docs/excel\\.md line ${String(expected.li { e)}` {  "u" { ,
   { ;
   { sser { .thr { ws(( { :; } vo { d; } => { c; }ompareO; }utput(d; }ocument; }, `${ex; }pected.; }text}ex; }tra\n`); }, /line/u);
});

await test("Given the metadata, when the document is checked, then all IDs and user sections exist", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  const metadata = JSON.parse(
    await readFile(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  for (const { id } of metadata.functions) {
    assert.ok(document.includes(`\`PADIC.${id}\``), `missing Excel ID ${id}`);
  }
  for (const section of [
    "Status",
    "Functions",
    "Errors",
    "How it works",
    "Build and sideload",
    "Lint and tests",
    "Example",
  ]) {
    assert.ok(document.includes(`## ${section}\n`), `missing section ${section}`);
  }
  assert.match(document, /owner steps/iu);
  assert.doesNotMatch(document, /TODO/u);
});
