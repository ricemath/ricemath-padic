// Every public function of src/ has a Blood twin in blood/padic/, a `// Not ported:` line there, or a
// name on the line `Not in this language:` of blood/README.md. A name in none of them fails the step.
import { readFileSync, readdirSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

export function missingNames(root) {
  const read = (path) => readFileSync(join(root, path), 'utf8');
  const rust = new Set();
  for (const file of readdirSync(join(root, 'src')).filter((name) => name.endsWith('.rs'))) {
    const code = read(`src/${file}`).split('#[cfg(test)]')[0];
    for (const [, name] of code.matchAll(/^\s*pub (?:const )?fn (\w+)/gm)) rust.add(name);
  }
  const blood = new Set();
  const page = read('blood/README.md');
  const line = (page.match(/^Not in this language:(.*)$/m) ?? [, ''])[1];
  const allowed = new Set(line.match(/\w+/g) ?? []);
  for (const file of readdirSync(join(root, 'blood/padic')).filter((name) => name.endsWith('.blood'))) {
    const text = read(`blood/padic/${file}`);
    if (!file.endsWith('_tests.blood')) {
      for (const [, name] of text.matchAll(/^pub fn (?:\w+\.)?(\w+)\(/gm)) blood.add(name);
    }
    for (const [, name] of text.matchAll(/^\/\/ Not ported: (\w+):/gm)) allowed.add(name);
  }
  return [...rust].filter((name) => !blood.has(name) && !allowed.has(name)).sort();
}

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const missing = missingNames(root);
  if (missing.length > 0) {
    console.error(`Blood: public functions of src/ with no Blood twin and no "Not in this language" entry: ${missing.join(', ')}`);
    process.exit(1);
  }
  console.log('Blood public names: pass');
}
