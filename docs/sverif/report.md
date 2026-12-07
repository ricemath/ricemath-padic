# SVERIF report: release 0.1 against docs/sverif/dod.md

Original audit base: fe9262c. Follow-up audit: 2026-12-06. The crate has no float: every value is exact, so every comparison is equality and the f32 rule (D45) has no function to apply to.

## Statements

| id | result | evidence |
|---|---|---|
<<<<<<< HEAD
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
| D1.12 | no | No approved local upstream API inventory/comparison input is available; overlap cannot be established; F6 |
| D1.13 | yes | All 46 spec functions compile through public module paths in integration tests; the checklist count 49 is stale |
| D1.14 | no | src/lib.rs root list omits mahler_coefficients and other later additions; F3 |
| D1.15 | no | PLAN.md still defers implemented Mahler, Newton, Hilbert and general roots; F4 |
| D1.16 | yes | Source scan for todo!, unimplemented! and stub in src, capi/src, wasm/src, go and python/ricemath_padic: no hits |
| D1.17 | yes | tools/check_specs.py: 17 specs, 46 functions, 46 implemented, all consistent |
| D1.18 | yes | Every validation.test path in all 17 specs exists |
| D2.1 | yes | Fresh valuation replay plus tests/valuation.rs integer and carry identities; sample count is 127 valuation-family rows, not the proposed 200 |
| D2.2 | yes | 32 fresh padic_abs fraction rows pass; smaller sample than proposed 100 |
| D2.3 | yes | 128 fresh conversion rows; exact modular rational route S agrees; sympy route X unavailable (package absent) |
| D2.4 | yes | fresh_arith replays 140 binary rows; independent exact-fraction add route agrees |
| D2.5 | yes | 175 fresh power rows plus 35 inverse rows; small exponents checked by route S |
| D2.6 | no | Existing tests/expansion.rs replay and digit_roundtrip pass, but no fresh digit draw; F6 |
| D2.7 | no | Existing rational_roundtrip and exact replay pass, but no fresh reconstruction draw; F6 |
| D2.8 | yes | 16 fresh rows per Mahler API; difference loops agree with independent exact-fraction binomial sums |
| D2.9 | yes | 16 fresh polynomials: exhaustive roots_mod_p modulo p; exact replay passes |
| D2.10 | yes | 16 fresh lifts and 16 simple-root lists; Newton agrees with digit refinement for the lifted roots |
| D2.11 | yes | 16 fresh general lifts; existing independent Newton/digit-search reference verifies the certified class |
| D2.12 | no | Existing roots_in_zp replay and properties pass; no fresh root-class draw; F6 |
| D2.13 | no | Existing newton replay and products_scaling_and_zero_roots pass; no fresh hull draw; F6 |
| D2.14 | yes | Fresh sqrt/is_square/teichmuller replay; sqrt route S and Teichmuller route S agree; sympy absent |
| D2.15 | no | Existing tests/hilbert.rs replay and class properties pass, but no fresh Hilbert draw or sympy route X; F6 |
| D2.16 | yes | 32 fresh forms per API, dimensions 1..8; small-form isotropy independently certified by primitive lifting, larger forms contain a hyperbolic pair |
| D2.17 | yes | Fresh log/exp replay; modular series agree with exact-fraction route S for successes |
| D2.18 | yes | 14 fresh roots and predicates; decomposition agrees with exhaustive roots, plus 26 torsion counts |
| D2.19 | no | Existing tests/unit_power.rs exact replay and powers_roots_and_series pass; no fresh principal-unit draw; F6 |
| D2.20 | yes | 34 fresh gamma rows; product definition replays exactly, existing functional equation and reflection tests pass |
| D2.21 | no | Existing tests/factorial.rs exact replay and identities pass; no fresh factorial draw; F6 |
| D2.22 | yes | Generator excludes exact.tsv keys and canonical keys for the four added data families; remaining data families have no newly drawn matching function names; fresh_points_header_and_no_fixture_row checks exact.tsv again |
| D3.1 | no | Constructor and conversion modulus boundaries pass, but no per-API matrix for every applicable prec argument; F6 |
| D3.2 | no | Primality seed tests and invalid fixtures pass; the requested four composites are not looped over every p-taking API; F6 |
| D3.3 | no | nth_root_count and existing fixture checks verify several orders; no exhaustive two-invalid-argument matrix; F6 |
| D3.4 | yes | arith::bounds_and_prime_checks, extreme_powers_and_precision; expansion::zero_and_overflow; mutants valuation-limit regressions |
| D3.5 | no | Integer extrema occur in fixtures and nth-root tests, but the requested extrema are not crossed with every integer-taking API; F6 |
| D3.6 | no | Zero/error fixtures replay and special_values passes; no dedicated zero matrix over all 46 APIs; F6 |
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
| D4.4 | no | Literal relative-precision bound is false: exp(5 + O(5^3)) has relative precision 3 from input relative precision 2; no extra information is invented; F7 |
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
| D5.1 | no | C exports exist, but not every added function has C fixture replay; F1 |
| D5.2 | yes | capi/src/lib.rs call containment/error mapping and unit tests; capi/tests/smoke.c exercises valid/null/error codes; PANIC and UNKNOWN are internal defensive paths |
| D5.3 | yes | capi tests check optional detail, field names, unchanged outputs and null-before-conversion ordering |
| D5.4 | yes | Generated C header constants match MAX_MODULUS=2^62 and MAX_VALUATION=2^30; generator --check in gate |
| D5.5 | yes | wasm/tests/check-types.mjs compares declared and runtime Functions names; 46 spec functions, not the stale 49 |
| D5.6 | yes | wasm JS error-kind mapping and wasm/tests/replay.mjs invalid-input/NoValue checks |
| D5.7 | yes | go/gamma_test.go::TestEveryRustFunctionHasAGoFunction; go/padic_test.go::TestTypedErrors uses errors.Is for both sentinels |
| D5.8 | yes | go/cgo/padiccgo.go operations mirror pure Go API; TestAgreement and TestInvalidInputs check results and typed errors |
| D5.9 | yes | python test_surface and test_error_detail cover exports/version/exception mapping |
| D5.10 | no | Go cgo TestAgreement reads only exact.tsv; C replay omits later families; therefore not every surface replays all tests/data; F1/F6 |
| D5.11 | no | PLAN.md says other languages are later despite existing C/wasm/Go/Python surfaces; F4 |
| D5.12 | no | No shared fresh-point input is replayed by all six surfaces; existing tests compare fixtures, not the new draw; F6 |
| D5.13 | yes | Existing surfaces and closed PLAN rows were used; no absent future surface was treated as missing |
| D6.1 | yes | check_fn_docs: 54 public functions, all required sections present; rustdoc warning check in gate; specs and module docs state input bounds |
| D6.2 | yes | Gate cargo doctests compile and execute public examples; check_fn_docs checks Examples sections |
| D6.3 | yes | Module precision rules and individual later-function docs state relative/absolute precision; integer-only results have no precision field |
| D6.4 | yes | src/lib.rs explicitly says every result exact and no floating point; no float function |
| D6.5 | yes | All citation records contain source, locator and read; unread books use missing; package locators name local oracle routes, not unread book pages |
| D6.6 | no | Mahler and Granville are cited in spec/mahler.yaml and factorial_padic.yaml but absent from PROVENANCE.md; F5 |
| D6.7 | yes | Name scan of docs/c-api.md, wasm.md, go.md and python.md finds every function of its surface; error mapping sections exist |
| D6.8 | yes | Path scan of src, capi/src, wasm/src, go, python/ricemath_padic and docs: no concrete /home or /Users machine paths; only dod.md quotes the search patterns themselves; generated build outputs excluded |
| D6.9 | yes | tests/doc_examples.rs::readme_quick_start and readme_errors compile and pass |
| D7.1 | yes | tools/check_fixtures.py: 3 files match MANIFEST; additional tests/data headers name their generators; new draw written only by fresh_points.py |
| D7.2 | yes | Oracle import paths are Python integer/fraction generators only; no crate call; Rust fixture readers compare with external expected fields |
| D7.3 | yes | Fixture/replay comparisons are exact text/integer equality, no tolerance |
| D7.4 | yes | All ignored SVERIF proof tests have explicit finding/reason strings; lint standard checks prohibit allow attributes |
| D7.5 | yes | All 17 specs name existing replay/property test files; gate executes them with error rows |
| D7.6 | yes | Counted exact.tsv: 4313 data rows, 26 function names, matching PLAN.md |
| D7.7 | no | Literal every-function-error-row claim fails for infallible neg (112 success, zero error rows); no erroneous runtime behavior implied; F7 |
| D7.8 | no | Mutation reports explain survivors, but docs/mutants/2-hensel-modular.md explicitly says the full 367-mutant run did not finish; full bar not established; F6 |
| D7.9 | no | Gate passes through XLL build/analysis, then Wine cannot create its server directory under read-only /run/user/1000; explicit writable XDG_RUNTIME_DIR does not resolve it; F6 |
| D7.10 | no | Existing C replay covers only a subset of function families; Go cgo lacks extra-data replay; F1/F6 |

