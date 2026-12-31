Inspect the five COBOL and Excel XLL coverage gaps against existing bindings and tests.
Add documentation or bindings only where required, preserving the C and Rust API.
Regenerate the language gap reports and run the focused language checks.
The full project gate is reserved for factory validation under the session instructions.
Confirmed COBOL already calls both exports in its direct tests; only public CALL documentation is absent. XLL needs three exports, replay layouts, registration coverage, and documentation.
Added export-coverage assertions first. Initial cross-link needed the gate's cargo-reported native libraries; retrying with that exact library discovery before adding exports.
The added coverage test failed on all three absent XLL exports. Implemented scalar constructors and a text version export, with reconstruction tests over existing replay output values.
Language checker and self-test pass; its generated gap list now has no function entries. COBOL replay and documented example pass. Running the XLL strict build, replay harness, and lint checks next.
COBOL replay checked 2562 fixture rows with zero failures. XLL documentation now lists all 49 UDFs; scalar edge tests cover fractions, non-finite values, overflow bounds, and invalid normal forms.
XLL clang-tidy and cppcheck pass. The broader basics check reports a missing generated bibliography page; checking the normal generation order before rerunning this documentation check.
XLL strict compiler build, clang-tidy, cppcheck, and Wine harness passed: 49 registrations, 6823 replay rows, 0 differences, 0 failures. Repository basics passed after normal bibliography generation; lint and exact five-gap regression checks passed.
Finished all requested code and documentation. Full tools/gate.sh remains for the factory as instructed; no Rust source, C header, fixture, or checker changes were needed.
