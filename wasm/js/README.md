# @ricemath/padic

Exact p-adic arithmetic for JavaScript. The package holds the ricemath-padic WebAssembly module
(`padic.wasm`) and a small wrapper (`padic.js`, types in `padic.d.ts`). The wrapper computes nothing;
every result comes from the module. Node 22 or later, or a browser with WebAssembly and BigInt.

```sh
npm install @ricemath/padic
```

```js
import { load, PadicError } from '@ricemath/padic';

const { f64 } = await load(); // no argument: loads the packaged padic.wasm
const x = f64.fromInteger(7n, 10n, 4);
console.log(f64.toRational(f64.add(x, x)));
try {
  f64.fromInteger(4n, 1n, 4); // 4 is not a prime
} catch (e) {
  if (e instanceof PadicError) console.log(e.code, e.reason);
  else throw e;
}
```

`load(bytes)` still takes module bytes or a compiled `WebAssembly.Module` that you supply.

Full reference: [docs/wasm.md](https://github.com/ricemath/ricemath-padic-rust/blob/main/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` in this package.
