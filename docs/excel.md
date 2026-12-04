# Excel add-in

## Status

The Office.js add-in is local and unpublished. Nothing has been published to AppSource or npm.
The XLL chain follows this Office.js chain; an XLL is not included here. The private package
has no runtime dependency. Node checks exercise the custom functions without Excel; owner
sideloading is the remaining check in an actual workbook.

## Functions

Use the namespace `PADIC`, for example `=PADIC.VALUATION(5,3125)`. Arguments and results are
dimensionless. Excel numeric cells use double precision only; there is no single-precision mode.
The Rust core still computes exact integer residues. Pass integers outside the safe double range
`-(2^53-1)` to `2^53-1` as decimal digit text, for example `"18446744073709551615"`.
Do not let Excel round a large integer before passing it. Large integer results use decimal text.

A p-adic input is one horizontal row `[p, val, unit, prec]`. For a nonzero value this means
`p^val * unit + O(p^(val+prec))`, where `p` is prime, `|val| <= 2^30`,
`1 <= prec <= 62`, `0 < unit < p^prec`, `unit` is not divisible by `p`, and `p^prec <= 2^62`.
Zero is `[p, a, 0, 0]`, meaning `O(p^a)`. Results spill across cells; keep the destination clear.
A range of p-adic values has one such row per value. Digit and coefficient ranges are flattened
row by row, with the lowest power first; polynomial coefficients are signed 64-bit integers
(`-2^63` to `2^63-1`), with 1 to 33 entries. Digits are integers from 0 to `p-1`.
Use worksheet ranges or array constants such as `{7,0,2,4}`; separators depend on Excel locale.

The table lists every ID in `excel/generated/functions.json`, in argument order. Parameter bounds
are checked together with the normal-form rules above and the function's core domain. A listed
precision range of 0 to 62 is the wrapper's accepted integer range; nonzero constructions and
lifts generally require at least one digit, and the modulus bound always applies.

