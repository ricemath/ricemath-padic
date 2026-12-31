# WebAssembly module and JavaScript wrapper

## Status

| Part | State |
|---|---|
| 1: module ABI and 21 arithmetic, conversion, expansion and Hensel calls | done |
| 2: roots, logexp, valuation and gamma (25 calls) | done |
| 3: JavaScript wrapper and declarations | done |
| 4: gate types/fixture replay | done |
| 5: user documentation/calculator example | done |

## Install from npm

```sh
npm install @ricemath/padic
```

Use Node 22 or later. The package is an ES module. It holds the module `padic.wasm`, so `await load()` is enough.
The npm page is https://www.npmjs.com/package/@ricemath/padic and its text is `wasm/js/README.md`.
If the registry does not have this version, build it from the source using the next section.

## Build

The owner installs the target once with `rustup target add wasm32-unknown-unknown`.
From the repository root, build the module without network access:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-padic-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_padic_wasm.wasm`.

## Use from Node

Use Node 22 or later. The wrapper accepts module bytes; read the file before calling `load`.
For example, run this from the repository root with `node --input-type=module`:

```js
import { readFile } from 'node:fs/promises';
import { load } from './wasm/js/padic.js';
const m = await load(await readFile('target/wasm32-unknown-unknown/release/ricemath_padic_wasm.wasm'));
const x = m.f64.fromInteger(7n, 10n, 4);
console.log(m.f64.toRational(m.f64.add(x, x)));
```

`load()` with no argument loads `padic.wasm` next to `padic.js` (Node: `node:fs`; browser:
`fetch`). `wasm/build-npm.sh` builds the module and copies it there, with the licence files; these
copies are git-ignored. The npm package `@ricemath/padic` (`npm install @ricemath/padic`) ships them,
so `await load()` is enough there; see `wasm/js/README.md`. The workflow `.github/workflows/npm.yml`
publishes the package on a tag `npm-v*` with npm trusted publishing (no token secret).
`node --test wasm/tests/package.mjs` packs the package, installs the tarball and checks `load()`.

Use `bigint` for integer arguments and `number` for precision and valuation fields.
Catch `PadicError` to read `status`, `code`, `input` and `reason`; the example below prints each.

## Rules

- Use one module instance per thread. Each instance owns its argument, result and error buffers.
  The wrapper copies results before another call can replace them.
- The WebAssembly import list is empty (`[]`); no host functions are required.
- The interface is `f64`, with exact integer bit slots and `bigint` values. Converting values to
  `f32` (for example with `Math.fround`) rounds them and can lose information. Do not round the
  packed ABI slots or convert integer results through floating point.
- The core value limit is `p^prec <= 2^62`, with valuations bounded by `+-2^30`.
  An argument buffer is limited to 16,777,216 f64 slots; longer lists give `bad_call`.
  Each member retains the core's input and precision rules.
- A Wasm panic traps as a `WebAssembly.RuntimeError`; it does not return a `PadicError`.
- The JavaScript package is `@ricemath/padic` on npm. See "Install from npm".

## Example

Run the checked example from the repository root after the build:

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_padic_wasm.wasm
```

It calls conversion, arithmetic, expansion, Hensel and valuation members, then prints an invalid
prime error. Integer fields appear as decimal strings so JSON preserves their exact values.
The gate runs this example and compares its output with the following block.

<!-- expected output of wasm/js/example.mjs -->
```text
fromRational {"p":"7","unit":"11205","val":0,"prec":5}
add {"p":"7","unit":"5603","val":0,"prec":5}
digits ["5","4","4","4","4"]
henselLift {"p":"7","unit":"2166","val":0,"prec":4}
valuation 5
error status=257 code=invalid_input input=p reason=must be a prime
```

## Module ABI

Build: `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-padic-wasm`. Artifact: `target/wasm32-unknown-unknown/release/ricemath_padic_wasm.wasm`; imports: `[]`. Exports include linear `memory`; addresses are u32 byte offsets. All functions below have prefix `rm_padic_wasm_`.

| Export | Arguments | Result |
|---|---|---|
| `args` | count: u32 | zeroed f64 arguments address; zero above 16777216 slots |
| `call` | function: u32 | i32 status: 0 success, C error code, or 100 (`bad_call`) |
| `result_ptr`, `result_len`, `error_ptr` | none | result address, f64 slot count, C detail address |
| `function_count`, `function_name` | none / function: u32 | 48 / static NUL-terminated name address (zero if unknown) |
| `status_name`, `version` | status: i32 / none | static NUL-terminated status kind / version address |

