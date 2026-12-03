Implement the numbered WebAssembly ABI and the 21 first-part calls.
Preserve existing C export numbering and document the complete function table.
Write native regression tests before implementation; compare exact core result bits.
Build the standalone wasm module, inspect imports, and run the project gate.
Verified the empty CodeGraph index; inspected core signatures and C detail mapping. Writing the first failing wasm test.
First native test fails because call is absent. Implementing strict scalar decoding and staged output with C-compatible errors.
- 2026-12-03T12:59:36Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: AGENTS.md, Cargo.lock, Cargo.toml, docs/worker-notes/demand-5b80a251ef35444bbecce442d5c76c7f.md, wasm/Cargo.toml, wasm/src/lib.rs.
Implemented all 21 dispatch calls and native comparisons; adding the six required missing C exports next.
All five native wasm tests pass, covering 21 calls, core faults, framing, limits, and name order; clippy found one C documentation fix.
Added six C exports, regenerated their header, and added C smoke checks; fixing strict clippy findings before the gate.
Workspace clippy passes; wasm32 release builds. Running full gate and instantiating the module in Node to verify imports and memory ABI.
Node confirms imports [] and a successful memory-ABI conversion; release module size is 150472 bytes before the final framing hardening. Gate is progressing through workspace tests.
Hardened oversized ABI allocation rejection and every wrong fixed arity; focused native tests still pass in 0.01 seconds. Full gate is in C fixture replay.
Expanded malformed-count coverage exceeded clippy complexity; split it into a separate test without lint exceptions. All workspace tests and C replay passed in the running gate.
Final clippy passes after splitting count tests. Workspace tests, core documentation tests, validation report, and native C exports pass; gate now checks no_std mode.
Final wasm artifact is 150584 bytes with imports []; Node verifies oversize and wrong-count status 100. Six focused native tests pass; gate reached C99 smoke and cross-target checks.
Final focused clippy is clean; C99 smoke passed 105 checks, no_std C target and static/shared examples pass. Gate now runs the existing Go and Perl checks.
Gate stopped because staticcheck tried writing its cache outside the writable checkout. Rerunning with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target, without changing gate behavior.
Cleared stale detail fields on oversized allocations; the retry uses writable lint caches. No dependency or public core behavior changed.
Final native tests and clippy pass after stale-detail fix; rebuilt wasm and checked its detail bytes in Node. Gate retry is progressing with writable caches.
Latest release artifact: 150831 bytes; WebAssembly.Module.imports is []; final Node check confirms status 100 and cleared detail field for an oversized argument list.
Gate retry passed workspace tests, all six final wasm tests, C fixture replay, and 56 core doctests; continuing its no_std and language-port checks.
Gate retry passed no_std tests/builds, generated-header check, C smoke, and both C examples; now executing Go static analysis with writable caches.
- 2026-12-03T13:12:12Z launcher: no commit for 60 s; 906 s elapsed. Files changed so far: AGENTS.md, Cargo.lock, Cargo.toml, capi/include/ricemath_padic.h, capi/src/lib.rs, capi/tests/smoke.c, docs/c-api.md, docs/wasm.md, docs/worker-notes/demand-5b80a251ef35444bbecce442d5c76c7f.md, tools/gen_capi.py, wasm/Cargo.toml, wasm/src/lib.rs.
- 2026-12-03T13:13:12Z launcher: no commit for 60 s; 966 s elapsed. Files changed so far: AGENTS.md, Cargo.lock, Cargo.toml, capi/include/ricemath_padic.h, capi/src/lib.rs, capi/tests/smoke.c, docs/c-api.md, docs/wasm.md, docs/worker-notes/demand-5b80a251ef35444bbecce442d5c76c7f.md, tools/gen_capi.py, wasm/Cargo.toml, wasm/src/lib.rs.
Gate passed Go cross builds and Perl syntax/POD checks, then found a pre-existing missing final true value in perl/t/13-arith.t. Applied the explicitly permitted lint-only final 1; fix.
The Perl lint-only fix now passes perlcritic. Checking its tests and perltidy while the final full gate reruns; wasm code is unchanged.
Perl arithmetic replay passes all 15 tests (1456 rows). The manual formatter check initially lacked PERL5LIB; reran with the same Perl environment as the gate.
Perltidy found pre-existing layout differences in Arith.pm and the arithmetic test; applied only its formatting output under the packet waiver. Final gate will run all Perl tests after these fixes.
Finished: tools/gate.sh exited 0 with final line GATE GREEN using writable cache environment variables. Six wasm unit tests pass; wasm32 release is 150831 bytes with imports []; Node ABI checks pass. Included only the permitted Perl lint/format repairs; no core signatures or behavior changed.
