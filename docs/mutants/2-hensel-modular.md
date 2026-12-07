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

## Second attempt at the full run (PADIC-SVERIF-FIX-R3-4, 2026-12-07) — did not finish

Command: `cargo mutants -f src/hensel.rs -f src/modular.rs -f src/gamma.rs -j 2 --timeout 30 --test-tool nextest -- --lib --test hensel --test general_hensel --test gamma --test mutants_1_roots_logexp --test mutants_2_hensel_modular --test mutants_3_hensel_arith --test roots --test roots_in_zp --test newton --test nth_root --test unit_power`.

On this 2-core machine each mutant needs about 18 s of debug build, and the slow tests `hensel::replay_simple` (18 s) and `hensel::replay_roots` (9 s) run for each mutant that is not caught early. The rate was about 5 mutants per minute, so the 367 mutants need about 75 minutes; the session limit is 40 minutes. At the stop, 131 of 367 mutants were tested: 105 caught, 0 missed, 24 timed out, 2 unviable.

The time-out list includes the 5 loop mutants above and 18 mutants of `gamma::factorial_unit` (lines 126-141). The 30 s limit is near the time of one test run, so some of these can be slow runs, not hangs; the run must be done again with a larger `--timeout` (for example 120) before they are called hangs.

To finish: run the command above (or the full test suite) in a job with no 40-minute limit, for example in pieces with `--shard 1/4` to `--shard 4/4`, then fill in the counts of caught, missed and timed-out mutants here and remove the text "did not finish" so that `tests/sverif.rs` `full_mutation_run_claim` can run without `#[ignore]`.
