Implement the quadratic-form row within its named file set.
Read the shared roots API and validate the mathematical isotropy rules independently.
Add generated data and failing Rust replay tests before implementation.
Run focused tests and the declared project gate; record outcomes here.
The graph index has no symbols; inspected roots, shared arithmetic, spec and gate conventions.
Added replay and property tests first; generator independently lifts primitive vectors and drops undecided searches.
Baseline test failed with unresolved imports as expected. Implemented all three APIs; generator now resolves all 20 forms (75 rows).
Focused tests pass in 0.03 seconds. Added anisotropic dimension-four oracle cases; running the full gate.
Full gate has passed specs, documentation checks, formatting, clippy and lint checks; Rust suites continue.
Expanded tests to negative valuations, valuation overflow and minimal odd precision; all oracle forms resolve, including anisotropic quaternary forms.
First complete gate ended GATE GREEN, including no_std host tests and the microcontroller build. Rerunning after final edge-case tests.
- 2026-12-02T04:06:08Z launcher: no commit for 60 s; 421 s elapsed. Files changed so far: docs/worker-notes/demand-e5b3d8ccf2214f67bc5e10708faeef8b.md, spec/quadratic_form.yaml, src/roots.rs, tests/data/quadratic_form.tsv, tests/quadratic_form.rs, tools/oracle/gen_quadratic_form.py.
Final focused suite passes all four tests in 0.03 seconds; final gate is checking the report and no_std paths.
Complete: final tools/gate.sh ended GATE GREEN; 69 generated rows, zero undecided forms, focused tests pass, and no protected implementation files changed.
