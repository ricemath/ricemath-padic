// Checks wasm/js/padic.d.ts against padic.js and package.json.
import { readFileSync } from 'node:fs';

const dir = new URL('../js/', import.meta.url);
const js = readFileSync(new URL('padic.js', dir), 'utf8');
const dts = readFileSync(new URL('padic.d.ts', dir), 'utf8');
const problems = [];
const check = (ok, text) => { if (!ok) problems.push(text); };

check(!/export\s*\{/.test(js) && !/export\s+default/.test(js), 'padic.js uses export { or export default');
const declared = [...js.matchAll(/^export\s+(?:async\s+)?(?:const|function|class)\s+(\w+)/gm)].map(r => r[1]);
const actual = Object.keys(await import(new URL('padic.js', dir).href)).sort();
check(JSON.stringify([...declared].sort()) === JSON.stringify(actual), `value exports ${declared} differ from ${actual}`);
const typed = [...dts.matchAll(/^export declare (?:const|function|class) (\w+)/gm)].map(r => r[1]).sort();
for (const n of actual) check(typed.includes(n), `${n} has no declaration in padic.d.ts`);
for (const n of typed) check(actual.includes(n), `${n} is declared in padic.d.ts but not exported`);

// Functions: the names of the interface equal the members of f64.
const body = dts.match(/export interface Functions \{([\s\S]*?)\n\}/);
check(Boolean(body), 'no interface Functions in padic.d.ts');
const names = [...(body?.[1] ?? '').matchAll(/^\s+(\w+)\(/gm)].map(r => r[1]).sort();
const wasm = process.argv[2];
if (wasm) {
  const { load } = await import(new URL('padic.js', dir).href);
  const m = await load(readFileSync(wasm));
  const members = Object.keys(m.f64).sort();
  check(JSON.stringify(names) === JSON.stringify(members), `Functions ${names.length} names differ from f64 members ${members.length}: ${
    [...names.filter(n => !members.includes(n)), ...members.filter(n => !names.includes(n))]}`);
}

const pkg = JSON.parse(readFileSync(new URL('package.json', dir), 'utf8'));
// The npm package @ricemath/padic is published by .github/workflows/npm.yml; it is not private.
check(!('private' in pkg), 'package.json is private');
for (const k of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
  check(!(k in pkg) || Object.keys(pkg[k]).length === 0, `package.json has ${k}`);
}
if (problems.length) {
  console.error(problems.join('\n'));
  process.exit(1);
}
console.log(`types check: ${actual.length} value exports and ${names.length} functions agree with padic.d.ts`);