| Excel name | Arguments (units and ranges) | Rust function |
|---|---|---|
| `PADIC.ADD` | `a`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62.; `b`: Dimensionless p-adic row with the same prime and bounds as a. | `arith::add` |
| `PADIC.SUB` | `a`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62.; `b`: Dimensionless p-adic row with the same prime and bounds as a. | `arith::sub` |
| `PADIC.NEG` | `x`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. | `arith::neg` |
| `PADIC.MUL` | `a`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62.; `b`: Dimensionless p-adic row with the same prime and bounds as a. | `arith::mul` |
| `PADIC.DIV` | `a`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62.; `b`: Dimensionless nonzero p-adic row with the same prime and bounds as a. | `arith::div` |
| `PADIC.INVERSE` | `x`: Dimensionless nonzero p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30. | `arith::inverse` |
| `PADIC.POW` | `x`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30.; `e`: Dimensionless whole exponent, -2^63 to 2^63-1. | `arith::pow` |
| `PADIC.FROM_INTEGER` | `p`: Dimensionless prime, 2 to 2^64-1.; `n`: Dimensionless whole number, -2^127 to 2^127-1 (digit text above 2^53).; `prec`: Dimensionless absolute precision, 0 to 62. | `convert::from_integer` |
| `PADIC.FROM_RATIONAL` | `p`: Dimensionless prime, 2 to 2^64-1.; `num`: Dimensionless whole numerator, -2^127 to 2^127-1.; `den`: Dimensionless whole nonzero denominator, -2^127 to 2^127-1.; `prec`: Dimensionless precision, 0 to 62. | `convert::from_rational` |
| `PADIC.DIGITS` | `x`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30. | `expansion::digits` |
| `PADIC.FROM_DIGITS` | `p`: Dimensionless prime, 2 to 2^64-1.; `val`: Dimensionless valuation, &#124;val&#124; <= 2^30.; `digits`: Dimensionless range of digits from 0 to p-1, row by row. | `expansion::from_digits` |
| `PADIC.TO_RATIONAL` | `x`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30. | `expansion::to_rational` |
| `PADIC.MAHLER_COEFFICIENTS` | `values`: Dimensionless range, one p-adic row [p, val, unit, prec] per row. | `expansion::mahler_coefficients` |
| `PADIC.MAHLER_VALUES` | `coeffs`: Dimensionless range, one p-adic row [p, val, unit, prec] per row. | `expansion::mahler_values` |
| `PADIC.ROOTS_MOD_P` | `p`: Dimensionless prime, 2 to 2^64-1.; `coeffs`: Dimensionless range of whole coefficients, lowest degree first. | `hensel::roots_mod_p` |
| `PADIC.HENSEL_LIFT` | `p`: Dimensionless prime, 2 to 2^64-1.; `coeffs`: Dimensionless range of whole coefficients, lowest degree first.; `a0`: Dimensionless root modulo p, 0 to 2^64-1.; `prec`: Dimensionless precision, 0 to 62. | `hensel::hensel_lift` |
| `PADIC.HENSEL_LIFT_GENERAL` | `p`: Dimensionless prime, 2 to 2^64-1.; `coeffs`: Dimensionless range of whole coefficients, lowest degree first.; `a0`: Dimensionless start value, 0 to 2^64-1.; `k`: Dimensionless valuation of the derivative at a0, 0 to 62.; `prec`: Dimensionless precision, 0 to 62. | `hensel::hensel_lift_general` |
| `PADIC.SIMPLE_ROOTS` | `p`: Dimensionless prime, 2 to 2^64-1.; `coeffs`: Dimensionless range of whole coefficients, lowest degree first.; `prec`: Dimensionless precision, 0 to 62. | `hensel::simple_roots` |
| `PADIC.NEWTON_POLYGON` | `p`: Dimensionless prime, 2 to 2^64-1.; `coeffs`: Dimensionless range of whole coefficients, lowest degree first. | `hensel::newton_polygon` |
| `PADIC.ROOT_VALUATIONS` | `p`: Dimensionless prime, 2 to 2^64-1.; `coeffs`: Dimensionless range of whole coefficients, lowest degree first. | `hensel::root_valuations` |
| `PADIC.ROOTS_IN_ZP` | `p`: Dimensionless prime, 2 to 2^64-1.; `coeffs`: Dimensionless range of whole coefficients, lowest degree first.; `prec`: Dimensionless precision, 0 to 62. | `hensel::roots_in_zp` |
| `PADIC.SQRT` | `x`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30. | `roots::sqrt` |
| `PADIC.IS_SQUARE` | `x`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30. | `roots::is_square` |
| `PADIC.TEICHMULLER` | `p`: Dimensionless prime, 2 to 2^64-1.; `a`: Dimensionless residue, 0 to 2^64-1.; `prec`: Dimensionless precision, 0 to 62. | `roots::teichmuller` |
| `PADIC.HILBERT_SYMBOL` | `a`: Dimensionless nonzero p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30.; `b`: Dimensionless nonzero p-adic row with the same prime as a. | `roots::hilbert_symbol` |
| `PADIC.SQUARE_CLASS` | `x`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. Nonzero; at p=2, prec >= 3. | `roots::square_class` |
| `PADIC.LOG` | `x`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. Nonzero. | `logexp::log` |
| `PADIC.EXP` | `x`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. Valuation >= 1 for odd p, >= 2 for p=2. | `logexp::exp` |
| `PADIC.PRINCIPAL_UNIT` | `x`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. Nonzero. | `logexp::principal_unit` |
| `PADIC.MORITA_GAMMA` | `x`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. p <= 2^20, val >= 0, absolute precision >= 1. | `gamma::morita_gamma` |
| `PADIC.FORM_DISCRIMINANT` | `diag`: Dimensionless range of 1 to 8 nonzero p-adic rows [p, val, unit, prec]; one prime, prec >= 3 at p=2. | `roots::form_discriminant` |
| `PADIC.HASSE_INVARIANT` | `diag`: Dimensionless range of 1 to 8 nonzero p-adic rows [p, val, unit, prec]; one prime, prec >= 3 at p=2. | `roots::hasse_invariant` |
| `PADIC.IS_ISOTROPIC` | `diag`: Dimensionless range of 1 to 8 nonzero p-adic rows [p, val, unit, prec]; one prime, prec >= 3 at p=2. | `roots::is_isotropic` |
| `PADIC.UNIT_POWER` | `x`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. Valuation zero; unit 1 mod p, or 1 mod 4 at p=2.; `a`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. Same prime as x; val >= 0. | `logexp::unit_power` |
| `PADIC.PRINCIPAL_ROOT` | `x`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. Principal unit: val=0, unit 1 mod p or 1 mod 4 at p=2.; `n`: Dimensionless index, 1 to 2^64-1, coprime to p. | `logexp::principal_root` |
| `PADIC.IS_NTH_POWER` | `x`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. Nonzero, p <= 2^20.; `n`: Dimensionless index, 1 to 2^64-1, coprime to p. | `logexp::is_nth_power` |
| `PADIC.NTH_ROOT` | `x`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. Nonzero, p <= 2^20.; `n`: Dimensionless index, 1 to 2^64-1, coprime to p. | `logexp::nth_root` |
| `PADIC.NTH_ROOT_COUNT` | `p`: Dimensionless prime, 2 to 2^20.; `n`: Dimensionless index, 1 to 2^64-1, coprime to p. | `logexp::nth_root_count` |
| `PADIC.VALUATION` | `p`: Dimensionless prime, 2 to 2^64-1.; `n`: Dimensionless nonzero integer, -2^127 to 2^127-1. | `valuation::valuation` |
| `PADIC.RATIONAL_VALUATION` | `p`: Dimensionless prime, 2 to 2^64-1.; `num`: Dimensionless integer numerator, -2^127 to 2^127-1. Nonzero.; `den`: Dimensionless nonzero integer denominator, -2^127 to 2^127-1. | `valuation::rational_valuation` |
| `PADIC.PADIC_ABS` | `p`: Dimensionless prime, 2 to 2^64-1.; `num`: Dimensionless integer numerator, -2^127 to 2^127-1.; `den`: Dimensionless nonzero integer denominator, -2^127 to 2^127-1. | `valuation::padic_abs` |
| `PADIC.FACTORIAL_VALUATION` | `p`: Dimensionless prime, 2 to 2^64-1.; `n`: Dimensionless whole number, 0 to 2^64-1; digit text above 2^53. | `valuation::factorial_valuation` |
| `PADIC.BINOMIAL_VALUATION` | `p`: Dimensionless prime, 2 to 2^64-1.; `n`: Dimensionless whole number, 0 to 2^64-1; digit text above 2^53.; `k`: Dimensionless whole number, 0 <= k <= n. | `valuation::binomial_valuation` |
| `PADIC.FACTORIAL_UNIT` | `p`: Dimensionless prime, 2 to 2^20.; `n`: Dimensionless whole number, 0 to 2^64-1; digit text above 2^53.; `prec`: Dimensionless relative precision, 1 to 20 with p^prec <= 2^20. | `gamma::factorial_unit` |
| `PADIC.FACTORIAL_PADIC` | `p`: Dimensionless prime, 2 to 2^20.; `n`: Dimensionless whole number, 0 to 2^64-1; digit text above 2^53.; `prec`: Dimensionless relative precision, 1 to 20 with p^prec <= 2^20. | `gamma::factorial_padic` |
| `PADIC.BINOMIAL_PADIC` | `p`: Dimensionless prime, 2 to 2^20.; `n`: Dimensionless whole number, 0 to 2^64-1; digit text above 2^53.; `k`: Dimensionless whole number, 0 <= k <= n.; `prec`: Dimensionless relative precision, 1 to 20 with p^prec <= 2^20. | `gamma::binomial_padic` |
| `PADIC.NEW` | `p`: Dimensionless prime, 2 to 2^64-1.; `val`: Dimensionless valuation, &#124;val&#124; <= 2^30.; `unit`: Dimensionless unit, 0 to 2^64-1.; `prec`: Dimensionless precision, 0 to 62. | `Padic::new` (reserved in Wasm; returns `#VALUE!`) |
| `PADIC.ZERO` | `p`: Dimensionless prime, 2 to 2^64-1.; `abs_prec`: Dimensionless absolute precision, &#124;abs_prec&#124; <= 2^30. | `Padic::zero` (reserved in Wasm; returns `#VALUE!`) |

