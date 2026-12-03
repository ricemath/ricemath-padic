# WebAssembly module and JavaScript wrapper

## Status

| Part | State |
|---|---|
| 1: module ABI and 21 arithmetic, conversion, expansion and Hensel calls | Implemented |
| 2: roots, logexp, valuation and gamma (25 calls) | Implemented |
| 3–5: JavaScript wrapper; gate types/fixture replay; user documentation/calculator example | Planned |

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
