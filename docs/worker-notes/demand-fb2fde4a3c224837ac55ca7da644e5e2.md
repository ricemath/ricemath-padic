I read PLAN.md and AGENTS.md; the checkout is the p-adic crate and Rust no_std rules apply.
I will inspect the shared number crate and current Cargo/error APIs before adapting the requested module.
I will preserve parts-based files and avoid the full gate because its run can exceed this session.
The vendor snapshot exists and matches the requested 0.1.3 package. The root and pyo3 workspaces need the path patch and lock entries.
I am now adding `src/number.rs`, wiring the root exports, and updating dependency, changelog, and licence metadata.
The number unit tests pass, the changelog and gate parts are joined, and lint baseline plus third-party NOTICE checks pass.
I added the explicit pair-versus-Fraction equality assertion; next I am running clippy and checking package behavior and exports.
