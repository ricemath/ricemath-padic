# Changelog

## Unreleased

- Local Python ctypes package, exact fixture replay, thread tests, documentation and checked example (not published, no wheel).

- WebAssembly module and private JavaScript wrapper, build and usage documentation, and a gate-checked Node example (not published).

- C library `capi/` (static and shared library, no_std static library, generated header `capi/include/ricemath_padic.h`, every function, error details, not published).

## 0.1.0

Prepared for release; not yet published (see `docs/release-checklist-0.1.md`).

- Shared API: the `Padic` type in normal form (`MAX_MODULUS = 2^62`, `MAX_VALUATION = 2^30`),
  `Error`, the crate-internal modular helpers (deterministic Miller-Rabin, `u128` products).
- Functions by module (26), each also re-exported at the crate root:
  - `valuation`: `valuation`, `rational_valuation`, `factorial_valuation`,
    `binomial_valuation`, `padic_abs`.
  - `convert`: `from_integer`, `from_rational`.
  - `arith`: `add`, `sub`, `neg`, `mul`, `div`, `inverse`, `pow`.
  - `expansion`: `digits`, `from_digits`, `to_rational`.
  - `hensel`: `roots_mod_p`, `hensel_lift`, `simple_roots`.
  - `roots`: `sqrt`, `is_square`, `teichmuller`.
  - `logexp`: `log`, `exp`.
  - `gamma`: `morita_gamma`.
- The `VERSION` constant.
- Exact fixtures for all 26 functions and the validation report `docs/validation-report.json`
  (made by `examples/validation_report.rs`).
- Gate, rules, licences, lint standard v1; fixture, spec, lint and report checks in the gate.
