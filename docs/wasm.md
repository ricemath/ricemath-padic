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

Build with `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-padic-wasm`.
The artifact is `target/wasm32-unknown-unknown/release/ricemath_padic_wasm.wasm`.
It has no imports. It exports linear `memory` and these C functions (addresses are u32 byte offsets):

| Export (`rm_padic_wasm_` prefix) | Arguments | Result |
|---|---|---|
| `args` | count: u32 | zeroed f64 argument list address; zero above 16777216 slots |
| `call` | function: u32 | status: i32 |
| `result_ptr`, `result_len` | none | result address / number of f64 slots |
| `error_ptr` | none | C error-detail address |
| `function_count` | none | 48 (includes reserved calls) |
| `function_name` | function: u32 | static NUL-terminated UTF-8 name address; zero if unknown |
| `status_name` | status: i32 | static NUL-terminated status kind name address |
| `version` | none | static NUL-terminated version address |

Call order: allocate arguments, refresh memory views, write slots, call the function number,
then read status, result and detail. Refresh views after every allocating operation, since memory
can grow. Copy results before another `args` or `call`; both invalidate previous results.
Each thread has its own lists and detail. A failed call leaves an empty result list.
Arguments and results are limited to 16777216 slots. Count/framing errors, unknown numbers and
reserved calls give status 100 (`bad_call`); success is 0. Core errors use the C library's
`kind + 256 * (argument position + 1)` code. Positions follow the C argument list, including lengths.
The detail struct has the layout documented in [c-api.md](c-api.md), including field and reason.
Panics are contained on native hosts; wasm uses the target's panic strategy.

Slot types: `U` is u64 carried by `f64::from_bits`; `I` is the same 64 bits interpreted as i64.
`J` is i128 in two slots (low u64 then high u64, two's complement).
Small integers (`u32`, `i32`) use numeric f64 values and must be integral and in range.
Never numerically convert a bit slot: the wrapper will expose these values as BigInt.
`V` is a Padic record in C field order: `[p: U, unit: U, val: i32, prec: u32]`.
A returned rational is `[numerator: J, denominator: J]`.
Newton vertices are `[degree: u32, valuation: u32]`; root valuations are
`[numerator: I, denominator: U, multiplicity: u32]`.
Lists contain consecutive records, without a result count prefix. Input slices occupy the
remaining slots after the scalar arguments; no implemented call takes two slices.
Polynomial coefficients are ascending in degree. Digits are lowest first.
All arithmetic delegates directly to the Rust core. The six new C exports are appended after
the original 28; the remaining 14 names follow module and declaration order.

| Number | Name | Argument slots | Result slots |
|---|---|---|---|
| 0 | `add` | a: V, b: V | V |
| 1 | `sub` | a: V, b: V | V |
| 2 | `mul` | a: V, b: V | V |
| 3 | `div` | a: V, b: V | V |
| 4 | `neg` | x: V | V |
| 5 | `inverse` | x: V | V |
| 6 | `log` | reserved for part 2 | status 100 |
| 7 | `exp` | reserved for part 2 | status 100 |
| 8 | `morita_gamma` | reserved for part 2 | status 100 |
| 9 | `sqrt` | reserved for part 2 | status 100 |
| 10 | `pow` | x: V, e: I | V |
| 11 | `is_square` | reserved for part 2 | status 100 |
| 12 | `teichmuller` | reserved for part 2 | status 100 |
| 13 | `from_integer` | p: U, n: J, prec: u32 | V |
| 14 | `from_rational` | p: U, num: J, den: J, prec: u32 | V |
| 15 | `new` | reserved for part 2 | status 100 |
| 16 | `zero` | reserved for part 2 | status 100 |
| 17 | `valuation` | reserved for part 2 | status 100 |
| 18 | `rational_valuation` | reserved for part 2 | status 100 |
| 19 | `factorial_valuation` | reserved for part 2 | status 100 |
| 20 | `binomial_valuation` | reserved for part 2 | status 100 |
| 21 | `padic_abs` | reserved for part 2 | status 100 |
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
| 34 | `factorial_unit` | reserved for part 2 | status 100 |
| 35 | `factorial_padic` | reserved for part 2 | status 100 |
| 36 | `binomial_padic` | reserved for part 2 | status 100 |
| 37 | `principal_unit` | reserved for part 2 | status 100 |
| 38 | `unit_power` | reserved for part 2 | status 100 |
| 39 | `principal_root` | reserved for part 2 | status 100 |
| 40 | `nth_root_count` | reserved for part 2 | status 100 |
| 41 | `is_nth_power` | reserved for part 2 | status 100 |
| 42 | `nth_root` | reserved for part 2 | status 100 |
| 43 | `hilbert_symbol` | reserved for part 2 | status 100 |
| 44 | `square_class` | reserved for part 2 | status 100 |
| 45 | `form_discriminant` | reserved for part 2 | status 100 |
| 46 | `hasse_invariant` | reserved for part 2 | status 100 |
| 47 | `is_isotropic` | reserved for part 2 | status 100 |