`ADD` and `SUB` retain the smaller absolute precision; `MUL` and `DIV` retain the smaller
relative precision. `TO_RATIONAL` reconstructs a bounded rational and spills `[num, den]`;
`PADIC_ABS` also spills an exact fraction. `DIGITS` and `ROOTS_MOD_P` spill columns.
`MAHLER_COEFFICIENTS`, `MAHLER_VALUES`, `SIMPLE_ROOTS` and `ROOTS_IN_ZP` spill p-adic rows.
`NEWTON_POLYGON` spills `[degree, valuation]` rows; `ROOT_VALUATIONS` spills
`[numerator, denominator, multiplicity]` rows. Predicate results are Excel `TRUE` or `FALSE`.

`ROOTS_MOD_P` and `SIMPLE_ROOTS` require `p <= 2^20`. `HENSEL_LIFT` requires a simple root
`a0 < p`; the general lift also checks the derivative valuation and starting congruence.
`TEICHMULLER` requires `a < p`. At `p=2`, a nonzero square test or square root needs at least
three relative digits, and the square root loses one relative digit. `MORITA_GAMMA` caps
precision at `p^B <= 2^20` (at `p=2`, a cap of two digits becomes one).
Use `FROM_INTEGER(p,0,prec)` for zero and the conversion functions for other values;
`NEW` and `ZERO` are registered IDs whose Wasm calls are reserved.

