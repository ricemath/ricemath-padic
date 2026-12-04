Mutants not caught before this row: 7; killed by this row: 3 (listed below); listed as equivalent: 4.

The full tool run (367 mutants) did not finish in the session time. The work followed the list of the row, found each place by function and operator, and checked each kill by making the change by hand.

## Killed

| Location | Mutation | Test |
|---|---|---|
| `src/modular.rs` `pow_mod` (`b % m`) | `%` to `+` | `modular::mutant_tests::pow_mod_reduces_large_base_without_overflow` (`u64::MAX + 2` overflows) |
| `src/modular.rs` `inv_mod` (`a % m`) | `%` to `+` | `modular::mutant_tests::inv_mod_reduces_large_argument_without_overflow` |
| `src/hensel.rs` `newton_polygon` (`out.len() < coeffs.len()`) | `<` to `>` | `tests/mutants_2_hensel_modular.rs` `newton_polygon_output_capacity_boundary` |

## Equivalent

| Location | Mutation | Reason |
|---|---|---|
| `src/gamma.rs` `morita_gamma` (`p > 1 << 20`) | `>` to `>=` | `2^20` is not a prime, and `Padic` holds only primes, so `p == 2^20` never reaches the line. |
| `src/hensel.rs` `check_trial` (`p > MAX_TRIAL_PRIME`) | `>` to `>=` | `check_prime` runs first and rejects `2^20`, which is not a prime. |
| `src/hensel.rs` `lift` (`digits < prec`) | `<` to `<=` | An extra Newton step at `digits == prec` starts from a root that is exact modulo `m`, so the correction is `0 mod m`. |
| `src/modular.rs` `is_prime` (`(n - 1) >> s`) | `-` to `/` | `n` is odd here, so `s >= 1` and `n >> s == (n - 1) >> s` (bit 0 is shifted out). |

## Loops with a time-out mutant

| Location | Mutation | Iteration limit? |
|---|---|---|
| `src/modular.rs` `pow_mod` `while e > 0` | `>` to `==` / `>=` | `e >>= 1` ends the loop for `>`; with `>=` an unsigned `e` is always `>= 0`, so the loop has NO limit. |
| `src/modular.rs` `inv_mod` | `*` to `/` in `t0 - q * t1` | The loop ends on `r1 == 0`, which depends on `r0`, `r1` only; the change gives wrong `t` and a panic or wrong value, not a hang. The slow run was the test of a wrong result. |
| `src/hensel.rs` `lift` | `*=` to `/=` (`digits`) | `digits /= 2` from 1 gives 0 and the loop `digits < prec` never ends: NO limit. |
| `src/hensel.rs` `newton_polygon` | `-=` to `/=` (`count`) | `count /= 1` does not change `count`: the `while count >= 2` loop never ends when a point is collinear: NO limit. |
| `src/hensel.rs` `root_valuations` | `%` to `/` | Located by function; the loops there run over a fixed array of at most 33 entries. |
| `src/gamma.rs` `morita_gamma` | `/` to `*` (`(1 << 20) / p`) | `power <= (1 << 20) * p` always holds for `p >= 2` until `power` overflows: no limit before overflow. |

No change was made to the code for these. Where "NO limit" is written, the real code has no guard against a changed line; this is a result of the mutation only, not a fault of the real code.
