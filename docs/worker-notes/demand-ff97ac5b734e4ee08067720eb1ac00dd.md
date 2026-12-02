Implement the 15 C exports in capi/src/lib.rs using the existing caller-owned error detail helpers.
Read repository rules and core signatures, then add failing boundary tests before implementation.
Check exact core equivalence, error argument mapping, null pointers, and detail replacement.
Run focused C library tests and tools/gate.sh; keep all implementation changes in the assigned file.
- 2026-12-02T09:30:58Z launcher: no commit for 60 s; 640 s elapsed. Files changed so far: docs/worker-notes/demand-ff97ac5b734e4ee08067720eb1ac00dd.md.
Added tests for all 15 exports, required failure and null cases, fixture-derived gamma rejection, and dirty error details; focused compilation fails on missing exports as expected.
Implemented all exports with shared null/panic handling and conversion Fault remapping; all 13 focused C library tests pass. Checking formatting, lint, and the full gate next.
Adjusted export macros to bind the supplied operand names directly, avoiding redundant closures; preserving one-line declarations with rustfmt skip attributes for header generation. Rechecking lint before the gate.
Clippy required shared test assertion helpers to keep macro-expanded cognitive complexity below the repository limit; fixed without lint exceptions. Workspace Clippy now passes and the full gate is running.
Optional host C library no-default-features test command cannot build its staticlib/cdylib without a panic handler; this is existing target configuration. Will check the no_std unit-test target with --lib instead; full gate continues.
All 12 C library unit tests pass with --no-default-features --lib. Reviewed the complete additions: exports stay on one line, no lint baseline changes, fixture gamma inputs are parsed rather than copied, and diff whitespace is clean.
Full workspace tests and documentation examples pass, including all 13 C boundary tests; gate is now checking the generated validation report and core no_std configuration.
