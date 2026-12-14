I will compare the gate requirements with the GitHub runner setup.
I will add failing prerequisite checks before changing the setup.
I will install missing tools with repository or local versions and preserve the gate steps.
I will run focused workflow tests and the complete project gate.
The new setup coverage test failed on the original setup and named all missing providers. Added apt tools, pinned MISS_HIT, maturin and Excel packages, the Windows target, and the pyo3 fetch. Next: syntax checks and regression tests.
All 69 workflow tests pass, including removal cases. bash -n passed for both shell scripts, and node --check passed for the Node test. The complete nice-limited gate is running; no gate step was changed.
Version inventory: pip installs ruff 0.17.6, pytest 9.2.0, miss-hit 0.9.44, miss-hit-core 0.9.44, maturin 1.16.0. npm installs TypeScript 5.9.3, ESLint 9.39.5, typescript-eslint 8.74.0, Prettier 3.10.2, @types/node 22.20.7. Go installs gofumpt 0.8.0, goimports 0.31.0, staticcheck 0.8.2, golangci-lint 2.15.0.
Ubuntu 24.04 apt packages: build-essential, clang-tidy, cppcheck, libperl-critic-perl, libtest2-suite-perl, perltidy, python3-pip, python3-venv, octave, liboctave-dev, gcc-mingw-w64-x86-64, wine. Apt versions follow the runner image as requested. Existing actions supply Rust 1.100.1 with clippy/rustfmt, Node 22 and Go 1.26.11. Rust targets: thumbv7em-none-eabihf, wasm32-unknown-unknown, x86_64-pc-windows-gnu. Fetches cover Cargo.lock and python/pyo3/Cargo.lock.
The gate passed workflow pin checks, metadata, fixtures, specs, formatting, Clippy, C analysis, and script lint. It is compiling the workspace tests. The setup itself is tested with stub installers; no package download or host installation was attempted.
Workspace compilation finished. The Rust test files are passing so far, including arithmetic, conversions, documentation examples, fixtures, and gate-version checks. Next: continue the gate through language bindings and cross builds.
All workspace tests and doctests passed, including C fixture replay and WebAssembly unit tests. The gate is checking the generated validation report, then no_std builds. No implementation changes were needed.
The validation report and its four tests passed. The no_std host test build is still running; continue the existing gate session without changing its checks.
The no_std host tests and doctests passed. Documentation and cross-target checks are next. The changes remain confined to setup coverage and installation commands, with the required worker notes.
The first full gate stopped at staticcheck because its default cache is outside the writable checkout. This is an environment permission issue. Rerun the unchanged gate with XDG_CACHE_HOME in target/gate-cache.
The full gate rerun uses only a writable cache override. All setup changes and prerequisite tests remain as validated. Fresh runner installation still needs the GitHub run, because this session is offline.
The rerun passed prerequisite coverage and the Rust checks again with the writable cache override. Wait for the remaining language checks; no additional code changes are planned.
The rerun has reached Go after passing Rust, C, and microcontroller checks again. The prior failure was a cache write permission, and the gate now has a writable cache directory.
- 2026-12-14T20:21:30Z launcher: no commit for 60 s; 640 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-32e79eb2ec9643e6afb6d6733b5ee69f.md.
Staticcheck and golangci-lint passed with zero issues under the writable cache override. Go race tests and benchmarks are running. No source changes were needed for the cache restriction.
Go race tests and benchmarks passed for the core and cgo packages. The gate is running Go cross builds before the remaining language bindings.
Go cross builds are still running with no new diagnostic. Keep the existing gate session running and preserve all checks.
Go cross builds passed. The gate then stopped because git archive supplied no usable tar archive for the standalone Go-module test. Check the available git executable before deciding how to rerun the unchanged gate.
The command path selects a git shim, while /usr/bin/git is available and can read this checkout. Rerun the full gate with an exported shell function that routes its read-only git commands to /usr/bin/git, plus the writable cache override. Do not change gate code.
- 2026-12-14T20:25:35Z launcher: no commit for 60 s; 884 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-32e79eb2ec9643e6afb6d6733b5ee69f.md.
The full gate restart passed the 69 workflow tests and lint checks with both environment overrides. The implementation is unchanged; wait for the complete result before handoff.
Workspace tests and doctests passed in the restart. The validation report is being checked again before no_std and Go. No new failure has appeared.
- 2026-12-14T20:27:37Z launcher: no commit for 60 s; 1007 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-32e79eb2ec9643e6afb6d6733b5ee69f.md.
The restarted gate passed no_std, C examples, and Go static analysis. It is rerunning Go race tests and cross builds before the standalone module test that previously hit the git shim.
- 2026-12-14T20:29:09Z launcher: no commit for 60 s; 1098 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-32e79eb2ec9643e6afb6d6733b5ee69f.md.
All Go checks, including the standalone module test, passed with the system Git executable. Perl syntax and critic checks are passing. Continue through binding checks and the final XLL harness.
Perl syntax, critic, formatting, arithmetic replay, and conversion replay passed. The remaining Perl tests are running. No setup or gate changes are needed from these results.
- 2026-12-14T20:31:11Z launcher: no commit for 60 s; 1220 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-32e79eb2ec9643e6afb6d6733b5ee69f.md.
All 6,350 Perl tests passed. The WebAssembly module built and its declared types match its exports. The gate is continuing with fixture replay and Python bindings.
- 2026-12-14T20:32:12Z launcher: no commit for 60 s; 1281 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-32e79eb2ec9643e6afb6d6733b5ee69f.md.
WebAssembly replay passed all 6,823 exact rows and its examples passed. Python lint and formatting passed. The ctypes pytest replay is running without failures so far.
Python ctypes tests passed (6,919 passed, one skipped). PyO3 formatting, Clippy, build, and all 241 extension tests passed. The gate is building and replaying the wheel locally; nothing is published.
The wheel installation and both replay checks passed. All three MISS_HIT tools passed the MATLAB checks. The MEX gateway passed C analysis and the Octave tests are running.
- 2026-12-14T20:35:45Z launcher: no commit for 60 s; 1495 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-32e79eb2ec9643e6afb6d6733b5ee69f.md.
Octave replay passed all 6,823 rows across 46 functions with zero differences. The gate is now checking Excel types, lint, formatting, tests, and build before the Windows XLL.
Excel passed types, lint, formatting, manifest checks, all 24 tests, replay, and add-in build. The Windows static library and XLL cross build passed. The gate is checking XLL C analysis, then the Wine harness.
All checks reached the final Wine harness, which stopped because /run/user/1000/wine is read-only. Add XDG_RUNTIME_DIR under target/gate-runtime and restart the full unchanged gate with the cache and system Git overrides. This does not require a runner setup change.