## Errors

| Condition | Excel cell | Hover message |
|---|---|---|
| Invalid input (`invalid_input`), including a nonintegral numeric argument or invalid prime | `#NUM!` | `input: reason` |
| No value (`no_value`), including overflow, insufficient precision or an argument outside the domain | `#NUM!` | `input: reason` |
| Other `PadicError` kinds, including `bad_call` from reserved constructors | `#VALUE!` | `input: reason` |

Hover over the error cell to read the custom message. The field identifies the core argument,
for example `p: must be a prime`. `#N/A` has an Office error-factory mapping but no current
`PadicError` dispatch path produces it. Exceptions other than `PadicError` propagate to the
host; a trapped Wasm panic is a `WebAssembly.RuntimeError`.

## How it works

The shared runtime page `excel/src/functions.html` loads Office.js and `register.js`.
After `Office.onReady`, registration fetches `padic.wasm`, loads the JavaScript wrapper,
calls `setEngine`, installs the Office error factory and associates all 48 function IDs.
The manifest supplies namespace `PADIC` and points Excel at the runtime and metadata.
`excel/generated/functions.json` is generated from the JSDoc in `excel/src/functions.ts`;
check it with `node excel/tools/addin.mjs functions-json --check`.

The functions convert worksheet rows and decimal text to the exact `bigint` interface in
`wasm/js/padic.js`. That wrapper calls the Rust `wasm/` dispatcher, which uses the core crate.
The build emits erasable TypeScript as JavaScript and copies the wrapper, manifest, metadata,
runtime page and built module. See [WebAssembly documentation](wasm.md) for the ABI and Rust build.

## Build and sideload

These are owner steps, not sideload actions run by the gate. Use an Excel host that supports
custom functions and the shared runtime. From the repository root:

1. Install the Rust target once: `rustup target add wasm32-unknown-unknown`.
2. Build the module:

   ```sh
   nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-padic-wasm
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_padic_wasm.wasm target/wasm/padic.wasm
   ```

3. Build the add-in: `node excel/tools/addin.mjs build target/excel/dist`.
   Confirm that `target/excel/dist/excel/src/padic.wasm` exists; the add-in build alone can
   finish with a skipped module copy if the module has not been built.
4. Serve `target/excel/dist` over HTTPS on `localhost:3000`, using a certificate trusted by
   the Excel host. Keep the output directory structure intact.
5. In Excel, choose **Insert > Add-ins > Upload My Add-in** and select
   `target/excel/dist/excel/manifest.xml`. Try `=PADIC.VALUATION(5,3125)`; it should give `5`.

The `https://localhost:3000/` URLs in the manifest are sideload placeholders, not a deployed
service. The runtime is `/excel/src/functions.html`, the script is `/excel/src/register.js`,
and the metadata is `/excel/generated/functions.json`. The local manifest check verifies these
resources and namespace. Online `office-addin-manifest validate` is a separate owner check
against the built manifest; it is not run by the offline gate. Nothing here publishes the add-in.

## Lint and tests

