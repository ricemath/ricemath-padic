# Release notes

## Unreleased

- Ada gate: a missing `gprbuild` is an error; AUnit output must include the successful test count, and `pipefail` preserves test-runner failures.
- Pages for Kotlin, PHP, Swift and Visual Basic (package in preparation), the Languages line of every page links to them, and the gate has one step for each of the four packages.
- Benchmarks: `docs/benchmarks.md` names the processor family, rustc, the date and the command beside its table, and says that the ratio of the odd-modulus power depends on the processor (about 1.9 to 2.2 on the measured processor, about 1.7 on a newer x86-64 processor). The result is the same.
- C library: the shared library names itself (`libricemath_padic_capi.so` on Linux, `@rpath/libricemath_padic_capi.dylib` on macOS), so a program linked with it starts on another machine, not only on the build machine.
- Tests: the gate and `release-ci.yml` run `cargo test` in the unpacked crate package, as a user gets it. The package leaves out the tests that read the repository or start python3, node or git (`ada_coverage`, `gate_versions`, `validation_report_coverage`, with the support folders `tool_present`, `sverif` and `bibliography`); they still run in the gate.
- Ada gate: gnatcheck runs where installed (its folder is put on PATH), a non-zero exit is red and prints the findings, the complexity rule is `Metrics_Cyclomatic_Complexity:20`, and a missing AUnit with gprbuild present is an error. `Roots_In_Zp` input checks moved to a private helper; no result changes.
- CI: the `gate` workflow runs on pushes to `main`, `dev-*`, `release/**` and tags, and on pull requests; task branches are gated locally before merge.
- Source register: `docs/bibliography/` and `docs/methods/` show the source and the method of each public function; `tools/bibliography.py --check` is in the gate. No result changes; 33 functions are listed as open gaps in `docs/missing-citations.txt` because no source text was read.
- Python: `wheels.yml` builds a source package (`extra-sdist`) and wheels for free-threaded Python 3.14t (`extra-freethreaded-*`); neither goes to PyPI yet.
- C archives for Windows on Arm64 and for x86-64-v3 and x86-64-v4 (Linux and Windows x86-64), built without FMA and replayed against the baseline results; the normal archive stays recommended.
- Ada: new function `roots_in_zp` (`Roots_In_Zp`, native port of `src/hensel.rs`, tested in `hensel_tests.adb`); `binomial_padic`, `exp`, `factorial_padic`, `factorial_unit` and `morita_gamma` were already there as `Binomial_Padic`, `Exp`, `Factorial_Padic`, `Factorial_Unit` and `Morita_Gamma`.
- Ada: new functions `log`, `principal_unit`, `unit_power`, `principal_root`, `nth_root_count`, `is_nth_power`, `nth_root`, `hensel_lift_general`, `newton_polygon` and `root_valuations`, checked against the reference data of `tests/data/`.
- R package: 20 more functions of the C library (`padic_factorial_unit`, `padic_hilbert_symbol`, `padic_mahler_values`, `padic_newton_polygon`, `padic_roots_in_zp` and the rest of the list on the R page), with a replay of `tests/data/` in `r/tests/testthat/test-data-replay.R`.
- NuGet package `RiceMath.Padic` for .NET, with the C library for Linux, macOS and Windows x64 and for Linux and macOS arm64. `.github/workflows/nuget.yml` builds and tests it and uploads the artifact `nuget-package`; it is not yet on nuget.org and publishes nothing from this repository.

## 0.1.2 (2026-12-14)

- Modular power with an odd modulus is about 2 times faster. The results are the same.

## 0.1.1 (2026-12-08)

- Rust crate `ricemath-padic` 0.1.1 on crates.io. The functions are the same as in 0.1.0.
- Python package `pyrmathpadic` 0.1.1 (released 2026-12-10).
- JavaScript and TypeScript package `@ricemath/padic` 0.1.1 (released 2026-12-11).
- The C library, the Go package, the Perl module, the MATLAB and Octave code and the Excel add-in are in this repository. They are in no package registry. Build them from a checkout.

## 0.1.0 (2026-12-08)

- First release of the Rust crate `ricemath-padic` on crates.io.
- The `Padic` type: a p-adic number with an exact count of known digits. The valuation limit is 2^30 and the modulus limit is 2^62.
- Valuations: `valuation`, `rational_valuation`, `factorial_valuation`, `binomial_valuation`, `padic_abs`.
- Making numbers: `from_integer`, `from_rational`, `from_digits`, `teichmuller`.
- Arithmetic: `add`, `sub`, `neg`, `mul`, `div`, `inverse`, `pow`.
- Digits and fractions: `digits`, `to_rational`, `mahler_coefficients`, `mahler_values`.
- Special functions: `morita_gamma`, `factorial_unit`, `factorial_padic`, `binomial_padic`.
- Polynomial roots: `roots_mod_p`, `hensel_lift`, `hensel_lift_general`, `simple_roots`, `newton_polygon`, `root_valuations`, `roots_in_zp`.
- Squares and quadratic forms: `sqrt`, `is_square`, `hilbert_symbol`, `square_class`, `form_discriminant`, `hasse_invariant`, `is_isotropic`.
- Logarithm, exponential and n-th roots: `log`, `exp`, `principal_unit`, `unit_power`, `principal_root`, `nth_root_count`, `is_nth_power`, `nth_root`.
- Every function has a plain-words page: `docs/pages/functions.md`.
- Every result is exact. The tests compare each result with values from independent routes.
