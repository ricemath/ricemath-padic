Inspect the five COBOL and Excel XLL coverage gaps against existing bindings and tests.
Add documentation or bindings only where required, preserving the C and Rust API.
Regenerate the language gap reports and run the focused language checks.
The full project gate is reserved for factory validation under the session instructions.
Confirmed COBOL already calls both exports in its direct tests; only public CALL documentation is absent. XLL needs three exports, replay layouts, registration coverage, and documentation.
Added export-coverage assertions first. Initial cross-link needed the gate's cargo-reported native libraries; retrying with that exact library discovery before adding exports.
