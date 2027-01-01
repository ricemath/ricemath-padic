KEY_TAIL: SVERIF-FIX-R4-1-FULL-MUTATION-RUN
TITLE: Padic SVERIF fix R4-1: finish the full mutation run of the hensel and modular modules in shards
SIZE: m
DEPENDS_ON: none
TEXT: Finding F6 of docs/sverif/report.md (D7.8): docs/mutants/2-hensel-modular.md says the full 367-mutant run did not finish; fix R3-4 stopped at 131 of 367 mutants (105 caught, 0 missed, 24 timed out, 2 unviable). Run the remaining mutants in shards (`--shard k/4`) with a larger `--timeout`, kill or explain each missed mutant, and record the counts. It turns on the ignored test full_mutation_run_claim in tests/sverif.rs. Files it may change: docs/mutants/2-hensel-modular.md, tests/sverif.rs, tests/mutants_2_hensel_modular.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given docs/mutants/2-hensel-modular.md, when it is read, then it records a finished run of all 367 mutants with the counts of caught, missed, timed-out and unviable mutants.
2. Given each missed mutant, when the report is read, then it names a new killing test or an equivalence reason.
3. Given each timed-out mutant, when the report is read, then it names the loop without a limit or a rerun with a larger time-out that catches it.
4. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then full_mutation_run_claim has no `#[ignore]` and passes.

KEY_TAIL: SVERIF-FIX-R4-2-C-WASM-FRESH-REPLAY
TITLE: Padic SVERIF fix R4-2: C and WASM replay of the fresh draw
SIZE: m
DEPENDS_ON: none
TEXT: Finding F6 of docs/sverif/report.md (D5.12): tests/sverif/generated/fresh_points.tsv is replayed by Rust and Go cgo only. Add a replay of its rows to the C API tests and the WASM tests with exact equality. It is the first half of the ignored test fresh_draw_every_surface_claim in tests/sverif.rs. Files it may change: capi/tests/replay.rs, wasm/tests/replay.mjs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given capi/tests/replay.rs, when `cargo test --offline -p ricemath-padic-capi` runs, then it replays every row of fresh_points.tsv whose function has a C export, with exact equality.
2. Given wasm/tests/replay.mjs, when the gate runs it, then it replays every row of fresh_points.tsv whose function has a WASM export, with exact equality.
3. Given a fresh row of a function with no export on the surface, when the replay reads it, then the test names the function in a list of skipped functions and does not fail.

KEY_TAIL: SVERIF-FIX-R4-3-PY-GO-FRESH-REPLAY
TITLE: Padic SVERIF fix R4-3: Python and pure Go replay of the fresh draw
SIZE: m
DEPENDS_ON: none
TEXT: Finding F6 of docs/sverif/report.md (D5.12): the Python binding and the pure Go package do not replay tests/sverif/generated/fresh_points.tsv. Add a replay of its rows to python/tests/test_replay.py and go/replay_test.go with exact equality. With fix R4-2 it turns on the ignored test fresh_draw_every_surface_claim in tests/sverif.rs. Files it may change: python/tests/test_replay.py, go/replay_test.go, tests/sverif.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given python/tests/test_replay.py, when the gate runs the Python tests, then they replay every row of fresh_points.tsv whose function has a Python export, with exact equality.
2. Given go/replay_test.go, when `go test ./...` runs in go, then it replays every row of fresh_points.tsv whose function has a pure Go function, with exact equality.
3. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs after fix R4-2, then fresh_draw_every_surface_claim has no `#[ignore]` and passes.

KEY_TAIL: SVERIF-FIX-R4-4-UPSTREAM-INVENTORY
TITLE: Padic SVERIF fix R4-4: inventory of the upstream API and overlap table
SIZE: m
DEPENDS_ON: none
TEXT: Finding F6 of docs/sverif/report.md (D1.12): there is no approved upstream API inventory, so the overlap with the upstream crates cannot be established. Write docs/sverif/upstream.md with an Overlap table that lists each upstream public function from its published documentation, with a citation locator that was read, and the matching function of this crate or none. Do not read or copy upstream source code. It turns on the ignored test upstream_inventory_claim in tests/sverif.rs. Files it may change: docs/sverif/upstream.md, tests/sverif.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given docs/sverif/upstream.md, when it is read, then it has a section Overlap with one row per upstream public function and its matching function or none.
2. Given each row of the Overlap table, when it is read, then it has a citation locator of documentation that was read.
3. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then upstream_inventory_claim has no `#[ignore]` and passes.

## Status after SVERIF-FIX-OPEN-FINDINGS (offline run, no mutation run, no fetch)

- SVERIF-FIX-R4-1-FULL-MUTATION-RUN: open. It needs a long `cargo-mutants --shard k/4` run with a larger `--timeout` on docs/mutants/2-hensel-modular.md; this run is offline and has no such run. `full_mutation_run_claim` stays `#[ignore]`.
- SVERIF-FIX-R4-2-C-WASM-FRESH-REPLAY: repaired. C: `cargo test --offline -p ricemath-padic-capi --test replay replay_fresh_points` replays 1085 rows of fresh_points.tsv with exact equality and prints the skipped functions (no entry in the C row table). WASM: `node wasm/tests/replay.mjs target/wasm/padic.wasm target/wasm/fixture_results.tsv` replays 1411 fresh rows with exact text equality; `digits` and `newton_polygon` rows that expect a too-small `out` are listed as skipped, because the module has no output capacity.
- SVERIF-FIX-R4-3-PY-GO-FRESH-REPLAY: repaired. Python: `test_fresh_points_replay` in python/tests/test_replay.py replays 1450 rows (`python3 -m pytest python/tests/test_replay.py -k fresh`). Go: `go test -run TestReplayFreshPoints` in go/ replays 1418 rows; `padic_abs` is listed as skipped because the pure Go package has no such function. `fresh_draw_every_surface_claim` in tests/sverif.rs has no `#[ignore]` now and passes.
- SVERIF-FIX-R4-4-UPSTREAM-INVENTORY: open, cannot be closed here. It needs upstream published documentation with citation locators that were read; this run is offline and must not invent them. `upstream_inventory_claim` stays `#[ignore]`.
