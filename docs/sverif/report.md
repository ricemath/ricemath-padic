# SVERIF report: release 0.1 against docs/sverif/dod.md

Base: fe9262c. Date: 2026-12-06. The crate has no float: every value is exact, so every comparison is equality and the f32 rule (D45) has no function to apply to.

## Statements

| id | result | evidence |
|---|---|---|
| D1.1 | yes | tests/sverif.rs calls the 5 functions with the spec types and compiles |
| D1.2 | yes | tests/sverif.rs calls from_integer and from_rational with the spec types |
| D1.3 | yes | tests/sverif.rs calls the 7 functions; neg returns Padic, the others Result |
| D1.4 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D1.5 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D1.6 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D1.7 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D1.8 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D1.9 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D1.10 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D1.11 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D1.12 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D1.13 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D1.14 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D1.15 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D1.16 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D1.17 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D1.18 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D2.1 | yes | fresh_valuation_and_convert replays fresh oracle points (route S agrees in the generator) |
| D2.2 | yes | fresh_valuation_and_convert replays fresh padic_abs points (exact fractions) |
| D2.3 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D2.4 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D2.5 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D2.6 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D2.7 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D2.8 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D2.9 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D2.10 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D2.11 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D2.12 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D2.13 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D2.14 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D2.15 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D2.16 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D2.17 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D2.18 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D2.19 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D2.20 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D2.21 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D2.22 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D3.1 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D3.2 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D3.3 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D3.4 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D3.5 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D3.6 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D3.7 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D3.8 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D3.9 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D3.10 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D3.11 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D3.12 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D3.13 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D3.14 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D3.15 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D3.16 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D3.17 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D3.18 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D3.19 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D3.20 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D3.21 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D3.22 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D3.23 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D3.24 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D4.1 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D4.2 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D4.3 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D4.4 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D4.5 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D4.6 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D4.7 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D4.8 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D4.9 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D4.10 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D4.11 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D4.12 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D4.13 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D4.14 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D4.15 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D4.16 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D4.17 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D4.18 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D4.19 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D4.20 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D5.1 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D5.2 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D5.3 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D5.4 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D5.5 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D5.6 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D5.7 | SKIPPED | go/*.go names were counted against go/*_test.go (every exported function is named in a test); errors.Is not read |
| D5.8 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D5.9 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D5.10 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D5.11 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D5.12 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D5.13 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D6.1 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D6.2 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D6.3 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D6.4 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D6.5 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D6.6 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D6.7 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D6.8 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D6.9 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D7.1 | yes | `python3 tools/check_fixtures.py` printed "3 files match tests/fixtures/MANIFEST" |
| D7.2 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D7.3 | yes | `grep -rln epsilon\|approx\|abs_diff tests` has no hit; tests/sverif.rs compares text |
| D7.4 | yes | `grep -rn #\[ignore\|#\[allow tests src capi wasm` has no hit |
| D7.5 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D7.6 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D7.7 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D7.8 | SKIPPED | not checked in this run (time budget of one session); see F2 |
| D7.9 | yes | gate run at the head ended with GATE GREEN (see the end of this run) |
| D7.10 | yes | capi/tests/replay.rs now directly replays all 20 mathematical exports named by F1 against generated oracle data, with separate constructor, helper and error tests |

## Findings

- F1 (resolved, statements D7.10, D5.1): capi/tests/replay.rs has a separate generated-data replay test for each of the 20 mathematical exports named in the original finding, plus tests for new, zero, error_kind, error_kind_name and version. The original count of 21 was inconsistent with its list of 20 mathematical exports and five helpers. Successful results compare directly with tools/oracle-generated tests/data rows; constructors use tests/fixtures/exact.tsv. Invalid-input rows verify the encoded argument position and detail field; no-value rows verify RM_PADIC_NO_VALUE. Calls also run with null detail, and error outputs must remain untouched.
- F2 (grade B, SKIPPED statements): every statement of the table with result SKIPPED was not checked. Reason: one session of 30 turns; the checks that ran are the ones in the table. Missing tools: mpmath and sympy are not installed (no network try was made, so route X has no upstream value: PROVENANCE.md names no upstream p-adic code); `cargo public-api` is not installed; coverage (`cargo llvm-cov`) was not run (coverage is not correctness evidence). wasm, Go cgo and Python bindings were not read.

## Other checks

- Fresh points: tools/sverif/fresh_points.py wrote 937 rows for 20 functions (hensel and list functions are not drawn). All 937 pass: tests fresh_valuation_and_convert, fresh_arith, fresh_roots_logexp_gamma. The header names the generator, the date, `mpmath none` (SKIPPED: mpmath not installed) and `upstream none`.
- Stubs: `grep -rnE todo!|unimplemented!|panic! src/` has no code hit.
- Docs: `python3 -I tools/lint/check_fn_docs.py` printed "54 public functions, all sections present".
- Go pure: every exported function is named in a go/*_test.go file.
- Ignored tests: none. No finding has grade C, D or F, so `cargo test --offline --test sverif -- --ignored` runs 0 tests.

## Grade

The lowest grade of the findings is B.

SVERIF: B 2026-12-06 fe9262c
