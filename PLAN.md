# PLAN: ricemath-padic

Status 2026-12-01: 0.1.0 ready for the owner's publish (`docs/release-checklist-0.1.md`). All
rows below are done; they were drafted for the SkyBuild project of this repository; a row key is
written here by its tail (the service adds the project prefix `PADIC-`). Nothing is published.
Plan source: the owner's
`ricemathplan` directory (domains/disc-discrete-esoteric.md row DISC-7; 08-owner-decisions.md;
14-citations-and-validation.md; 29-lint-standard-and-refactory.md).

## Why this crate is worth it (the plan note "gap small: verify existing first")

1. The plan names the crates `padic` and `adic` as prior work. They were NOT checked in the seed session: there is no network action in a seed, and neither crate is in the local cargo cache. The owner checks them before the rows run (open decision 1 below).
2. This crate gives what a general p-adic crate seldom gives together: `no_std`, no allocation, no dependency, exact `u64`/`u128` arithmetic, and a stated precision rule for every function.
3. It has the esoteric functions that calculators and teaching pages need: Hensel lifting, Teichmuller lifts, the Iwasawa logarithm, the exponential, Morita's gamma, rational reconstruction, valuations of factorials and binomials.
4. Every value is checked against a second independent route (exact fractions, brute force, digit recursions) and, where it has the function, sympy; the fixtures hold 4315 exact rows.
5. It is small (6 parallel rows of size m) and has clean provenance (no PARI, Sage or other code read); if the owner finds a full overlap in `padic` or `adic`, the rows can be dropped at no further cost.

## Scope of release 0.1

p-adic numbers at a fixed precision, for every prime `p` with `p^prec <= 2^62`:

- Valuations (seed): `v_p` of integers and rationals, of `n!` (Legendre) and of `C(n, k)`; the
  p-adic absolute value as an exact fraction.
- Conversions (seed): integers and rationals to `Padic`.
- Arithmetic with precision tracking: sum, difference, negation, product, quotient, inverse, power.
- Digits, values from digits, and rational reconstruction.
- Roots of integer polynomials modulo `p` and Hensel lifting of simple roots.
- Square roots in `Q_p` (with `p = 2`), the square test, Teichmuller representatives.
- The Iwasawa logarithm (`log p = 0`) and the exponential on its disc of convergence.
- Morita's p-adic gamma function.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; `no_std` with the default
feature `std`; no allocation; no unsafe code; `publish = false` until the owner publishes; no
dependency on another ricemath crate; lint standard v1 from the first commit.

Adjustments to the plan row DISC-7 and to the model brief (2026-12-01):

1. No big integers: owner decision D1 (bigint) is deferred, so the precision is bounded:
   `p^prec <= 2^62` (`MAX_MODULUS`), residues in `u64`, products in `u128`. For `p = 2` that is 62
   digits, for `p = 3` 39, for a prime near `2^31` 2, for a prime above `2^31` 1. Arbitrary
   precision waits for D1.
2. No `Float` trait and no `libm`: every result is exact, so the crate has NO dependency (the model
   brief's `libm` and `Float` do not apply). The p-adic absolute value is an exact fraction.
3. Precision model: capped relative precision (as in the usual computer algebra systems). Each stub
   doc and spec states the precision of its result; a function never returns a digit that its
   inputs do not fix. A zero is `O(p^a)`.
4. Morita's gamma is added (the plan row lists "log/exp"; gamma is the third classical p-adic
   function and has a cheap exact method). It is limited to `p^B <= 2^20` (a product of at most
   `2^20` terms); the precision is capped there.
5. Polynomial roots: `hensel_lift` and `simple_roots` lift simple roots modulo `p`
   (`f'(a0) != 0 mod p`); `roots_mod_p` and `simple_roots` use trial over residues and need
   `p <= 2^20`. `hensel_lift_general` lifts a root that is not simple when `v(f(a)) > 2 v(f'(a))`,
   and `roots_in_zp` finds the distinct roots in `Z_p`; repeated roots are `NoValue`.
