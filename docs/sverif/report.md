# SVERIF report: release 0.1 against docs/sverif/dod.md

Original audit base: fe9262c. Current independent recheck: 2027-01-01, supplied base 95882bc60e58af442c7f48c6f33dc97cde8018e9. The crate has no float: every value is exact, so every comparison is equality and the f32 rule (D45) has no function to apply to.

## Statements

| id | result | evidence |
|---|---|---|
| D1.1 | yes | tests/sverif.rs::fresh_valuation_and_convert compiles and replays all five APIs |
| D1.2 | yes | fresh_valuation_and_convert compiles and replays both conversion APIs |
| D1.3 | yes | fresh_arith compiles and replays all seven APIs |
| D1.4 | yes | tests/expansion.rs::replay calls all three signatures |
| D1.5 | yes | fresh_extended_families calls both Mahler signatures |
| D1.6 | yes | tests/hensel.rs, general_hensel.rs and newton.rs call all six signatures |
| D1.7 | yes | tests/roots_in_zp.rs::replay_roots_in_zp_and_properties calls the public function |
| D1.8 | yes | tests/roots.rs, hilbert.rs and quadratic_form.rs call all eight signatures |
| D1.9 | yes | tests/logexp.rs, nth_root.rs and unit_power.rs call all eight signatures |
| D1.10 | yes | tests/gamma.rs and factorial.rs call all four signatures |
| D1.11 | yes | src/padic.rs accessors and constants; src/error.rs variants; constructor tests and VERSION unit test |
| D1.12 | no | Recheck 4: docs/sverif/upstream.md is absent; upstream_inventory_claim fails when explicitly run. No licence-checked upstream documentation inventory with read locators is available offline; F6 source limit |
| D1.13 | yes | All 46 spec functions compile through public module paths in integration tests; the checklist count 49 is stale |
| D1.14 | yes | Closed F3: src/lib.rs root re-export list names mahler_coefficients; root_export_claim passes without `#[ignore]` |
| D1.15 | yes | Adjustment 6 lists Hilbert, square classes, Newton and Mahler as implemented, adjustment 5 names hensel_lift_general and roots_in_zp, and the Later paragraph keeps only factoring over Z_p, extensions and repeated roots in Z_p (plan_scope_claim and plan_later_list_claim pass); F8 closed by fix R3-1 |
| D1.16 | yes | Source scan for todo!, unimplemented! and stub in src, capi/src, wasm/src, go and python/ricemath_padic: no hits |
| D1.17 | yes | tools/check_specs.py: 17 specs, 46 functions, 46 implemented, all consistent |
| D1.18 | yes | Every validation.test path in all 17 specs exists |
| D2.1 | yes | Fresh valuation replay plus tests/valuation.rs integer and carry identities; sample count is 127 valuation-family rows, not the proposed 200 |
| D2.2 | yes | 32 fresh padic_abs fraction rows pass; smaller sample than proposed 100 |
| D2.3 | yes | 128 fresh conversion rows; exact modular rational route S agrees; sympy route X unavailable (package absent) |
| D2.4 | yes | fresh_arith replays 140 binary rows; independent exact-fraction add route agrees |
| D2.5 | yes | 175 fresh power rows plus 35 inverse rows; small exponents checked by route S |
| D2.6 | yes | Closed part of F6: 39 fresh digits rows replay exactly; complete_fresh_function_coverage passes |
| D2.7 | yes | Closed part of F6: 25 fresh from_digits and 38 fresh to_rational rows replay exactly |
| D2.8 | yes | 16 fresh rows per Mahler API; difference loops agree with independent exact-fraction binomial sums |
| D2.9 | yes | 16 fresh polynomials: exhaustive roots_mod_p modulo p; exact replay passes |
| D2.10 | yes | 16 fresh lifts and 16 simple-root lists; Newton agrees with digit refinement for the lifted roots |
| D2.11 | yes | 16 fresh general lifts; existing independent Newton/digit-search reference verifies the certified class |
| D2.12 | yes | Closed part of F6: 39 fresh roots_in_zp rows replay exactly |
| D2.13 | yes | Closed part of F6: 40 fresh newton_polygon rows replay exactly |
| D2.14 | yes | Fresh sqrt/is_square/teichmuller replay; sqrt route S and Teichmuller route S agree; sympy absent |
| D2.15 | yes | Closed part of F6: 20 fresh hilbert_symbol rows replay exactly against the Python integer oracle; sympy route X is not installed and was not run |
| D2.16 | yes | 32 fresh forms per API, dimensions 1..8; small-form isotropy independently certified by primitive lifting, larger forms contain a hyperbolic pair |
| D2.17 | yes | Fresh log/exp replay; modular series agree with exact-fraction route S for successes |
| D2.18 | yes | 14 fresh roots and predicates; decomposition agrees with exhaustive roots, plus 26 torsion counts |
| D2.19 | yes | Closed part of F6: 20 fresh unit_power rows replay exactly |
| D2.20 | yes | 34 fresh gamma rows; product definition replays exactly, existing functional equation and reflection tests pass |
| D2.21 | yes | Closed part of F6: 48 fresh factorial_unit rows (plus 31 factorial_valuation) replay exactly |
| D2.22 | yes | Generator excludes exact.tsv keys and canonical keys for the four added data families; remaining data families have no newly drawn matching function names; fresh_points_header_and_no_fixture_row checks exact.tsv again |
| D3.1 | yes | Fix R3-2: tests/sverif.rs::precision_matrix calls the 11 prec-taking APIs at prec 0, 1, the maximum, the maximum + 1 and u32::MAX for p = 2, 7, 1021; precisions 1 and the maximum are kept, the others give InvalidInput prec |
| D3.2 | yes | Fix R3-2: tests/sverif.rs::composite_prime_matrix loops p = 0, 1, 4, 6, 9 over the 22 p-taking APIs; each gives InvalidInput p, and the same calls succeed at p = 5 |
| D3.3 | yes | Fix R3-2: composite_prime_matrix also calls each p-taking API with an invalid p and a second invalid argument; p is reported first, and at p = 5 the second argument fails |
| D3.4 | yes | arith::bounds_and_prime_checks, extreme_powers_and_precision; expansion::zero_and_overflow; mutants valuation-limit regressions |
| D3.5 | yes | Fix R3-2: tests/sverif.rs::i128_extrema_matrix, unsigned_extrema_matrix, i64_extrema_matrix and i32_u32_extrema_matrix cross the minimum, zero and maximum of i128, i64, i32, u64 and u32 with every integer-taking API; each returns a value or its spec error and no call panics |
| D3.6 | yes | Fix R3-2: the same matrices and zero_value_matrix pass the integer 0 and the zero value O(5^3) to every integer- and value-taking API; the spec errors (valuation of 0, inverse of and division by zero, pow of zero at exponent <= 0) hold and no call panics |
| D3.7 | yes | tests/arith.rs::field_identities and extreme_powers_and_precision verify zero absolute precision |
| D3.8 | yes | tests/arith.rs::bounds_and_prime_checks covers all four binary arithmetic APIs; tests/hilbert.rs replay covers prime mismatch |
| D3.9 | yes | tests/logexp.rs::exponential_disc_boundary covers both convergence thresholds |
| D3.10 | yes | tests/mutants_1_roots_logexp.rs::binary_logarithm_ignores_sign and log replay cover binary sign units |
| D3.11 | yes | tests/roots.rs::low_binary_precision_and_zero and square_identities cover the binary and odd branches |
| D3.12 | yes | tests/sverif.rs::collection_edges_and_error_display explicitly checks r=2 for symbol, class and all three form APIs; r=3 succeeds |
| D3.13 | yes | collection_edges_and_error_display checks dimensions 0,1,2,3,4,5,8,9 |
| D3.14 | yes | tests/gamma.rs::precision_and_input_boundaries and gamma fixture replay cover cap, binary precision and large prime |
| D3.15 | yes | tests/factorial.rs exact replay covers block boundaries, u64::MAX and k errors |
| D3.16 | yes | tests/hensel.rs replay and unity_and_rejections cover degree, zero polynomial, large prime and output errors |
| D3.17 | yes | tests/general_hensel.rs replay includes e>2d boundaries and zero derivative; hensel replay rejects double roots |
| D3.18 | yes | tests/newton.rs replay plus mutants_2_hensel_modular capacity and collinearity regressions |
| D3.19 | yes | tests/expansion.rs replay includes short buffers, invalid digits, empty digits and valuation bounds |
| D3.20 | yes | collection_edges_and_error_display explicitly checks 0,1,64,65 values and short output; existing Mahler replay checks errors |
| D3.21 | yes | tests/nth_root.rs::extreme_exponents_and_input_errors and root_identities_and_square_agreement |
| D3.22 | yes | collection_edges_and_error_display obtains both public error variants and checks display text |
| D3.23 | yes | Not applicable: src API signatures and crate docs use integers only; no f32/f64 inputs |
| D3.24 | yes | wasm/tests/replay.mjs number validation checks reject noninteger/out-of-range numbers; integer C/Go surfaces have no floating input; Python conversion tests cover integer bounds |
| D4.1 | yes | tests/arith.rs::field_identities plus cancellation regressions verify cancellation and add commutativity; mul uses symmetric modular multiplication |
| D4.2 | yes | field_identities verifies division/product and inverse involution at capped precision |
| D4.3 | yes | field_identities loops m,k in -3..4 and compares exact powers |
| D4.4 | yes | Checklist now states the absolute precision rule of exp; test literal_relative_precision_claim passes. Earlier finding: a literal relative bound was false: exp(5 + O(5^3)) has relative precision 3 from input relative precision 2; no extra information is invented; F7 |
| D4.5 | yes | tests/general_hensel.rs::simple_lifts_agree_and_precision_truncates, tests/hensel.rs::polynomial_roots_and_precision, conversion and Teichmuller properties |
| D4.6 | yes | tests/expansion.rs::digit_roundtrip and rational_roundtrip |
| D4.7 | yes | tests/logexp.rs::logarithm_product, logarithm_exponential, exponential_sum, teichmuller_logarithm |
| D4.8 | yes | tests/gamma.rs::functional_equation and endpoints_and_reflection |
| D4.9 | yes | tests/factorial.rs::binomial_identities |
| D4.10 | yes | tests/valuation.rs::factorial_and_binomial; route S digit-sum and carry methods |
| D4.11 | yes | tests/valuation.rs::valuation_identities checks product and ultrametric relations |
| D4.12 | yes | tests/hilbert.rs::symmetry_and_negation, a_and_one_minus_a, bilinear_and_squares |
| D4.13 | yes | tests/hilbert.rs::square_class_is_a_class |
| D4.14 | yes | tests/roots.rs::square_identities; tests/nth_root.rs::root_identities_and_square_agreement |
| D4.15 | yes | tests/roots.rs::teichmuller_identities and tests/hensel.rs::unity_and_rejections |
| D4.16 | yes | tests/mahler.rs::roundtrip, degree_bounds_coefficients, binomial_gives_unit_vector, linearity |
| D4.17 | yes | tests/newton.rs::products_scaling_and_zero_roots |
| D4.18 | yes | tests/unit_power.rs::powers_roots_and_series and principal_unit_identities |
| D4.19 | yes | Every fresh replay now repeats the call and compares the entire Result; binding concurrent-details/thread tests compare serial results; source state is caller-owned |
| D4.20 | yes | tests/quadratic_form.rs::square_factors_permutations_and_isotropic_families and fresh hyperbolic forms |
| D5.1 | yes | capi/tests/replay.rs::oracle_replay directly replays all 20 mathematical exports formerly missing from C fixture coverage; constructors, helpers and errors have separate tests; F1 resolved |
| D5.2 | yes | capi/src/lib.rs call containment/error mapping and unit tests; capi/tests/smoke.c exercises valid/null/error codes; PANIC and UNKNOWN are internal defensive paths |
| D5.3 | yes | capi tests check optional detail, field names, unchanged outputs and null-before-conversion ordering |
| D5.4 | yes | Generated C header constants match MAX_MODULUS=2^62 and MAX_VALUATION=2^30; generator --check in gate |
| D5.5 | yes | wasm/tests/check-types.mjs compares declared and runtime Functions names; 46 spec functions, not the stale 49 |
| D5.6 | yes | wasm JS error-kind mapping and wasm/tests/replay.mjs invalid-input/NoValue checks |
| D5.7 | yes | go/gamma_test.go::TestEveryRustFunctionHasAGoFunction; go/padic_test.go::TestTypedErrors uses errors.Is for both sentinels |
| D5.8 | yes | go/cgo/padiccgo.go operations mirror pure Go API; TestAgreement and TestInvalidInputs check results and typed errors |
| D5.9 | yes | python test_surface and test_error_detail cover exports/version/exception mapping |
| D5.10 | yes | Recheck 3: fix R3-3 added go/cgo/padiccgo_test.go TestDataReplay (every file of tests/data) and TestFreshPointsReplay; go_cgo_data_replay_claim passes without `#[ignore]`, and the gate runs `go test -race ./...` in go |
| D5.11 | yes | Closed with F4: PLAN.md rows PYTHON-1 to -4 and WASM-1 to -5 are done and no binding is called later; plan_scope_claim passes |
| D5.12 | no | Recheck 4: Python and Go cgo replay 1450 fresh rows; pure Go replays 1418 and explicitly skips 32 padic_abs rows. C checks 1085 rows against core, skips 365 rows for 14 exported functions, and never reads the oracle result column. fresh_draw_every_surface_claim passes by checking file text only; it does not prove coverage. WASM evidence and capacity exceptions are recorded below; F6 remains open |
| D5.13 | yes | Existing surfaces and closed PLAN rows were used; no absent future surface was treated as missing |
| D6.1 | yes | check_fn_docs: 54 public functions, all required sections present; rustdoc warning check in gate; specs and module docs state input bounds |
| D6.2 | yes | Gate cargo doctests compile and execute public examples; check_fn_docs checks Examples sections |
| D6.3 | yes | Module precision rules and individual later-function docs state relative/absolute precision; integer-only results have no precision field |
| D6.4 | yes | src/lib.rs explicitly says every result exact and no floating point; no float function |
| D6.5 | yes | All citation records contain source, locator and read; unread books use missing; package locators name local oracle routes, not unread book pages |
| D6.6 | yes | Closed F5: PROVENANCE.md lists Mahler and Granville; citation_inventory_claim passes without `#[ignore]` |
| D6.7 | yes | Name scan of docs/c-api.md, wasm.md, go.md and python.md finds every function of its surface; error mapping sections exist |
| D6.8 | yes | Path scan of src, capi/src, wasm/src, go, python/ricemath_padic and docs: no concrete /home or /Users machine paths; only dod.md quotes the search patterns themselves; generated build outputs excluded |
| D6.9 | yes | tests/doc_examples.rs::readme_quick_start and readme_errors compile and pass |
| D7.1 | yes | tools/check_fixtures.py: 3 files match MANIFEST; additional tests/data headers name their generators; new draw written only by fresh_points.py |
| D7.2 | yes | Oracle import paths are Python integer/fraction generators only; no crate call; Rust fixture readers compare with external expected fields |
| D7.3 | yes | Fixture/replay comparisons are exact text/integer equality, no tolerance |
| D7.4 | yes | All ignored SVERIF proof tests have explicit finding/reason strings; lint standard checks prohibit allow attributes |
| D7.5 | yes | All 17 specs name existing replay/property test files; gate executes them with error rows |
| D7.6 | yes | Recheck 4: capi replay_exact passed for 4315 canonical data rows, 968 error rows and 26 function names, matching PLAN.md |
| D7.7 | yes | Checklist now excepts infallible functions; earlier finding: the literal every-function error-row claim failed for infallible neg (112 success, zero error rows); no erroneous runtime behavior implied; F7 |
| D7.8 | no | Recheck 4: full_mutation_run_claim fails when explicitly run. docs/mutants/2-hensel-modular.md still records an unfinished 367-mutant run: 131 tested, 105 caught, 0 missed, 24 timed out, 2 unviable. No new mutation output was supplied; F6 |
| D7.9 | no | Current-base full gate is not executed: the session rules reserve it for factory validation. Earlier green runs do not prove this base; F9 |
| D7.10 | yes | capi/tests/replay.rs directly replays all 20 mathematical exports named by F1 against generated oracle data, with separate constructor, helper and error tests; Go cgo coverage remains tracked under D5.10/F6 |

