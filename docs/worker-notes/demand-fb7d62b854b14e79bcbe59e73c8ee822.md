Port the Rust modular helpers and Padic type into four Go files.
Write failing Go tests first, including fixture replay and validation order.
Use idiomatic Zero, preserve exact arithmetic and existing errors.
Run focused race tests and the project gate; leave git writes to the launcher.
Rust behavior and fixture reader inspected; CodeGraph index is empty, so source reads used. Writing validation-order, normal-form, and full-width arithmetic tests next.
Failing-first tests confirmed missing symbols. Port written; 2,784 fixture results replay. Fixing inverse failure return and trimming to 400 lines before strict lint.
Focused replay and validation tests pass after inverse fix. Strict lint identified wrapped-error handling, precision conversion, and test complexity; corrections made without exceptions. Running full gate with lint cache in /tmp.
Four Go files now total 389 lines; all requested Rust unit cases and fixture normal forms covered. Gate has passed manifest, specs, Rust lint, C lint, and script lint; Rust tests running.
Focused race tests pass: all five tests, fixture replay 0.12 seconds. Four Go files total 392 lines, plus required worker notes; no existing project file changed.
