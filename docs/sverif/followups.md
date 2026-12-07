KEY_TAIL: SVERIF-FIX-R3-1-PLAN-LATER-LIST
TITLE: Padic SVERIF fix R3-1: remove implemented functions from the PLAN.md later list
SIZE: m
DEPENDS_ON: none
TEXT: Finding F8 of docs/sverif/report.md (D1.15): PLAN.md still calls square classes and roots that are not simple later work, but roots::square_class, roots_in_zp and hensel_lift_general are public. It turns on the ignored test plan_later_list_claim in tests/sverif.rs. Files it may change: PLAN.md, tests/sverif.rs. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given PLAN.md, when adjustment 6 and the Later paragraph are read, then they do not call square classes or roots that are not simple later work.
2. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then plan_later_list_claim has no `#[ignore]` and passes.
3. Given PLAN.md, when it is read, then the functions that are not implemented (factoring over Z_p, extensions of Q_p) are still later work.

KEY_TAIL: SVERIF-FIX-R3-2-BOUNDARY-MATRICES
TITLE: Padic SVERIF fix R3-2: boundary matrices for precision, prime, integer and zero inputs
SIZE: m
DEPENDS_ON: none
TEXT: Finding F6 of docs/sverif/report.md (D3.1, D3.2, D3.3, D3.5, D3.6): there is no per-API matrix for every applicable prec argument, the four composite moduli over every p-taking API, two invalid arguments, integer extrema and zero. Add tests that loop the public APIs over these values and compare with the error and value rules of the specs. Files it may change: tests/sverif.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public API with a prec argument, when it is called with prec 0, 1 and the maximum, then the result obeys the precision rule of its spec, in a test of tests/sverif.rs.
2. Given each public API with a p argument, when it is called with p = 1, 4, 6 and 9, then it returns the invalid-input error.
3. Given each public API with an integer argument, when it is called with the minimum and maximum of the integer type and with zero, then it returns a value or the error of its spec and does not panic.
4. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then each new test passes in under 5 seconds.

KEY_TAIL: SVERIF-FIX-R3-3-GO-CGO-DATA-REPLAY
TITLE: Padic SVERIF fix R3-3: Go cgo replay of tests/data and of the fresh draw
SIZE: m
DEPENDS_ON: none
TEXT: Finding F6 of docs/sverif/report.md (D5.10, D5.12): go/cgo TestAgreement reads tests/fixtures/exact.tsv only, and no shared fresh input is replayed by all six surfaces. It turns on the ignored test go_cgo_data_replay_claim in tests/sverif.rs. Files it may change: go/cgo/padiccgo_test.go, tests/sverif.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given go/cgo/padiccgo_test.go, when `go test` runs in go/cgo, then it replays every file of tests/data with exact equality.
2. Given tests/sverif/generated/fresh_points.tsv, when the Go cgo tests run, then they replay its rows with exact equality.
3. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then go_cgo_data_replay_claim has no `#[ignore]` and passes.

KEY_TAIL: SVERIF-FIX-R3-4-FULL-MUTATION-RUN
TITLE: Padic SVERIF fix R3-4: finish the full mutation run of the hensel and modular modules
SIZE: m
DEPENDS_ON: none
TEXT: Finding F6 of docs/sverif/report.md (D7.8): docs/mutants/2-hensel-modular.md says the full 367-mutant run did not finish. Run the mutation tool to the end, kill or explain each survivor, and record the result. It turns on the ignored test full_mutation_run_claim in tests/sverif.rs. Files it may change: docs/mutants/2-hensel-modular.md, tests/sverif.rs, tests/mutants_2_hensel_modular.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given docs/mutants/2-hensel-modular.md, when it is read, then it records a finished run with the counts of caught, missed and timed-out mutants.
2. Given each missed mutant, when the report is read, then it names a new killing test or an equivalence reason.
3. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then full_mutation_run_claim has no `#[ignore]` and passes.
