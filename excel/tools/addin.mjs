import {
  readFileSync,
  writeFileSync,
  readdirSync,
  mkdirSync,
  copyFileSync,
  existsSync,
} from "node:fs";
import { spawnSync } from "node:child_process";
import path from "node:path";
const root = path.resolve(import.meta.dirname, "../..");
const read = (file) => readFileSync(path.join(root, file), "utf8");
const fail = (message) => {
  throw new Error(message);
};
const shape = (type) => ({
  type: type === "boolean" ? "boolean" : type === "number" ? "number" : "any",
  dimensionality: type === "Row" ? "matrix" : "scalar",
});
function metadata() {
  const functions = [];
  for (const file of readdirSync(path.join(root, "excel/src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const source = read(`excel/src/${file}`);
    for (const match of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\(([^)]*)\): (\w+)/gu,
    )) {
      const lines = match[1].split("\n").map((s) => s.replace(/^\s*\* ?/u, "").trim());
      const id = lines.find((s) => s.startsWith("@customfunction "))?.split(/\s+/u)[1];
      if (!id) continue;
      const description = lines
        .slice(
          0,
          lines.findIndex((s) => s.startsWith("@")),
        )
        .join(" ")
        .trim();
      if (!description) fail(`${id}: missing description`);
      const parameters = match[3]
        .split(",")
        .filter((s) => s.trim())
        .map((s) => {
          const [name, type] = s.trim().split(/:\s*/u);
          const description = lines
            .find((s) => s.startsWith(`@param ${name} `))
            ?.slice(name.length + 8)
            .trim();
          if (!description) fail(`${id}: @param ${name} missing text`);
          return { name, description, ...shape(type) };
        });
      if (functions.some((f) => f.id === id)) fail(`${id}: duplicate id`);
      functions.push({ id, name: id, description, parameters, result: shape(match[4]) });
    }
  }
  if (!functions.length) fail("No custom functions found");
  return { functions };
}
function functionsJson(check) {
  const value = metadata();
  const expected = `${JSON.stringify(value, null, 2)}\n`;
  const file = "excel/generated/functions.json";
  if (!check) {
    mkdirSync(path.join(root, "excel/generated"), { recursive: true });
    writeFileSync(path.join(root, file), expected);
    return;
  }
  const actual = read(file).split("\n");
  const lines = expected.split("\n");
  const index = lines.findIndex((line, i) => line !== actual[i]);
  if (index >= 0 || actual.length !== lines.length) {
    const line = index < 0 ? lines.length : index;
    const id =
      [
        ...expected
          .slice(0, lines.slice(0, line + 1).join("\n").length)
          .matchAll(/"id": "([^"]+)"/gu),
      ].at(-1)?.[1] ?? "metadata";
    fail(`${id}: functions.json differs at line ${line + 1}`);
  }
}
// Parse the manifest's XML subset without executing entities or accepting DTDs.
function xml(text) {
  const stack = [];
  let roots = 0;
  const clean = text.replace(/<!--[\s\S]*?-->/gu, "").replace(/<\?xml[^?]*\?>/gu, "");
  for (const token of clean.match(/<[^>]*>|[^<]+/gu) ?? []) {
    if (!token.startsWith("<")) {
      if (!stack.length && token.trim()) fail("XML text outside root");
      if (/&(?!amp;|lt;|gt;|quot;|apos;|#\d+;|#x[\da-f]+;)/iu.test(token)) fail("XML entity");
      continue;
    }
    const tag = /^<(\/?)([\w:.-]+)((?:\s+[\w:.-]+\s*=\s*"[^"<>]*")*)\s*(\/?)>$/u.exec(token);
    if (!tag) fail("Malformed XML tag");
    const attrs = [...tag[3].matchAll(/([\w:.-]+)\s*=/gu)].map((m) => m[1]);
    if (new Set(attrs).size !== attrs.length) fail("Duplicate XML attribute");
    if (/&(?!amp;|lt;|gt;|quot;|apos;|#\d+;|#x[\da-f]+;)/iu.test(tag[3])) fail("XML entity");
    if (tag[1]) {
      if (tag[3].trim() || tag[4] || stack.pop() !== tag[2]) fail("Mismatched XML tag");
    } else {
      if (!stack.length) roots++;
      if (!tag[4]) stack.push(tag[2]);
    }
  }
  if (stack.length || roots !== 1) fail("Malformed XML document");
}
const resources = new Map([
  ["/excel/src/functions.html", "excel/src/functions.html"],
  ["/excel/generated/functions.json", "excel/generated/functions.json"],
  ["/excel/src/register.js", "excel/src/register.ts"],
]);
function checkManifest() {
  const text = read("excel/manifest.xml");
  xml(text);
  if (!/<Id>[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}<\/Id>/iu.test(text))
    fail("Manifest Id must be a GUID");
  if (!text.includes(`<Version>${JSON.parse(read("excel/package.json")).version}.0</Version>`))
    fail("Manifest Version mismatch");
  if (!/<bt:String\s+id="Functions.Namespace"\s+DefaultValue="PADIC"\s*\/>/u.test(text))
    fail("Manifest namespace must be PADIC");
  const urls = [...text.matchAll(/(?:DefaultValue|SourceLocation)="(https:[^"]+)"/gu)];
  for (const [, raw] of urls) {
    const url = new URL(raw);
    const file = resources.get(url.pathname);
    if (url.origin !== "https://localhost:3000" || !file || !existsSync(path.join(root, file)))
      fail(`Missing manifest resource: ${raw}`);
  }
  if (!urls.length) fail("Manifest has no resources");
}
function build(destination) {
  checkManifest();
  functionsJson(true);
  const out = path.resolve(destination);
  const result = spawnSync(
    "tsc",
    ["-p", path.join(root, "excel/tsconfig.json"), "--rootDir", root, "--outDir", out],
    { stdio: "inherit" },
  );
  if (result.error) throw result.error;
  if (result.status !== 0) fail("TypeScript build failed");
  const files = [
    "wasm/js/padic.js",
    "wasm/js/package.json",
    "excel/package.json",
    "excel/manifest.xml",
    "excel/src/functions.html",
    "excel/generated/functions.json",
  ];
  for (const file of files) {
    const dest = path.join(out, file);
    mkdirSync(path.dirname(dest), { recursive: true });
    copyFileSync(path.join(root, file), dest);
  }
  const wasm = path.join(root, "target/wasm/padic.wasm");
  if (existsSync(wasm)) copyFileSync(wasm, path.join(out, "excel/src/padic.wasm"));
  else console.log("SKIPPED: padic.wasm is not built");
}
try {
  const [command, option] = process.argv.slice(2);
  if (command === "functions-json" && (!option || option === "--check"))
    functionsJson(option === "--check");
  else if (command === "check-manifest" && !option) checkManifest();
  else if (command === "build" && option) build(option);
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