6. The Hilbert symbol (`hilbert_symbol`), square classes (`square_class`), Newton polygons
   (`newton_polygon`) and the Mahler expansion (`mahler_coefficients`, `mahler_values`) are implemented.
   p-adic factoring of polynomials and extensions of `Q_p` are later.

Later, not in 0.1: arbitrary precision (after D1), general quadratic forms over `Q_p`,
repeated roots in `Z_p`, factoring over `Z_p`, unramified and ramified extensions,
p-adic L-functions, operator traits (`Add`, `Mul`) on `Padic`, calculator pages, the platform matrix of the owner decision of 2026-11-28.

## Design points

| # | Point |
|---|---|
| C1 | `Padic { p, val, unit, prec }`: nonzero `p^val * unit + O(p^(val + prec))` with `0 < unit < p^prec`, `p` not dividing `unit`, `prec >= 1`, `p^prec <= MAX_MODULUS = 2^62`; the zero `O(p^a)` stores `a` in `val`, `unit = 0`, `prec = 0`. `|val| <= MAX_VALUATION = 2^30`. The normal form is unique, so `==` is exact equality of value and precision. `Copy`, 24 bytes. |
| C2 | `Padic::new` (checked: `p`, `val`, `prec`, `unit`), `Padic::zero`, the accessors `prime`, `valuation`, `unit`, `precision`, `absolute_precision`, `is_zero`; the crate-internal `Padic::normalized(p, val, residue, prec)` builds every result. |
| C3 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }`, `NoValue { reason }`. Inputs are checked first, in the order of the arguments. |
| C4 | `p` must be a prime: deterministic Miller-Rabin with the bases 2 to 37 (exact for every `u64`). |
| C5 | Crate-internal helpers in `src/modular.rs` for the rows: `mul_mod`, `pow_mod`, `inv_mod`, `is_prime`, `check_prime`, `prime_power`, `residue`, `split_valuation`. |
| C6 | Valuation results outside `+-2^30`, and integer results that do not fit their type, are `Error::NoValue`, never a wrapped value. |
| C7 | One public module per row (`arith`, `expansion`, `hensel`, `roots`, `logexp`, `gamma`), declared in the seed. A stub holds only its doc (row, signatures, input rules, precision rule, method). Only the seed functions are re-exported at the crate root now; the report row adds the others, so no function row edits `src/lib.rs`. |

## Fixture format: exact values

One file, `tests/fixtures/exact.tsv` (4315 rows, 26 functions), written by
`tools/oracle/gen_fixtures.py` with a MANIFEST of sha256 values. Columns `function case p args error o
x`: `p` the prime, `args` the other arguments in signature order (`;` between them), `o` the result
fields. A p-adic value is written `v:u:r` (the zero `O(p^a)` is `a:0:0`; `v:u:r@q` is a value of
another prime `q`), a bool `0`/`1`, a pair `num;den`, a list `;`-joined (`-` empty). Every result is
exact, so the check is equality of the text: there is no tolerance and no `values.tsv` (the graphinv
seed has `exact.tsv` beside `values.tsv`; here every function is exact). Error rows (`NoValue`,
`InvalidInput:<name>`) have `-` in `o` and `x`. `tests/common/mod.rs` has one replay helper
(`replay`) and the parsers.

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded: the code and the oracle
are written from the definitions (`PROVENANCE.md`). Each spec cites its books and papers with
`read: none` and the locator `missing`. No code of PARI/GP, Sage, FLINT, Magma or of the crates
`padic` and `adic` was read or copied.

| Route | What | Where |
|---|---|---|
| O | The method of each stub doc in Python integers (the precision rules exactly as stated) | `tools/oracle/formulas.py`, the `o` column |
| S | A second method that shares no code with O: exact fractions of the representatives reduced at the end, digit-by-digit recursions, brute force over residues, Kummer's carries, the gamma recursion to another representative, Newton on `t^(p-1) = 1`; for large moduli a check of the O value by its definition. 3166 rows; the generator stops on any difference | the generator only |
| X | sympy 1.14.0: `multiplicity`, `factorial`, `binomial`, `mod_inverse`, `sqrt_mod`, `nthroot_mod`, `polynomial_congruence`; 732 rows. None for arithmetic, digits, rational reconstruction, log, exp and gamma (no library on the machine has p-adic values; PARI is GPL and not installed): route S and P take its place | the `x` column |
| P | Identities in the test files: `v(ab) = v(a) + v(b)`, the product formula, `a + (-a) = O(p^A)`, `log(ab) = log a + log b`, `exp(log(1 + x)) = 1 + x`, `Gamma_p(x + 1) = -x Gamma_p(x)`, `omega(a)^(p-1) = 1`, `from_rational(to_rational(x)) = x` | the test files |

Hard cases in the fixtures: the largest modulus `2^62` (`p = 2`, 62 digits; products need `u128`);
the primes `2^61 - 1`, the largest prime below `2^62` and the largest `u64` prime; `i128::MIN` and
`i128::MAX` inputs; cancellation in a sum (the result is a zero of the smaller absolute precision);
valuations at `+-2^30` (`NoValue` on overflow); `pow` with `e = i64::MIN` and `10^12`; division by a
zero; square roots for `p = 2` with `r < 3` (`NoValue`: the precision does not decide) and `u = 5 mod
8`; a prime `998244353 = 119 * 2^23 + 1` (the long Tonelli-Shanks loop); double roots (`NoValue` in
Hensel); polynomials of degree 32 and with `i64::MIN` coefficients; `exp` outside the disc
(`v = 1` for `p = 2`) and a precision capped at `2^62`; `Gamma_2` at precision 2 (capped to 1);
to_rational results that do not fit `i128`.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. If a row cannot meet a
fixture row with a correct method that follows the stub doc, the author does not change the fixture
and writes in the commit message: the function, the fixture rows (case, p, args), the value found and
the method used. The owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on | State |
|---|---|---|---|
| seed | Shared API, `valuation` (5 functions), `convert` (2), oracle, fixtures, stubs, specs, lint standard v1, gate | - | done |
| ARITHMETIC | `arith`: 7 functions | - | done |
| DIGITS-AND-RATIONAL-RECONSTRUCTION | `expansion`: 3 functions | - | done |
| HENSEL-LIFTING | `hensel`: 3 functions | - | done |
| SQUARE-ROOTS-AND-TEICHMULLER | `roots`: 3 functions | - | done |
| LOGARITHM-AND-EXPONENTIAL | `logexp`: 2 functions | - | done |
| MORITA-GAMMA | `gamma`: 1 function | - | done |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above | done |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row | done |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for all 26 functions and the constructors, error details, generated header, C test, fixture replay through C, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN | done |
| PYTHON-1 to -4 | Python ctypes package, all public functions, equal-bit fixture replay, thread tests, docs/python.md and checked example (not published, no wheel) | C-LIBRARY-1 to -7 | done |
| WASM-1 to -5 | WebAssembly module, JavaScript wrapper and declarations, gate types/fixture replay, docs/wasm.md and checked Node example | C-LIBRARY-1 to -7 | done |

Each function row edits only its own module file and spec file and creates its own test file, so
the six rows run in parallel with disjoint file sets. They call only the public API, the seed
functions and the crate-internal helpers of the seed (C5); a row that needs an operation of another
row (for example a product in `logexp`) writes it with the modular helpers.

## Open decisions for the owner

1. Check the crates `padic` and `adic` (plan note) before the rows run; drop or narrow the rows on a
   full overlap.
2. The bounded precision `p^prec <= 2^62` until D1 (bigint).
3. Morita's gamma in 0.1 (adjustment 4) and its `2^20` cap.

## Not measured or not done in the seed

- The functions of the rows have no code yet; the seed tests prove that the fixture is consistent
  and that the helper rejects wrong results (`tests/replay_guard.rs`).
- No comparison with PARI/GP or Sage (GPL; not installed, not called, not read).
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured. `morita_gamma` takes up to `2^20` modular products per call.
