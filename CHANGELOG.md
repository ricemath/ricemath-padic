# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1 from the first commit).
- Shared API: the `Padic` type in normal form (`MAX_MODULUS = 2^62`, `MAX_VALUATION = 2^30`),
  `Error`, the crate-internal modular helpers (deterministic Miller-Rabin, `u128` products).
- `valuation` (`valuation`, `rational_valuation`, `factorial_valuation`, `binomial_valuation`,
  `padic_abs`) and `convert` (`from_integer`, `from_rational`), with unit tests and the replay of
  every fixture row.
- Stub modules and specs for the other 19 functions; exact fixtures for all 26 functions; fixture,
  spec and lint checks in the gate.
