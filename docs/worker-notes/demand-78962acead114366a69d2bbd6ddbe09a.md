Plan: Ada test units Fixture_Reader (tsv reader, as go/internal/fixture) and Replay (rules of tests/common) in ada/tests/src, with AUnit tests.
Finding: PLAN.md line 42 says no Float trait and no libm; Cargo.lock has no libm. No libm function exists to port, so criterion 2 has no subject.
I do not invent a port. I report this in the final message as PARTIAL.
