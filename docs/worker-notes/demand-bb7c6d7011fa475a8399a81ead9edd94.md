This attempt addresses the two reported FURB108 findings in the nth-root oracle.
Replace repeated equality comparisons with membership tests, preserving generated values.
Run the focused Rust tests and the declared project gate to verify the existing implementation.
Keep the task plan, fixtures, and unrelated implementation files unchanged.
Replaced both equality chains with tuple membership; refurb, Ruff, and all four focused nth-root tests pass. The full gate has passed its fixture, spec, documentation, formatting, and lint checks and is running the Rust suite.
The standard Rust suite and validation-report comparison passed; the gate is now checking no_std tests. No further code changes are needed for the reported findings.
Finished: refurb and Ruff pass, all four focused tests pass, and tools/gate.sh exits successfully with GATE GREEN, including no_std and microcontroller checks.