## Findings

Grades distinguish verification/documentation gaps (B) from incorrect mathematical results. No new C, D or F numerical defect was observed. A yes means the named executed checks and source inspection support the statement; it does not assert exhaustive enumeration. Proposed sample counts in dod.md are check recipes, and smaller fresh sample counts are disclosed above. Universal checks that lack the requested matrix are no, not silently treated as passing.

- F1 (closed by recheck 1: yes; evidence: test c_replay_function_coverage passes without `#[ignore]`; statements D7.10, D5.1): capi/tests/replay.rs has a separate generated-data replay test for each of the 20 mathematical exports named in the original finding, plus tests for new, zero, error_kind, error_kind_name and version. The original count of 21 was inconsistent with its list of 20 mathematical exports and five helpers. Successful results compare directly with tools/oracle-generated tests/data rows; constructors use tests/fixtures/exact.tsv. Invalid-input rows verify the encoded argument position and detail field; no-value rows verify RM_PADIC_NO_VALUE. Calls also run with null detail, and error outputs must remain untouched.
- F2 (grade B, resolved by this audit): the former 106 SKIPPED rows have each been assessed above. Unavailable upstream comparison input is reported as an unestablished claim (D1.12), not a successful comparison. No external source was fetched or read.
- F3 (closed by fix R2-1: yes; evidence: test root_export_claim passes without `#[ignore]`; statement D1.14; originally grade B): the root re-export list of src/lib.rs now names mahler_coefficients.
- F4 (closed by fix R2-2: yes; evidence: test plan_scope_claim passes without `#[ignore]`; statement D5.11; originally grade B): PLAN.md adjustment 6 lists Hilbert, Newton and Mahler as implemented, and the binding rows are done. The remaining part of D1.15 is F8.
- F5 (closed by fix R2-2: yes; evidence: test citation_inventory_claim passes without `#[ignore]`; statement D6.6; originally grade B): PROVENANCE.md lists Mahler and Granville.
- F6 (grade B, open in part, independently rechecked 2027-01-01): D1.12 remains an offline source limit: no approved upstream documentation inventory or read locators, and upstream_inventory_claim fails. D7.8 remains open: the recorded mutation run is incomplete and full_mutation_run_claim fails. D5.12 remains a replay-coverage gap: C skips 365 fresh rows for 14 functions that are exported, and checks core agreement rather than the oracle result column even for its 1085 executed rows; pure Go skips all 32 padic_abs rows despite the public PadicAbs function. Python and Go cgo each replay all 1450 fresh rows successfully. The boundary matrices, completed fresh-family coverage, and Go cgo data replay remain closed with passing tests. No numerical counterexample was observed. See the current reproduction table for commands and counts.
- F7 (closed, independently confirmed by literal_relative_precision_claim and report inspection in recheck 4; originally grade B): D4.4 states the absolute precision rule and D7.7 excepts infallible functions. exp at p=5, val=1, unit=1, prec=2 returns relative precision 3 with absolute precision still 3. neg is infallible, so no error fixture is required. The precision proof is active and passes; no arithmetic defect is implied.
- F8 (closed by fix R3-1: yes, confirmed in recheck 3; evidence: test plan_later_list_claim passes without `#[ignore]`; statement D1.15; originally grade B, new in recheck 2): PLAN.md line 53 calls square classes later work and line 57 calls roots that are not simple later work, but roots::square_class, roots_in_zp and hensel_lift_general are public. Ignored failing proof: plan_later_list_claim. Documentation only, not a numerical defect.