Call order: allocate arguments, refresh memory views, write slots, call, refresh views, read status/results/detail. Copy results before another `args` or `call`; both invalidate results. Lists and detail are thread-local. Malformed counts/scalars, reserved or unknown numbers, and lists above 16777216 slots give 100 and no results; all errors clear results. Core codes are `kind + 256 * (C argument position + 1)`; see [C detail layout and fields](c-api.md). Panics are contained on native hosts; wasm uses the target's panic strategy. Arithmetic delegates to the Rust core. Slot types: `U` = u64 bits via `f64::from_bits`; `I` = i64 bits; `J` = i128 bits, low u64 then high u64, two's complement. The wrapper will expose bit slots as BigInt. Small u32/i32 integers use integral numeric f64 values in range. `V` = `[p: U, unit: U, val: i32, prec: u32]`; rational = `[numerator: J, denominator: J]`. Vertex = `[degree: u32, valuation: u32]`; root valuation = `[numerator: I, denominator: U, multiplicity: u32]`. Lists are consecutive records, with no result count prefix. Input slices take remaining slots; no implemented call takes two slices. Polynomial coefficients ascend by degree; digits are lowest first. Numbers follow C export order, including the 14 appended exports. Only constructors 15 and 16 remain reserved.

| Number | Name | Argument slots | Result slots |
|---|---|---|---|
| 0, 1, 2, 3 | `add`, `sub`, `mul`, `div` | a: V, b: V | V |
| 4, 5 | `neg`, `inverse` | x: V | V |
| 10 | `pow` | x: V, e: I | V |
| 13, 14 | `from_integer`, `from_rational` | p: U, n/num: J, [den: J for 14], prec: u32 | V |
| 22, 24 | `digits`, `to_rational` | x: V | U[] / (J, J) |
| 23 | `from_digits` | p: U, val: i32, digits: U[] | V |
| 25 | `roots_mod_p` | p: U, coeffs: I[] | U[] |
| 26, 30 | `hensel_lift`, `hensel_lift_general` | p: U, a0: U, [k: u32 for 30], prec: u32, coeffs: I[] | V |
| 27, 33 | `simple_roots`, `roots_in_zp` | p: U, prec: u32, coeffs: I[] | V[] |
| 28, 29 | `mahler_coefficients`, `mahler_values` | values / coeffs: V[] | V[] |
| 31, 32 | `newton_polygon`, `root_valuations` | p: U, coeffs: I[] | vertex[] / root valuation[] |
| 6, 7, 8, 9, 37 | `log`, `exp`, `morita_gamma`, `sqrt`, `principal_unit` | x: V | V |
| 11 | `is_square` | x: V | boolean (0 or 1) |
| 12 | `teichmuller` | p: U, a: U, prec: u32 | V |
| 17 | `valuation` | p: U, n: J | u32 |
| 18 | `rational_valuation` | p: U, num: J, den: J | i32 |
| 19, 20 | `factorial_valuation`, `binomial_valuation` | p: U, n: U, [k: U for 20] | U |
| 21 | `padic_abs` | p: U, num: J, den: J | unsigned (J, J) |
| 34, 35, 36 | `factorial_unit`, `factorial_padic`, `binomial_padic` | p: U, n: U, [k: U for 36], prec: u32 | V |
| 38 | `unit_power` | x: V, a: V | V |
| 39, 41, 42 | `principal_root`, `is_nth_power`, `nth_root` | x: V, n: U | V / boolean / V |
| 40 | `nth_root_count` | p: U, n: U | U |
| 43 | `hilbert_symbol` | a: V, b: V | i32 (-1 or 1) |
| 44 | `square_class` | x: V | J |
| 45, 46, 47 | `form_discriminant`, `hasse_invariant`, `is_isotropic` | diag: V[] (1 to 8 values) | J / i32 symbol / boolean |
| 15, 16 | `new`, `zero` | reserved | status 100 |

Booleans and signed symbols use numeric f64 slots. Absolute-value fractions use two unsigned 128-bit bit patterns.

## JavaScript wrapper

`wasm/js/padic.js` is an ES module for Node 22 and browsers, with no imports, dependencies or I/O.
Its exports are frozen `STATUS` (the C kinds `OK`, `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`,
`PANIC`, `UNKNOWN_ERROR`, plus `BAD_CALL: 100`), `PadicError`, and async `load(source)`.
Pass an `ArrayBuffer`, a typed-array view (only its byte range is used), or a compiled
`WebAssembly.Module`. The returned object has exactly `version`, `exports` (raw Wasm exports),
`functionNames` (a frozen array in module order), and `f64` (the frozen named interface).
No URL or filename is accepted; the caller supplies bytes.

All 64-bit and 128-bit integers use `bigint`; valuations, precisions, degrees and multiplicities
use `number`. Integers are written as bits, without floating-point conversion. A p-adic result is
a frozen `{ p, unit, val, prec }`; Newton vertices are frozen `{ degree, valuation }`; root
valuations are frozen `{ numerator, denominator, multiplicity }`. Lists and rational pairs are
frozen arrays. Booleans are JavaScript booleans. `padic.d.ts` supplies the handwritten types
`Padic`, `Vertex`, `RootValuation`, `Rational`, `Result`, `Functions`, and `Module`.

