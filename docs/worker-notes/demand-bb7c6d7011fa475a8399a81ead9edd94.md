Implement the requested general n-th roots in logexp using the existing exact p-adic API.
Read the plan and provenance, then create independent generated cases and failing Rust tests first.
Keep changes within the row file set and this required progress record.
Verify the focused tests, independent oracle, and full project gate before handing in.
Generated 63 rows with decomposition checked against exhaustive modular roots; the focused test fails because the three requested APIs do not exist yet. Next implement the validated decomposition.
Implemented all three APIs and spec; 63 exact replay cases plus root identities pass. Adding maximum precision/exponent and validation edge checks; fixing generator style before the gate.
Maximum precision and u64::MAX exponent identities pass. First gate stopped on two test-only clippy style findings; corrected both and regenerated the oracle table before rerunning the full gate.
Spec checks, rustdoc checks, formatting, clippy, lint baseline self-test, and ruff pass; the full gate is running existing suites. Row code/data/spec/test changes total 367 lines, within the 400-line limit.
The full default-feature Rust suite and all 52 doctests pass; the generated validation report matches. Waiting for the gate's no_std suite and documentation checks.
The no_std build succeeded and its existing suites are passing so far; no further code changes were needed after clippy corrections.
Complete: the full gate ended GATE GREEN, including default/no_std suites, 52 doctests, report equality, documentation, and the microcontroller build. All three functions, independent oracle, 63 generated rows, and edge tests are finished.