- F9 (grade B, current-base verification limit): D7.9 is unverified on this base. Session instructions prohibit running the full gate, so historical GATE GREEN results are retained as history only. The factory must run tools/gate.sh and confirm exit 0 and final line GATE GREEN. This is pending validation, not a demonstrated gate failure.

## Reproduction and limits

- Given the old generated draw, fresh_extended_families failed with zero roots_mod_p rows before the generator/replay additions.
- The current generated fresh draw has 1450 rows for 40 functions, seed 20261206. Its header records Python 3.14.4, mpmath 1.3.0, sympy none and upstream none. The draw was not rewritten in this recheck; tests consume the committed file.
- Generation calls only existing Python oracles. General Hensel uses Newton plus independent digit refinement; Mahler uses exact-fraction binomial sums; nth roots use exhaustive modular roots; quadratic isotropy uses primitive lifts for dimensions 1..3 and hyperbolic witnesses for larger forms. The quadratic determinant and Hasse values use the independent integer formulas. Successes are exact; no tolerance is used.
- `nice -n 10 cargo test --offline --locked -j 2 --test sverif`: active replay/boundary checks pass. Each fresh call is repeated for determinism. Each added family must have at least eight fresh points.
- `nice -n 10 cargo test --offline --locked -j 2 --test sverif -- --ignored`: in this recheck, exactly two proofs run and fail, full_mutation_run_claim and upstream_inventory_claim. Their failures confirm open claims and are not treated as passing checks.
- `python3 -I -c 'import mpmath; print(mpmath.__version__)'` succeeds with 1.3.0, so the fallback interpreter is unnecessary. An isolated importlib.util.find_spec check returns None for sympy. No fresh external route X ran; committed route-X fixtures remain replayable.
- The checklist's 49 function count is stale: tools/check_specs.py reports 46 implemented spec functions in 17 specs; check_fn_docs counts 54 public functions including Padic methods.
- Production code, specs, the canonical fixtures, their generators, and the task plan are unchanged. This audit records gaps instead of repairing out-of-scope library/documentation files.

