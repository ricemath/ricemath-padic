Will add four to six task guides using repository specifications and validation evidence.
Will mirror each Rust example in tests/doc_examples.rs and check links and input limits.
Will preserve library code, fixtures, and the existing plan; run focused tests and the project gate.
Verified README guide names and local specs; CodeGraph reports an empty index, so read named files directly.
Added four example tests and a page-to-test equality check; focused test fails because the four guide pages are absent.
Wrote four guides with input tables, errors, precision pitfalls, local spec links, and report counts. All example bodies run; synchronized pages after rustfmt changed wrapping.
Focused tests pass (8 tests, 0.02 s); all local guide links resolve. Gate passed formatting, clippy, standard tests, and report comparison; no_std checks continue.
Complete: four guides and matching runnable examples; focused tests, default/no_std tests, rustdoc and microcontroller build pass; gate exits 0 with GATE GREEN. Gate also reports an existing noqa diagnostic in protected tools/oracle/gen_hilbert.py and an unfulfilled lint expectation in examples/validation_report.rs; neither file changed.