Host tools are installed by the owner, outside the repository:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

The gate uses that prefix (override with `RICEMATH_JS_TOOLS`); it never runs `npm install`.
Use Node 22 or later with TypeScript stripping. From the repository root run
`nice -n 10 tools/gate.sh`. The Excel steps are:

- Check generated `functions.json` against the JSDoc.
- Run `tsc --strict --noEmit` on the source and test modules.
- Run typescript-eslint strict checks on source and tests, validate exception comments, and
  run `prettier --check excel`, including examples.
- Check the manifest locally.
- Run all `excel/tests/*.test.ts` with Node's `node:test` over the Wasm module. The gate sets
  `RICEMATH_PADIC_WASM` and `RICEMATH_PADIC_RESULTS` to the built module and native replay.
- Build the add-in into `target/excel/dist`.

A lint exception uses only `// eslint-disable-next-line <rule> -- <reason>` on the line before
the affected code. The example and documentation tests have no exceptions. The documentation
test checks the example output line by line, its source block and every metadata ID; a changed
output line reports its document line number. It also checks the required sections.
Fixture replay checks exact integer results; the display example rounds numeric cells to
12 significant digits and preserves decimal text. These are documentation checks, not fixtures.

## Example

After building the module, run:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/padic.wasm
RICEMATH_PADIC_WASM="$PWD/target/wasm/padic.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

The table shows five formulas from conversion, arithmetic, roots, valuation and gamma,
followed by two error cells and their hover messages. The values separated by `|` occupy
horizontal cells; `;` would separate spilled rows. Numeric cells show up to 12 significant
digits, with trailing zeroes omitted, as in a worksheet's general number display.

<!-- expected output of excel/examples/example.ts -->
```text
Formula => Cells (12 significant digits; | across, ; down)
=PADIC.FROM_RATIONAL(7,1,2,5) => 7 | 0 | 8404 | 5
=PADIC.ADD({7,0,2,4},{7,0,3,4}) => 7 | 0 | 5 | 4
=PADIC.SQRT({7,0,4,4}) => 7 | 0 | 2 | 4
=PADIC.VALUATION(5,3125) => 5
=PADIC.MORITA_GAMMA({7,0,3,4}) => 7 | 0 | 2399 | 4
=PADIC.VALUATION(4,1) => #NUM!: p: must be a prime
=PADIC.NEW(7,0,1,4) => #VALUE!: : invalid argument list
```

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/padic.js";
import { setEngine } from "../src/engine.ts";
import type { Row } from "../src/engine.ts";
import * as fn from "../src/functions.ts";

const wasm = process.argv[2];
if (!wasm) throw new Error("Usage: node excel/examples/example.ts <module.wasm>");
setEngine(await load(await readFile(wasm)));

type Value = number | string | Row;
function cell(value: number | string): string {
  return typeof value === "number" ? String(Number(value.toPrecision(12))) : value;
}
function display(value: Value): string {
  return Array.isArray(value)
    ? value.map((row: (number | string)[]): string => row.map(cell).join(" | ")).join(" ; ")
    : cell(value);
}
function print(formula: string, evaluate: () => Value): void {
  try {
    console.log(`${formula} => ${display(evaluate())}`);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    console.log(`${formula} => ${error.message}`);
  }
}

console.log("Formula => Cells (12 significant digits; | across, ; down)");
print("=PADIC.FROM_RATIONAL(7,1,2,5)", (): Row => fn.from_rational(7, 1, 2, 5));
print("=PADIC.ADD({7,0,2,4},{7,0,3,4})", (): Row => fn.add([[7, 0, 2, 4]], [[7, 0, 3, 4]]));
print("=PADIC.SQRT({7,0,4,4})", (): Row => fn.sqrt([[7, 0, 4, 4]]));
print("=PADIC.VALUATION(5,3125)", (): number => fn.valuation(5, 3125));
print("=PADIC.MORITA_GAMMA({7,0,3,4})", (): Row => fn.morita_gamma([[7, 0, 3, 4]]));
print("=PADIC.VALUATION(4,1)", (): number => fn.valuation(4, 1));
print("=PADIC.NEW(7,0,1,4)", (): Row => fn.new_value(7, 0, 1, 4));
```