## Grade

Recheck 1 (2026-12-06, base 3015430): F1 closed; F3, F4, F5, F6 and F7 stayed open at grade B. The gate then stopped at the Wine XLL harness, whose server directory was read-only.

Recheck 2 (2026-12-07, base a932838, after fix rows R2-1 to R2-4): tests/sverif.rs had no `#[ignore]` left at the base. `cargo test --offline --locked -j 2 --test sverif` ran 17 tests: 17 passed, 0 failed, 0 ignored. So F3 (root_export_claim), F4 (plan_scope_claim), F5 (citation_inventory_claim), F7 (literal_relative_precision_claim) and the fresh-draw part of F6 (complete_fresh_function_coverage) are closed with that evidence. A new check of PLAN.md against src found F8 (D1.15). The rest of F6 stays open. This row adds three ignored failing proofs: plan_later_list_claim, go_cgo_data_replay_claim and full_mutation_run_claim. With `-- --include-ignored`, 17 pass and those 3 fail. No statement is SKIPPED. D1.12 stays no: no upstream API inventory may be fetched or read under the source rules, so the owner must supply that input. No code outside tests/sverif.rs was changed.

Fix R3-1 (2026-12-07): PLAN.md adjustments 5 and 6 and the Later paragraph now name roots::square_class, hensel_lift_general and roots_in_zp as implemented; factoring over Z_p and extensions of Q_p stay later. plan_later_list_claim has no `#[ignore]` and passes, so F8 is closed and D1.15 is yes. Only PLAN.md, tests/sverif.rs and this report changed.

