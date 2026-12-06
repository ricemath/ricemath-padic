KEY_TAIL: SVERIF-FIX-1-C-REPLAY-COVERAGE
TITLE: Padic SVERIF fix 1: replay every function of the C library in capi/tests/replay.rs
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md: capi/tests/replay.rs does not replay 21 functions that capi/tests/smoke.c calls once. Add one replay test per missing function, driven by the oracle generators of tools/oracle and tests/data, and a test of each error kind. The files it may change: capi/tests/replay.rs and capi/tests/smoke.c. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the C library, when capi/tests/replay.rs runs, then each of the 21 functions of F1 is replayed with at least one oracle row.
2. Given a call with an invalid argument, when the replay runs, then the C code is RM_PADIC_INVALID_INPUT and the detail names the argument.
3. Given a call with no value, when the replay runs, then the C code is RM_PADIC_NO_VALUE.

KEY_TAIL: SVERIF-FIX-2-CHECK-SKIPPED-STATEMENTS
TITLE: Padic SVERIF fix 2: check the statements that SVERIF-2 left as SKIPPED
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md: the statements with result SKIPPED were not checked. Check them, update the table, and add a failing `#[ignore = "SVERIF F<n>: ..."]` test in tests/sverif.rs for each new finding of grade C, D or F. The files it may change: docs/sverif/report.md, tests/sverif.rs and tools/sverif/fresh_points.py. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given docs/sverif/report.md, when it is read, then no statement of D1 to D7 has the result SKIPPED unless a tool is missing, and the reason is written.
2. Given a statement that fails, when the report is read, then it has a finding with one proof and an ignored test that fails today.
3. Given the Hensel, Mahler, nth root and quadratic form functions, when fresh_points.py runs, then tests/sverif/generated/fresh_points.tsv holds fresh points for them and tests/sverif.rs replays them.
