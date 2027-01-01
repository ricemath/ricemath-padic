I will independently recheck the verification report and unresolved findings against focused commands.
I will record observed evidence and retain source limits without changing implementation code.
I will update the report, follow-ups, and changelog only after checking the current findings.
The full gate is reserved for factory validation; this session will run focused checks.
The current report predates the C/WASM/Python/pure-Go fresh replay repairs; I will execute them before closing D5.12. Mutation completion and upstream documentation are still absent; mpmath imports successfully.
Release C and WASM builds passed. The first mw-test invocation used the wrong interface; retrying with test file paths. Source inspection found C fresh replay compares with core and skips functions that do have C exports; D5.12 needs qualified evidence, not closure by the source-presence test.
Python fresh replay passed: 1450 rows, no skips. Focused Rust, Go/cgo, and WASM replay checks are running. The report now marks current-base full-gate evidence as pending rather than reusing an old green result.