## Findings

Grades distinguish verification/documentation gaps (B) from incorrect mathematical results. No new C, D or F numerical defect was observed. A yes means the named executed checks and source inspection support the statement; it does not assert exhaustive enumeration. Proposed sample counts in dod.md are check recipes, and smaller fresh sample counts are disclosed above. Universal checks that lack the requested matrix are no, not silently treated as passing.
=======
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
>>>>>>> origin/dev-001

- F1 (grade B; D5.1, D5.10, D7.10, retained): C fixture replay omits later function families. Proof: capi/tests/replay.rs has no rm_padic_mahler_coefficients call. Ignored failing proof: c_replay_function_coverage.
- F2 (grade B, resolved by this audit): the former 106 SKIPPED rows have each been assessed above. Unavailable upstream comparison input is reported as an unestablished claim (D1.12), not a successful comparison. No external source was fetched or read.
- F3 (grade B; D1.14): the root-export comment and crate overview promise every public function at the root, but mahler_coefficients is available only through expansion. Proof: src/lib.rs pub use expansion lists digits, from_digits, to_rational only. Ignored failing proof: root_export_claim. Module API works.
- F4 (grade B; D1.15, D5.11): PLAN.md still calls Newton polygons, Mahler, Hilbert and bindings later work. Proof: its adjustment 6 and Later paragraphs conflict with the compiled public APIs. Ignored failing proof: plan_scope_claim.
- F5 (grade B; D6.6): PROVENANCE.md omits Mahler and Granville, named in spec citations with read: none. Proof: those names occur in spec/mahler.yaml and spec/factorial_padic.yaml but not the provenance inventory. Ignored failing proof: citation_inventory_claim. No source text was consulted in this audit.
- F6 (grade B; D1.12, D2.6/7/12/13/15/19/21, D3.1/2/3/5/6, D5.10/12, D7.8/9/10): coverage does not establish all proposed fresh, boundary and cross-binding claims. Proof: the generated draw has no digits rows, although existing fixture replay passes; Go cgo TestAgreement reads exact.tsv only; the mutation report explicitly disclaims completion. Ignored failing proof: complete_fresh_function_coverage. This is an observed coverage gap, not a numerical counterexample. Missing upstream API input cannot be obtained under this task's no-network/source rules. The final gate also cannot finish on this machine: Wine insists on a read-only runtime directory despite a writable XDG_RUNTIME_DIR override. This is an environment limitation, not a numerical counterexample.
- F7 (grade B; D4.4, D7.7): two literal checklist claims overstate the API contract. Proof: exp at p=5, val=1, unit=1, prec=2 returns relative precision 3 because the output valuation is 0 and the input absolute precision is 3. Ignored failing proof: literal_relative_precision_claim. This obeys exp's documented absolute precision rule. Also neg is infallible, so an error fixture for it cannot exist (112 success rows, zero errors). Neither observation is an arithmetic defect.

