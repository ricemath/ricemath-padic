Implement the six expansion and Hensel C exports in capi/src/lib.rs only, plus this required work record.
Read the plan, provenance rules, existing C boundary helpers and core contracts before editing.
Add unit tests first and confirm the missing exports fail to compile.
Preserve error details, null argument positions, output atomicity and bounded stack buffers.
Run focused C API tests and the declared project gate before handing off.
Added example, error atomicity and dirty/null detail tests first; focused compilation failed for all six missing exports as expected. Implemented checked boundaries and stack-staged arrays next.
Focused tests passed. Gate found one test above the cognitive-complexity limit; split expansion and polynomial examples into separate tests without lint exceptions.
Clippy and lint checks now pass with no new exceptions. Verified exactly one C export for each of the 26 root re-exports and five constructor/utility functions; full workspace tests are running.
The gate passed provenance/fixture checks, formatting, clippy and language lints. Workspace tests through expansion and general Hensel passed; waiting for remaining existing test suites and no_std/documentation checks.
All workspace tests passed, including 17 C API tests and 56 core doctests. The validation report matches; no_std host tests are compiling. The existing validation-report example emitted an unfulfilled dead_code expectation warning, without failing the gate.
Completed all six exports and four new tests in capi/src/lib.rs. Final tools/gate.sh exited 0 with GATE GREEN, including workspace tests, no_std host tests, documentation and the installed microcontroller target build. No dependencies, lint exceptions, core changes or publication actions were added.
