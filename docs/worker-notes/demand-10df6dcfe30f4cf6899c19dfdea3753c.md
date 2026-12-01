# Worker notes: PADIC-ROOT-RE-EXPORTS-AND-VALIDATION-REPORT

Plan: add root `pub use` lines and doc test in src/lib.rs; write examples/validation_report.rs reusing
tests/common and the replay closures of tests/<module>.rs; generate docs/validation-report.json; add gate step.
- start: read AGENTS.md, lib.rs, gate.sh; next read test files and common helper.
- wrote example, re-exports, doc test, gate step. A direct cargo call needed approval, so only tools/gate.sh is used.
- gate named 4 lints on `mod common;` (no expect_used fires); baseline count is 4, not 1 (check_lints counts names).
- `cargo` is not on the shell PATH: report file saved from the output of the gate's diff step; gate then green.
- changed-`o` proof: unit test in the example, run by a second line of the report gate step (in-memory copy).
  It gives one "unfulfilled expectation: dead_code" warning in that test build only.
- last: final gate run, then commit.
