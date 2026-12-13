Mutants not caught before this row: 37; killed by this row: not measured (cargo-mutants 27.1.0 ran, but one mutant took minutes to build and test, so the 582-mutant run could not finish; one mutant, hensel.rs line 283 `%` to `+`, was checked by hand and is killed); listed as equivalent: 6.

## Equivalent mutants

| Location | Mutation | Reason |
| --- | --- | --- |
| src/roots.rs line 181 (`is_square`) | `-` to `/` in `(p - 1) / 2` | For odd `p`, `p / 1 / 2 = floor(p / 2) = (p - 1) / 2`, so the exponent is the same. |
| src/roots.rs line 230 (`least_non_residue`) | `-` to `/` in `(p - 1) / 2` | Same integer fact for odd `p`. |
| src/roots.rs line 238 (`is_non_residue`) | `-` to `/` in `(p - 1) / 2` | Same integer fact for odd `p`. |
| src/roots.rs line 288 (`hilbert_symbol`) | `-` to `/` in `((p - 1) / 2) % 2` | Same integer fact for odd `p`. |
| src/hensel.rs line 47 (`check_trial`) | `>` to `>=` | `2^20` is even and above 2, so `check_prime` rejects it first. |
| src/logexp.rs line 340 (`nth_root_count`) | `>` to `>=` | Same: `check_prime` rejects `p = 2^20` first. |

## Tests of this row

`tests/mutants_10_roots_logexp.rs`: `sqrt` for many primes (Tonelli loop with large power of 2 in `p - 1`) and precisions, `is_square` against Euler's criterion with units above `p`, `hilbert_symbol` with negative valuations and `p = 2` at precision 8, `nth_root_count` and `is_nth_power` with `n` above `p`, `log` and `exp` round trips, and `hensel_lift_general` and `roots_in_zp` with derivative valuation 1. All pass with the real code. The remaining mutants of the list are not shown to be killed.

## Loops that a mutation can make unbounded (TIMEOUT list)

| Location | Mutation | Iteration limit? |
| --- | --- | --- |
| src/hensel.rs line 117 (`lift`) | `digits *= 2` to `/= 2` | No: `digits` falls to 0 and `digits < prec` stays true. |
| src/roots.rs line 105 (`sqrt`) | `digits *= 2` to `/= 2` | No: same loop shape. |
| src/hensel.rs lines 401 and 522 | `-=` to `/=` | Not checked. |
| src/roots.rs lines 116 to 131 and 230 to 231 | operators in `tonelli` and `least_non_residue` | Not checked; both loops end only when a residue test succeeds. |

The code is not changed in this row.
