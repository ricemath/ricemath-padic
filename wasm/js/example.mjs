import { readFile } from 'node:fs/promises';
import { load, PadicError } from './padic.js';

const { f64 } = await load(await readFile(process.argv[2]));
const show = value => JSON.stringify(value, (_, v) => typeof v === 'bigint' ? v.toString() : v);
const x = f64.fromRational(7n, 1n, 3n, 5);
console.log(`fromRational ${show(x)}`);
console.log(`add ${show(f64.add(x, x))}`);
console.log(`digits ${show(f64.digits(x))}`);
console.log(`henselLift ${show(f64.henselLift(7n, 3n, 4, [-2n, 0n, 1n]))}`);
console.log(`valuation ${f64.valuation(7n, 16807n)}`);
try {
  f64.fromInteger(4n, 1n, 4);
} catch (error) {
  if (!(error instanceof PadicError)) throw error;
  console.log(`error status=${error.status} code=${error.code} input=${error.input} reason=${error.reason}`);
}