Recheck 3 (2026-12-07, base 3a2a4a2, after fix rows R3-1 to R3-4): tests/sverif.rs had one `#[ignore]` left, on full_mutation_run_claim. `cargo test --offline --locked -j 2 --test sverif` ran 26 tests: 26 passed, 0 failed, 1 ignored. With `-- --ignored`, full_mutation_run_claim fails because docs/mutants/2-hensel-modular.md still says "did not finish" (fix R3-4 tested 131 of 367 mutants: 105 caught, 0 missed, 24 timed out, 2 unviable). So D3.1, D3.2, D3.3, D3.5, D3.6 (fix R3-2) and D5.10 (fix R3-3) are yes, and F8 (fix R3-1) is closed. F6 stays open for D1.12 (no approved upstream API inventory), D5.12 (the fresh draw is replayed by Rust and Go cgo, not by C, WASM, Python and pure Go) and D7.8 (full mutation run). No statement is SKIPPED: the table has only yes and no; no check needed mpmath or a missing oracle module. No numerical defect was found. This row adds two ignored failing proofs for the open parts: fresh_draw_every_surface_claim (D5.12) and upstream_inventory_claim (D1.12); with `-- --ignored` all three ignored proofs fail, as expected. Follow-up rows R4-1 to R4-4 are in docs/sverif/followups.md.

