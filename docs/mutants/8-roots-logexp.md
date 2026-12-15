Mutants not caught before this row: 37; killed by this row: not measured (the mutation tool could not be run in this session); listed as equivalent: 2.

## Equivalent mutants

| Location | Mutation | Reason |
| --- | --- | --- |
| src/hensel.rs line 47 (`check_trial`) | `>` to `>=` | `2^20` is even and above 2, so `check_prime` rejects it before the comparison; the two forms differ only at `p = 2^20`. |
| src/logexp.rs line 340 (`nth_root_count`) | `>` to `>=` | Same fact: `check_prime` already rejects `p = 2^20`. |

## Tests of this row

`tests/mutants_8_roots_logexp.rs` checks `sqrt`, `is_square`, `square_class` (least non-residue), `hilbert_symbol` (and so `hasse_invariant`), `nth_root_count`, `is_nth_power`, `log` and `exp` against exact mathematics (squares back, brute-force residues, bilinearity, group laws), with units larger than `p`. The tests pass with the real code. No mutant run was possible here, so the kill count is not measured. The `hensel.rs` mutants of lines 111, 217, 283, 287, 297 and 554 have no new direct test.

## Loops that a mutation can make unbounded (TIMEOUT list)

| Location | Mutation | Iteration limit? |
| --- | --- | --- |
| src/hensel.rs line 117 (`lift`) | `digits *= 2` to `/= 2` | No: `digits` falls to 0 and `digits < prec` stays true, so the loop never ends. |
| src/roots.rs line 105 (`sqrt`) | `y` loop `digits *= 2` to `/= 2` | No: the same loop shape. |
| src/hensel.rs line 401, 522 | `-=` to `/=` | Not checked. |
| src/roots.rs lines 116 to 131 and 230 to 231 | operators in `tonelli` and `least_non_residue` | Not checked; both loops end only when a residue test succeeds. |

The code is not changed in this row.
