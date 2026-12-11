12 mutants were not caught before this row, 0 are killed by this row, 12 are listed as equivalent.

The tool `cargo mutants` was not run in this session (the command was not allowed), so the reasons
come from reading the code. Tests that pin the code facts are in `tests/mutants_9_arith_gamma.rs`.

## Equivalent mutants

| Location | Mutation | Reason |
|---|---|---|
| src/arith.rs:114 (add) | `&&` to `\|\|` | A zero term has absolute precision equal to its valuation, so `valuation < absolute` is false for it and the extra test changes nothing. |
| src/arith.rs:114 (add) | `<` to `<=` | A nonzero term with valuation equal to `absolute` adds `u * p^(absolute - w)`, which is `0` modulo `p^(absolute - w)`. |
| src/arith.rs:117 (add) | `%` to `+` | The sum stays below `4m <= 2^64` and `Padic::normalized` reduces it modulo `m` again. |
| src/arith.rs:229 (mul) | `\|\|` to `&&` | A zero operand has precision 0, so the general branch uses `m = 1`, `mul_mod` gives 0 and `normalized` returns the same zero. |
| src/arith.rs:357 (pow) | `<` to `<=` | For `e = 0` the inverse unit exists (it is prime to `p`), and its power 0 is 1 as for the unit. |
| src/convert.rs:20 (split) | `<` to `<=` | For `n = 0` the residue `r` is 0 and `(m - 0) % m` is 0, equal to `r`. |
| src/expansion.rs:170 (to_rational) | `<` to `<=` | For `t = 0` the negation changes nothing and the next test `t == 0` returns the error. |
| src/gamma.rs:69 (morita_gamma) | `>` to `>=` | `2^20` is not prime, so no `Padic` has this prime. |
| src/gamma.rs:126 (factorial_unit) | `>` to `>=` | `check_prime` runs first and rejects `2^20`, which is not prime. |
| src/gamma.rs:212 (binomial_padic) | `>` to `==` | `binomial_valuation` is a difference of digit sums of `u64` values, at most 64, so it never reaches `2^30`. |
| src/gamma.rs:212 (binomial_padic) | `>` to `>=` | Same fact: the valuation is at most 64, below `2^30`. |
| src/modular.rs:63 (is_prime) | `-` to `/` | `n` is odd and above 37 there, so `n >> s` and `(n - 1) >> s` are equal because `2^s` divides `n - 1`. |

## Mutants with a test run over 120 seconds

"Limit" says whether an iteration limit stops the loop. Items marked UNBOUNDED need a code
change in a later row; this row changes no line of `src/` outside `#[cfg(test)]`.

| Location | Mutation | Limit |
|---|---|---|
| src/expansion.rs:167 (to_rational) | `*` to `/` | UNBOUNDED: `while r > bound` has no count, and the remainder is no longer sure to fall. |
| src/gamma.rs:78 (morita_gamma) | `/` to `*` | The loop ends, but `cap` becomes large, so the loop `for j in 1..n` runs up to the modulus (up to `2^62`): no practical limit. |
| src/gamma.rs:79 (morita_gamma) | `*=` to `/=` | `power` becomes 0 and the loop test stays true: the only stop is the overflow of `cap` (`u32`) after `2^32` rounds. |
| src/gamma.rs:141 (factorial_unit) | `%` to `+`, `%` to `/` | The `for` loop has 64 rounds, but the `while j < remainder` loop runs up to the remainder, which can be near `2^64`: UNBOUNDED in practice. |
| src/gamma.rs:149 (factorial_unit) | `+=` to `*=` | UNBOUNDED: `j` stays 0, so `while j < remainder` never ends for a remainder above 0. |
| src/modular.rs:12 (low) | result 0, result 1 | No loop in the function; the long runs come from callers that use the wrong value. I did not trace which caller. |
| src/modular.rs:17 (mul_mod) | result 0, result 1, `*` to `+`, `%` to `+`, `%` to `/` | No loop in the function; same as `low`. |
| src/modular.rs:22 (pow_mod) | result 0, result 1, `%` to `/` | The loop of the function runs at most 64 times; the long runs come from callers. |
| src/modular.rs:24 (pow_mod) | `%` to `/` | The loop runs at most 64 times (one per bit of `e`). |
| src/modular.rs:25 (pow_mod) | `>` to `<` | The loop never runs; no loop limit is needed. |
| src/modular.rs:25 (pow_mod) | `>` to `==` | UNBOUNDED for `e = 0`: `e` stays 0 and `e == 0` stays true. |
| src/modular.rs:25 (pow_mod) | `>` to `>=` | UNBOUNDED: `e >= 0` is always true for `u64`. |
| src/modular.rs:26 (pow_mod) | `&` to `^` | The loop runs at most 64 times; the count of rounds does not change. |
| src/modular.rs:30 (pow_mod) | `>>=` to `<<=` | At most 64 rounds: the left shift moves every bit out of the `u64`. |
| src/modular.rs:40 (inv_mod) | `/` to `%` | UNBOUNDED: `while r1 != 0` has no count, and the sequence is no longer a division chain. |
| src/modular.rs:41 (inv_mod) | `*` to `/` | UNBOUNDED: same loop, the remainder is no longer sure to fall. |
| src/modular.rs:107 (split_valuation) | `&&` to `\|\|` | Once `n` is 0, `n % q == 0` stays true: the only stop is the overflow of `v` (`u32`) after `2^32` rounds. |
