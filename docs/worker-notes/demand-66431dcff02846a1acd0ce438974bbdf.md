Implement the Go foundation row: module, typed errors, shared fixture reader, lint configuration, and gate steps.
Read PLAN.md and repository rules first; keep existing gate steps and fixture files unchanged.
Write Go tests before implementation and verify the initial failure, then run focused tests and the full gate.
Record elapsed Go gate time here for the launcher commit; git metadata is read-only in this session.
Tests written first and observed failing because go/ has no module; implementation now adds the dependency-free module, errors, reader, and lint configuration.
