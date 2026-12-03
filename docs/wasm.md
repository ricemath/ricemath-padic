# WebAssembly module and JavaScript wrapper

## Status

| Part | State |
|---|---|
| 1: module ABI and 21 arithmetic, conversion, expansion and Hensel calls | Implemented |
| 2: remaining numbered calls | Reserved |
| 3: JavaScript wrapper | Planned |
| 4: gate types and fixture replay | Planned |
| 5: user documentation and calculator example | Planned |

## Module ABI

Build: `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-padic-wasm`.
Artifact: `target/wasm32-unknown-unknown/release/ricemath_padic_wasm.wasm`; imports: `[]`.
Exports include linear `memory`; addresses are u32 byte offsets. All functions below have prefix `rm_padic_wasm_`.

| Export | Arguments | Result |
|---|---|---|
| `args` | count: u32 | zeroed f64 arguments address; zero above 16777216 slots |
| `call` | function: u32 | i32 status: 0 success, C error code, or 100 (`bad_call`) |
| `result_ptr`, `result_len`, `error_ptr` | none | result address, f64 slot count, C detail address |
| `function_count`, `function_name` | none / function: u32 | 48 / static NUL-terminated name address (zero if unknown) |
| `status_name`, `version` | status: i32 / none | static NUL-terminated status kind / version address |

Call order: allocate arguments, refresh memory views, write slots, call, refresh views, read status/results/detail.
Copy results before another `args` or `call`; both invalidate results. Lists and detail are thread-local.
Malformed counts/scalars, reserved or unknown numbers, and lists above 16777216 slots give 100 and no results; all errors clear results.
Core codes are `kind + 256 * (C argument position + 1)`; see [C detail layout and fields](c-api.md).
Panics are contained on native hosts; wasm uses the target's panic strategy. Arithmetic delegates to the Rust core.
Slot types: `U` = u64 bits via `f64::from_bits`; `I` = i64 bits; `J` = i128 bits, low u64 then high u64, two's complement.
The wrapper will expose bit slots as BigInt. Small u32/i32 integers use integral numeric f64 values in range.
`V` = `[p: U, unit: U, val: i32, prec: u32]`; rational = `[numerator: J, denominator: J]`.
Vertex = `[degree: u32, valuation: u32]`; root valuation = `[numerator: I, denominator: U, multiplicity: u32]`.
Lists are consecutive records, with no result count prefix. Input slices take remaining slots; no implemented call takes two slices.
Polynomial coefficients ascend by degree; digits are lowest first. Numbers follow C export order (six appended exports), then 14 reserved names.

| Number | Name | Argument slots | Result slots |
|---|---|---|---|
| 0 | `add` | a: V, b: V | V |
| 1 | `sub` | a: V, b: V | V |
| 2 | `mul` | a: V, b: V | V |
| 3 | `div` | a: V, b: V | V |
| 4 | `neg` | x: V | V |
| 5 | `inverse` | x: V | V |
| 10 | `pow` | x: V, e: I | V |
| 13 | `from_integer` | p: U, n: J, prec: u32 | V |
| 14 | `from_rational` | p: U, num: J, den: J, prec: u32 | V |
| 22 | `digits` | x: V | U[] |
| 23 | `from_digits` | p: U, val: i32, digits: U[] | V |
| 24 | `to_rational` | x: V | J, J |
| 25 | `roots_mod_p` | p: U, coeffs: I[] | U[] |
| 26 | `hensel_lift` | p: U, a0: U, prec: u32, coeffs: I[] | V |
| 27 | `simple_roots` | p: U, prec: u32, coeffs: I[] | V[] |
| 28 | `mahler_coefficients` | values: V[] | V[] |
| 29 | `mahler_values` | coeffs: V[] | V[] |
| 30 | `hensel_lift_general` | p: U, a0: U, k: u32, prec: u32, coeffs: I[] | V |
| 31 | `newton_polygon` | p: U, coeffs: I[] | vertex[] |
| 32 | `root_valuations` | p: U, coeffs: I[] | root valuation[] |
| 33 | `roots_in_zp` | p: U, prec: u32, coeffs: I[] | V[] |
| 6, 7, 8, 9, 11, 12, 15, 16, 17, 18, 19, 20, 21, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47 | Reserved (names below) | none | status 100 |

Reserved numbers: 6 `log`; 7 `exp`; 8 `morita_gamma`; 9 `sqrt`; 11 `is_square`; 12 `teichmuller`; 15 `new`; 16 `zero`; 17 `valuation`; 18 `rational_valuation`; 19 `factorial_valuation`; 20 `binomial_valuation`; 21 `padic_abs`; 34 `factorial_unit`; 35 `factorial_padic`; 36 `binomial_padic`; 37 `principal_unit`; 38 `unit_power`; 39 `principal_root`; 40 `nth_root_count`; 41 `is_nth_power`; 42 `nth_root`; 43 `hilbert_symbol`; 44 `square_class`; 45 `form_discriminant`; 46 `hasse_invariant`; 47 `is_isotropic`.