## Independent recheck 4 (2027-01-01)

Audited supplied base: `95882bc60e58af442c7f48c6f33dc97cde8018e9`.
The launcher checkout head before edits was `d1a77eeaff8685d3d4ebddcc0811ba9ebdf98f4f`.
No implementation, task-plan, fixture, or generator change was made by this recheck.
Historical recheck paragraphs above describe their own bases; this section gives current observations.

| Check | Observed result |
|---|---|
| `nice -n 10 cargo test --offline --locked -j 2 --test sverif` | 28 passed, 0 failed, 2 ignored. Closed proofs F3/F4/F5/F7/F8, F6 boundary matrices and fresh-family checks passed. report_accounts_for_every_statement covers all 116 rows. |
| `nice -n 10 cargo test --offline --locked -j 2 --test sverif -- --ignored` | Exit 101: 0 passed, 2 failed, specifically full_mutation_run_claim and upstream_inventory_claim. These claims stay open. |
| `nice -n 10 cargo test --offline --locked -j 2 -p ricemath-padic-capi --test replay -- --nocapture` | 32 passed, 0 failed, including all oracle_replay tests for F1 and replay_fresh_points. Fresh replay: 1085 checked, 365 skipped. Canonical replay: 4315 rows including 968 errors. |
| `PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_PADIC_LIB="$PWD/target/release/libricemath_padic_capi.so" RICEMATH_PADIC_RESULTS="$PWD/target/wasm/fixture_results.tsv" nice -n 10 python3 -m pytest -q -s -p no:cacheprovider python/tests/test_replay.py -k fresh` | 1 passed, 3 deselected; 1450 fresh rows, no skips. |
| In go/: `nice -n 10 go test -p 2 -count=1 -v -run '^(TestReplayFreshPoints\|TestDataReplay\|TestFreshPointsReplay)$' -tags ricemath_capi ./...` | All selected tests passed. Pure Go: 1418 fresh rows, skipped padic_abs. Go cgo: 1450 fresh rows and all 9 tests/data files (2508 data rows) equal. |
| `node wasm/tests/replay.mjs target/wasm/padic.wasm target/wasm/fixture_results.tsv` | Exit 0: 6823 canonical fixture rows with equal bits; 1411 fresh rows, with the 39 capacity-only error rows of digits/newton_polygon skipped because the JS surface has no output-capacity argument. |
| `node wasm/tests/check-types.mjs target/wasm/padic.wasm` | 4 value exports and 49 function entries agree with padic.d.ts. |
| `python3 -I tools/check_fixtures.py` | 3 files match MANIFEST. |
| `python3 -I tools/check_specs.py` | 17 specs, 46 functions, 46 implemented, all consistent. |
| `python3 -I tools/bibliography.py --check` | 54 functions, 51 complete, 3 open citation gaps; no new citation claimed. |