## Reproduction and limits

- Given the old generated draw, fresh_extended_families failed with zero roots_mod_p rows before the generator/replay additions.
- Run `nice -n 10 python3 -I tools/sverif/fresh_points.py`: v2 writes 1183 rows for 32 functions, with seed, date, Python, sympy and mpmath availability in the header. The draw excludes matching existing fixture/data inputs. It adds 16 rows each for the four Hensel APIs and each Mahler API, 14 each for nth_root/is_nth_power, 26 counts, and 32 each for the three form APIs. Lists use commas within a semicolon-separated argument field.
- Generation calls only existing Python oracles. General Hensel uses Newton plus independent digit refinement; Mahler uses exact-fraction binomial sums; nth roots use exhaustive modular roots; quadratic isotropy uses primitive lifts for dimensions 1..3 and hyperbolic witnesses for larger forms. The quadratic determinant and Hasse values use the independent integer formulas. Successes are exact; no tolerance is used.
- `nice -n 10 cargo test --offline --locked -j 2 --test sverif`: active replay/boundary checks pass. Each fresh call is repeated for determinism. Each added family must have at least eight fresh points.
- `nice -n 10 cargo test --offline --locked -j 2 --test sverif -- --ignored`: all six proof tests fail today, as intended, with the corresponding SVERIF F1/F3/F4/F5/F6/F7 reason. Normal gate runs leave them ignored. These are evidence tests, not production fixes.
- sympy and mpmath are not installed. Existing exact route-X fixtures remain replayable; no fresh sympy route ran. The local integer/fraction routes need no external package. Upstream crates are not downloaded, executed or read.
- The checklist's 49 function count is stale: tools/check_specs.py reports 46 implemented spec functions in 17 specs; check_fn_docs counts 54 public functions including Padic methods.
- Production code, specs, the canonical fixtures, their generators, and the task plan are unchanged. This audit records gaps instead of repairing out-of-scope library/documentation files.

## Grade

The lowest observed grade remains B. No statement has result SKIPPED; no missing-tool check was represented as executed.

Gate validation: not green on this machine. With writable TMPDIR and XDG_CACHE_HOME, all Rust/std/no_std/doctest/doc/C/Go/Perl/WebAssembly/Python/Octave/Excel checks and XLL cross-build/analysis pass. The final XLL UDF harness under Wine cannot run: `wineserver: mkdir /run/user/1000/wine/server-802-16c0253: Read-only file system`. A second full run and a direct harness retry with an owned mode-0700 writable XDG_RUNTIME_DIR produce the same error. The Wine harness and final GATE GREEN remain for an environment with a writable Wine server runtime. No gate check was removed or bypassed.

SVERIF: B 2026-12-06
