12 mutants were not caught before this row, 0 are killed by new tests, 12 are listed as equivalent.

| Location | Mutation | Reason |
|---|---|---|
| src/arith.rs:114 `add` col 25 | `&&` to `||` | A zero term has unit 0 and a term with valuation at or above `absolute` has `p^shift mod p^r = 0` (shift >= r), so both add 0 to the sum. |
| src/arith.rs:114 `add` col 53 | `<` to `<=` | A term with valuation equal to `absolute` has shift = r, and `p^r mod p^r = 0`, so it adds 0. |
| src/arith.rs:117 `add` col 78 | `%` to `+` | `Padic::normalized` reduces the residue modulo `p^r`, and the sum stays below 2^64, so the final value is equal. |
| src/arith.rs:229 `mul` col 20 | `||` to `&&` | A zero has precision 0, so the general path uses r = 0, m = 1 and gives the same zero as the early return. |
| src/arith.rs:357 `pow` col 21 | `<` to `<=` | `e = 0` with a nonzero value: the unit is inverted and raised to the power 0, and the result is 1 as before; the unit is coprime to p so the inverse exists. |
| src/convert.rs:20 `split` col 14 | `<` to `<=` | `n` is nonzero by the contract, so `n = 0` never reaches the test. |
| src/expansion.rs:170 `to_rational` col 10 | `<` to `<=` | `t = 0` is not reachable: t starts at 1 and the later values of the Euclid sequence are nonzero. |
| src/gamma.rs:69 `morita_gamma` col 10 | `>` to `>=` | The only value that differs is 2^20, which is not a prime, so no `Padic` has it as its prime. |
| src/gamma.rs:126 `factorial_unit` col 10 | `>` to `>=` | `check_prime` runs first and rejects 2^20, which is not a prime. |
| src/gamma.rs:212 `binomial_padic` col 12 | `>` to `==` | The valuation of a binomial of u64 arguments is at most 64, so it never reaches 2^30. |
| src/gamma.rs:212 `binomial_padic` col 12 | `>` to `>=` | Same fact: the valuation is at most 64, below 2^30. |
| src/modular.rs:63 `is_prime` col 16 | `-` to `/` | With n = d*2^s + 1 and s >= 1, `n >> s` = d = `(n - 1) >> s`. |

## Loops of the 24 TIMEOUT mutants

- src/expansion.rs:167 `to_rational` `*` to `/`: the loop `while r > bound` has no counter. With the changed line `r` may stop to shrink, so the loop may run with no limit. The code is not changed in this row.
- src/expansion.rs:218 `step` replaced by `Ok(())`: the callers loop over a fixed length slice; the loops have a limit, the long run comes from the repeated work of the tests.
- src/gamma.rs:78 `/` to `*`: `while power <= (1 << 20) / p` with a multiplied bound never ends for small p (the bound grows with `power`); the loop has no other limit. Location noted for the owner.
- src/gamma.rs:141 `%` to `+` and `%` to `/`: the loop `for remainder in &mut remainders` has a fixed limit of 64, but the inner `while j < remainder` runs up to a huge value; it ends, but takes a long time.
- src/gamma.rs:149 `+=` to `*=`: `j` stays 0, so `while j < remainder` has no limit. Location noted for the owner.
- src/modular.rs:12, 17, 22 (`low`, `mul_mod`, `pow_mod` replaced by 0 or 1) and 17 `%` to `+` or `/`, 22 `%` to `/`, 24 `%` to `/`: these change values only; the loops that call them (`while e > 0`, Euclid steps, Miller-Rabin bases) keep their own limits, and a wrong value makes callers loop long (Newton, Hensel, gamma).
- src/modular.rs:25 `>` to `<`, `==`, `>=`, 26 `&` to `^`, 30 `>>=` to `<<=`: in `pow_mod` with `>>=` to `<<=` the exponent never reaches 0 (it shifts left to 0 only after 64 steps for u64, then ends); the other changes keep the shift and end after at most 64 steps.
- src/modular.rs:40 `/` to `%` and 41 `*` to `/`: in `inv_mod` the Euclid loop `while r1 != 0` may stay in a cycle with the changed quotient, so it may run with no limit. Location noted for the owner.
- src/modular.rs:107 `&&` to `||`: `while n != 0 || n % q == 0` never ends for `n = 0` (0 % q == 0); no limit. Location noted for the owner.

No mutant showed that the real code is wrong.
