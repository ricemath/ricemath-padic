# Open findings after independent recheck 4

Rechecked 2027-01-01 against supplied base
`95882bc60e58af442c7f48c6f33dc97cde8018e9`.
Grade B remains justified by F6. Repairs were tested, not accepted from their status text.

## F6 / D7.8: finish the recorded mutation run (grade B)

Existing row: SVERIF-FIX-R4-1-FULL-MUTATION-RUN.
The report docs/mutants/2-hensel-modular.md still says the 367-mutant run did not
finish: 131 tested, 105 caught, 0 missed, 24 timed out, 2 unviable.
Explicitly running tests/sverif.rs::full_mutation_run_claim fails.
A completed run must account for every mutant, explain survivors, and distinguish
unbounded mutant loops from slow tests by rerunning time-outs where needed.
Do not remove the ignore or declare success from the partial counts.
This recheck did not run a long mutation job.

## F6 / D5.12: finish C fresh replay (grade B)

Existing row SVERIF-FIX-R4-2-C-WASM-FRESH-REPLAY is only partly repaired.
C's replay_fresh_points passes for 1085 rows but skips 365 rows for 14 functions
that are exported in capi/include/ricemath_padic.h. The report lists each function
and row count. Its Row omits the oracle result column, and run/compare checks the
core result instead. Complete exported-function coverage and compare C results and
errors directly with the independent fresh draw, rather than using core as the
expected-value source. Retain null-detail and unchanged-output checks.
WASM replay passes for 1411 fresh rows and 6823 canonical rows; its 39 skipped
rows are InvalidInput:out capacity errors that the JS surface cannot express.
No mathematical WASM mismatch was found.
The existing fresh_draw_every_surface_claim checks source text only and is not
sufficient proof. F1's canonical oracle replay remains closed and passed separately.

## F6 / D5.12: finish pure Go fresh replay (grade B)

Existing row SVERIF-FIX-R4-3-PY-GO-FRESH-REPLAY is only partly repaired.
Python test_fresh_points_replay passes for all 1450 rows with no skips.
Go cgo TestFreshPointsReplay passes for all 1450 rows; TestDataReplay also passes
for all 9 tests/data files. Pure Go TestReplayFreshPoints passes for 1418 rows but
freshCall explicitly skips all 32 padic_abs rows, despite the public PadicAbs API.
Add exact replay of these rows. A passing test that reports this skip does not
prove the exported-function coverage claim.

## F6 / D1.12: upstream inventory source limit (grade B)

Existing row: SVERIF-FIX-R4-4-UPSTREAM-INVENTORY.
docs/sverif/upstream.md is absent and upstream_inventory_claim fails when run.
No licence-checked, approved upstream documentation inventory with read citation
locators is available in the supplied offline inputs. Obtain permitted, pinned
published documentation, check its licence before reading, and map each upstream
public function to implemented scope or later work. Do not use denylisted code,
unread book text, or invented locators. This is an offline evidence limit;
it does not establish that all upstream documentation is prohibited.

## F9 / D7.9: factory gate evidence pending (grade B verification limit)

The session forbids tools/gate.sh and whole-gate commands. Historical green runs
prove their own bases only. The factory must run tools/gate.sh on the completed
head and confirm exit 0 with final line GATE GREEN. Focused checks in report.md
passed except the two deliberately executed open-claim proofs, which failed as
expected. This needs factory validation, not a library change.
