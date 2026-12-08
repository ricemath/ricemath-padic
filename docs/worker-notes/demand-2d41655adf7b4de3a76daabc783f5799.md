# Worker notes: PADIC-MUTANTS-6-ROOTS-LOGEXP-HENSEL

Plan: read AGENTS.md, src/roots.rs, src/logexp.rs, src/hensel.rs; write tests in
tests/mutants_6_roots_logexp.rs that kill the 39 MISSED mutants (values from exact math only);
document equivalent and TIMEOUT mutants in docs/mutants/6-roots-logexp.md; run tests and tools/gate.sh.
Tests only: no change to src/ outside #[cfg(test)].

- start: reading AGENTS.md and the three source files.