C fresh replay source evidence: capi/tests/replay.rs::replay_fresh_points defines an
EXPORTED list of only 26 functions. Every one of its 14 skipped names has an export
in capi/include/ricemath_padic.h: factorial_unit (48 rows), form_discriminant (32),
hasse_invariant (32), hensel_lift_general (16), hilbert_symbol (20), is_isotropic (32),
is_nth_power (14), mahler_coefficients (16), mahler_values (16), newton_polygon (40),
nth_root (14), nth_root_count (26), roots_in_zp (39), unit_power (20).
The fresh Row retains function/case/p/args/error only; run/compare derives the expected
value from core and does not read the oracle result in column 5. This is binding/core
agreement, not independent fresh-oracle equality. F1's separate oracle_replay tests
remain valid and passed; they do not close this fresh-draw gap.

Pure Go source evidence: go/replay_test.go::freshCall explicitly returns false for
padic_abs, while go/valuation.go exposes PadicAbs. The 32 skipped rows therefore
cannot be justified by a missing export. The source-presence SVERIF proof
fresh_draw_every_surface_claim passes but cannot close either of these coverage gaps.

WASM reproduction prerequisites, run sequentially before the Node replay:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-padic-capi -p ricemath-padic-wasm
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-padic-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_padic_wasm.wasm target/wasm/padic.wasm
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-padic-wasm --example fixture_results > target/wasm/fixture_results.tsv
```

All these prerequisites completed successfully. An initial Node replay was started
before its fixture-results producer completed, so it read an incomplete file and
reported missing functions. That invocation is invalid evidence. The sequential
rerun above passed after the producer exited 0. None of the 39 fresh skips is a
missing export: each skipped row expects InvalidInput:out, a caller-buffer error
that the JS interface cannot express. This qualifies the full-row replay claim;
it does not establish an incorrect mathematical result.

The `mw-test` wrapper was attempted first. It constructed unsupported Cargo arguments
(`test` or `--collect-only`); focused commands above were run directly instead.
No logfile was used as evidence. No upstream documentation or source was fetched.

The lowest grade of the open findings (F6 and the current-base gate evidence limit F9) is B.

Current-base gate validation is pending at the factory. The session explicitly forbids a whole-gate run; focused checks below do not establish D7.9.

SVERIF: B 2027-01-01 95882bc60e58af442c7f48c6f33dc97cde8018e9
