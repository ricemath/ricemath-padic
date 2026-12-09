# @ricemath/padic

This package calculates exact p-adic numbers: arithmetic, conversion, digits, roots, Hensel lifting, valuations and quadratic forms.
Every number comes from the packaged `padic.wasm` file. The JavaScript wrapper (`padic.js`) calculates nothing.

## Install

```sh
npm install @ricemath/padic
```

Use Node 22 or later. The package is an ES module only. It has no dependencies.

## Example (Node)

```js
import { load, PadicError } from '@ricemath/padic';

const { f64 } = await load(); // no argument: loads the packaged padic.wasm
const show = value => JSON.stringify(value, (_, v) => typeof v === 'bigint' ? v.toString() : v);
const x = f64.fromRational(7n, 1n, 3n, 5);
console.log(show(x)); // {"p":"7","unit":"11205","val":0,"prec":5}
console.log(show(f64.digits(x))); // ["5","4","4","4","4"]
console.log(f64.valuation(7n, 16807n)); // 5
try {
  f64.fromInteger(4n, 1n, 4); // 4 is not a prime
} catch (e) {
  if (!(e instanceof PadicError)) throw e;
  console.log(e.status, e.code, e.reason); // 257 invalid_input must be a prime
}
```

## Example (browser)

`load()` with no argument looks for `padic.wasm` next to `padic.js` and fetches it.
A bundler can move the file. In that case, fetch the file yourself and pass the bytes, or pass a compiled `WebAssembly.Module`.

```js
import { load } from '@ricemath/padic';

const bytes = await (await fetch(new URL('./padic.wasm', import.meta.url))).arrayBuffer();
const { f64 } = await load(bytes); // or: await load(await WebAssembly.compile(bytes))
```

## Functions

Call each function on the `f64` object that `load()` returns. The file `padic.d.ts` has the types.

| Function | What it does |
|---|---|
| `add`, `sub`, `mul`, `div`, `neg`, `inverse` | Field arithmetic on p-adic numbers. |
| `pow`, `sqrt`, `isSquare` | Integer power, square root and square test. |
| `log`, `exp`, `moritaGamma` | The p-adic logarithm, exponential and Morita gamma function. |
| `fromInteger`, `fromRational`, `fromDigits`, `teichmuller` | Make a p-adic number. |
| `toRational`, `digits` | Convert a p-adic number to a rational pair or to its digits. |
| `valuation`, `rationalValuation`, `padicAbs` | Valuation and absolute value of an integer or rational. |
| `factorialValuation`, `binomialValuation` | Valuation of n! and of a binomial coefficient. |
| `factorialUnit`, `factorialPadic`, `binomialPadic` | Factorial and binomial coefficient as p-adic numbers. |
| `rootsModP`, `henselLift`, `henselLiftGeneral`, `simpleRoots` | Roots modulo p and Hensel lifting of polynomial roots. |
| `newtonPolygon`, `rootValuations`, `rootsInZp` | Newton polygon, root valuations and roots in Z_p. |
| `mahlerCoefficients`, `mahlerValues` | Mahler expansion and its inverse. |
| `principalUnit`, `unitPower`, `principalRoot` | Principal units, unit powers and principal roots. |
| `nthRootCount`, `isNthPower`, `nthRoot` | N-th roots. |
| `hilbertSymbol`, `squareClass`, `formDiscriminant`, `hasseInvariant`, `isIsotropic` | Hilbert symbol and quadratic forms. |
| `call(name, args)` | Call a module function by its snake_case name. |
| `new`, `zero` | Reserved. They throw status 100. Use `fromInteger` or `fromRational`. |

## Errors

A failed call throws `PadicError`. It has `status` (the full C status), `code` (for example `invalid_input`), `input` (the name of the bad argument) and `reason`.
The `STATUS` object lists the kinds: `OK`, `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR` and `BAD_CALL` (100).
An unknown function name or a malformed argument throws `bad_call`.
A panic in the module traps as a `WebAssembly.RuntimeError`. It is not a `PadicError`.

## Numbers and accuracy

Integers (primes, numerators, denominators, unit parts) are `bigint`. Valuations, precisions, degrees and multiplicities are `number`.
A p-adic result is `{ p, unit, val, prec }`. The number is p^val times unit, known modulo p^prec.
The value limit is p^prec at most 2^62, and valuations stay within plus or minus 2^30.
Results are exact integers. The wrapper does not use floating point. Do not round values with `Math.fround`.
Use one module instance for each thread.

## Documentation

Full reference: https://github.com/ricemath/ricemath-padic/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` in this package.
