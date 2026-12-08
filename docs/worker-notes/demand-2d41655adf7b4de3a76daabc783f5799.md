# Worker notes: PADIC-MUTANTS-6-ROOTS-LOGEXP-HENSEL

Plan: read AGENTS.md, src/roots.rs, src/logexp.rs, src/hensel.rs; write tests in
tests/mutants_6_roots_logexp.rs that kill the 39 MISSED mutants (values from exact math only);
document equivalent and TIMEOUT mutants in docs/mutants/6-roots-logexp.md; run tests and tools/gate.sh.
Tests only: no change to src/ outside #[cfg(test)].

- start: reading AGENTS.md and the three source files.
- analysis: 38 of 39 MISSED are equivalent (pow_mod/mul_mod reduce, odd p, loop bounds); hensel.rs:537 killable via error reason.
- tests/mutants_6_roots_logexp.rs written; hand mutant 537 (&& to ||) fails 2 tests, reverted; src clean.
- cargo mutants run needed approval and was refused; did the hand-mutant fallback instead. Wrote docs/mutants/6-roots-logexp.md. Next: gate.
- gate started (over 10 min, running in background); waiting for its last line.
- last: gate exit 0, last line GATE GREEN. Done; the cargo mutants rerun was not possible (approval refused).
- 2026-12-08T22:26:59Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-2d41655adf7b4de3a76daabc783f5799.md.
- 2026-12-08T22:30:00Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/mutants/6-roots-logexp.md, docs/worker-notes/demand-2d41655adf7b4de3a76daabc783f5799.md, tests/mutants_6_roots_logexp.rs.
- 2026-12-08T22:31:01Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: docs/mutants/6-roots-logexp.md, docs/worker-notes/demand-2d41655adf7b4de3a76daabc783f5799.md, tests/mutants_6_roots_logexp.rs.
- 2026-12-08T22:32:01Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: docs/mutants/6-roots-logexp.md, docs/worker-notes/demand-2d41655adf7b4de3a76daabc783f5799.md, tests/mutants_6_roots_logexp.rs.
- 2026-12-08T22:33:02Z launcher: no commit for 60 s; 453 s elapsed. Files changed so far: docs/mutants/6-roots-logexp.md, docs/worker-notes/demand-2d41655adf7b4de3a76daabc783f5799.md, tests/mutants_6_roots_logexp.rs.
- 2026-12-08T22:34:02Z launcher: no commit for 60 s; 513 s elapsed. Files changed so far: docs/mutants/6-roots-logexp.md, docs/worker-notes/demand-2d41655adf7b4de3a76daabc783f5799.md, tests/mutants_6_roots_logexp.rs.
- 2026-12-08T22:35:03Z launcher: no commit for 60 s; 574 s elapsed. Files changed so far: docs/mutants/6-roots-logexp.md, docs/worker-notes/demand-2d41655adf7b4de3a76daabc783f5799.md, tests/mutants_6_roots_logexp.rs.
- 2026-12-08T22:36:04Z launcher: no commit for 60 s; 635 s elapsed. Files changed so far: docs/mutants/6-roots-logexp.md, docs/worker-notes/demand-2d41655adf7b4de3a76daabc783f5799.md, tests/mutants_6_roots_logexp.rs.
- 2026-12-08T22:37:04Z launcher: no commit for 60 s; 695 s elapsed. Files changed so far: docs/mutants/6-roots-logexp.md, docs/worker-notes/demand-2d41655adf7b4de3a76daabc783f5799.md, tests/mutants_6_roots_logexp.rs.
- 2026-12-08T22:38:05Z launcher: no commit for 60 s; 756 s elapsed. Files changed so far: docs/mutants/6-roots-logexp.md, docs/worker-notes/demand-2d41655adf7b4de3a76daabc783f5799.md, tests/mutants_6_roots_logexp.rs.
- 2026-12-08T22:40:05Z launcher: no commit for 60 s; 876 s elapsed. Files changed so far: docs/mutants/6-roots-logexp.md, docs/worker-notes/demand-2d41655adf7b4de3a76daabc783f5799.md, tests/mutants_6_roots_logexp.rs.
