I read PLAN.md and AGENTS.md; the checkout is the p-adic crate and Rust no_std rules apply.
I will inspect the shared number crate and current Cargo/error APIs before adapting the requested module.
I will preserve parts-based files and avoid the full gate because its run can exceed this session.
The vendor snapshot exists and matches the requested 0.1.3 package. The root and pyo3 workspaces need the path patch and lock entries.
I am now adding `src/number.rs`, wiring the root exports, and updating dependency, changelog, and licence metadata.
The number unit tests pass, the changelog and gate parts are joined, and lint baseline plus third-party NOTICE checks pass.
I added the explicit pair-versus-Fraction equality assertion; next I am running clippy and checking package behavior and exports.
The package archive unpacked with the absolute `ricemath-core` patch and its Rust suite is progressing without failures.
I am waiting for the package run to finish, then I will inspect only the task diff and finalize evidence.
- 2026-12-31T08:02:37Z launcher: no commit for 60 s; 451 s elapsed. Files changed so far: .github/workflows/c-release.yml, .github/workflows/cpan.yml, .github/workflows/maven.yml, AGENTS.md, CHANGELOG.d/lint-script.md, CHANGELOG.d/number-types.md, CHANGELOG.d/release-workflows-run-to-their-end.md, Cargo.lock, Cargo.toml, NOTICE, ada/gnatcheck.rules, docs/worker-notes/demand-fb2fde4a3c224837ac55ca7da644e5e2.md.
Final checks pass: Rust number tests, no_std check, clippy, package build and unpacked package tests, parts, notices, lint, Ruff, and gate shell syntax.
The full tools/gate.sh was not run because the session instructions cap work to focused checks; the factory runs it after this attempt.