The single member table drives all methods below. `f64.call(name, args)` takes the module's
snake_case name and an array of the same high-level arguments as its member. Function numbers
are looked up in `functionNames`. Memory views are made after allocation and after calls, so
memory growth cannot leave a stale view. Results are copied before the next call.

| Member | Module function | Arguments, in order |
|---|---|---|
| `add`, `sub`, `mul`, `div` | same | a, b |
| `neg`, `inverse`, `log`, `exp`, `sqrt` | same | x |
| `moritaGamma` | `morita_gamma` | x |
| `pow` | `pow` | x, e |
| `isSquare` | `is_square` | x |
| `teichmuller` | `teichmuller` | p, a, prec |
| `fromInteger` | `from_integer` | p, n, prec |
| `fromRational` | `from_rational` | p, num, den, prec |
| `new` | `new` (reserved; throws status 100) | p, val, unit, prec |
| `zero` | `zero` (reserved; throws status 100) | p, abs_prec |
| `valuation` | `valuation` | p, n |
| `rationalValuation` | `rational_valuation` | p, num, den |
| `factorialValuation` | `factorial_valuation` | p, n |
| `binomialValuation` | `binomial_valuation` | p, n, k |
| `padicAbs` | `padic_abs` | p, num, den |
| `digits` | `digits` | x |
| `fromDigits` | `from_digits` | p, val, digits |
| `toRational` | `to_rational` | x |
| `rootsModP` | `roots_mod_p` | p, coeffs |
| `henselLift` | `hensel_lift` | p, a0, prec, coeffs |
| `simpleRoots` | `simple_roots` | p, prec, coeffs |
| `mahlerCoefficients` | `mahler_coefficients` | values |
| `mahlerValues` | `mahler_values` | coeffs |
| `henselLiftGeneral` | `hensel_lift_general` | p, a0, k, prec, coeffs |
| `newtonPolygon` | `newton_polygon` | p, coeffs |
| `rootValuations` | `root_valuations` | p, coeffs |
| `rootsInZp` | `roots_in_zp` | p, prec, coeffs |
| `factorialUnit` | `factorial_unit` | p, n, prec |
| `factorialPadic` | `factorial_padic` | p, n, prec |
| `binomialPadic` | `binomial_padic` | p, n, k, prec |
| `principalUnit` | `principal_unit` | x |
| `unitPower` | `unit_power` | x, a |
| `principalRoot` | `principal_root` | x, n |
| `nthRootCount` | `nth_root_count` | p, n |
| `isNthPower` | `is_nth_power` | x, n |
| `nthRoot` | `nth_root` | x, n |
| `hilbertSymbol` | `hilbert_symbol` | a, b |
| `squareClass` | `square_class` | x |
| `formDiscriminant` | `form_discriminant` | diag |
| `hasseInvariant` | `hasse_invariant` | diag |
| `isIsotropic` | `is_isotropic` | diag |

`PadicError extends Error` carries `status` (the full C status, including argument position),
`code` (the C kind name, such as `invalid_input`), `input` (the detail's core field name), and
`reason`. Unknown names throw `status: 100`, `code: 'bad_call'`, without calling any Wasm export.
Malformed wrapper arguments also throw `bad_call`; core validation keeps its C code and detail.
The module's `new` and `zero` are reserved; construct values with `fromInteger`, `fromRational`
or `fromDigits` (use integer zero to construct a zero).

## Tests and proof of equal bits

Given Node and the `wasm32-unknown-unknown` target, `tools/gate.sh` builds the module
and runs `wasm/tests/check-types.mjs` and `wasm/tests/replay.mjs`. The first checks
JavaScript value exports, TypeScript declarations, the `Functions` member names, and
the private package with no dependencies. The replay checks the empty import list,
status codes, error fields, and every result slot as sixteen hexadecimal digits.
NaN slots are compared by their bits. It also checks three named members against
the generic call, fixture function coverage, rejection of reserved constructor
numbers 15 and 16, and the final row count.

The native `wasm/examples/fixture_results.rs` example includes all ten fixture files
and calls the same numbered dispatcher. It rejects unexpected errors and `BadCall`,
then writes one `R` line per row and a final `END` count. The gate writes this stream
to `target/wasm/fixture_results.tsv` and compares it with WebAssembly results under
Node. Missing Node or the target produces `SKIPPED:` for this step.

Validation replayed 6,821 fixture rows with equal bits in 34.27 seconds. Removing
`Functions.add` made the types checker fail; swapping subtraction arguments only
for WebAssembly made replay fail with 122 differences in 35.56 seconds. Both
mutations were restored. Isolated gate-step
checks with Node absent and with the target absent each printed `SKIPPED:` and
ended with `GATE GREEN`.
