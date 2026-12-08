Mutants not caught before this row: 12; killed by this row: 1; listed as equivalent: 11.

Locations use the packet's line numbers and also name the function and the expression.
Production code is unchanged. Test values come from exact mathematics (small primes and
composites, `x^0 = 1`). Equivalence means the same public results for valid inputs, including
errors. The kill was checked by hand: the mutation was applied, the new test failed, and the
mutation was undone.

## Killed

| Location | Mutation | Observable difference and test |
|---|---|---|
| `src/modular.rs:63` `is_prime`, `(n - 1) >> s` | `>>` to `/` (packet: `-` to `/`) | With `d = (n - 1) / s` the base-2 witness for the prime 41 (`s = 3`, `d = 13`) never reaches `-1`, so `from_integer(41, 1, 2)` returns `InvalidInput` named `p`; `primes_with_three_or_more_factors_two_in_p_minus_one_are_accepted` in `tests/mutants_7_arith_gamma.rs`. |

## Equivalent

| Location | Mutation | Why no test can see it |
|---|---|---|
| `src/arith.rs:114` `add`, `!t.is_zero() && v < absolute` | `&&` to `\|\|` | A zero has `absolute_precision() == valuation()` (its `prec` is 0), so `v < absolute` is false for it; a nonzero term with `v >= absolute` has shift `v - w >= r`, and `pow_mod(p, shift, p^r)` is 0, so it adds 0. |
| `src/arith.rs:114` `add`, `v < absolute` | `<` to `<=` | When `v == absolute` the shift is exactly `r`, and `pow_mod(p, r, p^r)` is 0, so the term adds 0 to the sum. |
| `src/arith.rs:117` `add`, `(sum + ...) % m` | `%` to `+` | Adding `m` keeps the sum congruent modulo `m`, the sum stays below `4m <= 2^64`, and `Padic::normalized` reduces `residue % m` first. |
| `src/arith.rs:229` `mul`, `a.is_zero() \|\| b.is_zero()` | `\|\|` to `&&` | With one zero operand its `precision()` is 0, so `r = 0`, `m = 1`, the residue is 0, and `Padic::normalized(p, v, 0, 0)` is the same zero (`product_with_one_zero_operand_is_the_zero_at_the_sum_of_valuations` pins it). |
| `src/arith.rs:357` `pow`, `e < 0` | `<` to `<=` | For `e = 0` the inverse of a unit always exists, and `pow_mod(_, 0, m)` is `1 % m` for any base, so the result is the same 1 (`power_zero_is_one_at_the_relative_precision` pins it). |
| `src/convert.rs:20` `split`, `n < 0` | `<` to `<=` | For `n = 0` the residue `r` is 0 and `(m - 0) % m` is also 0, so both branches give the same value. |
| `src/expansion.rs:170` `to_rational`, `t < 0` | `<` to `<=` | For `t = 0` negating `r` and `t` leaves `t = 0`, and the check `t == 0` on line 178 returns the same `NoValue` error with the same text. |
| `src/gamma.rs:69` `morita_gamma`, `p > 1 << 20` | `>` to `>=` | Only `p == 2^20` differs, and the prime of a `Padic` is always a prime, which `2^20` is not. |
| `src/gamma.rs:126` `factorial_unit`, `p > 1 << 20` | `>` to `>=` | Only `p == 2^20` differs, and `check_prime("p", p)` on the line above already rejects `2^20` with the same error name `p`. |
| `src/gamma.rs:212` `binomial_padic`, `val > 1 << 30` | `>` to `==` | `binomial_valuation` is the count of carries when `k` and `n - k` are added in base `p` (Legendre/Kummer), at most 64 for `u64` inputs, so `val` is never `2^30` or above and both tests are always false. |
| `src/gamma.rs:212` `binomial_padic`, `val > 1 << 30` | `>` to `>=` | Same fact: `val <= 64 < 2^30`, so the two comparisons always agree. |

## Mutants with a test run over 120 seconds

"No limit" means a changed line can make the loop run with no iteration limit; the code was not
changed in this row. For a function with no loop of its own the long run is in a caller whose
loop waits for a value that the mutant never gives; this row did not trace which caller.

| Location | Mutation | Iteration limit |
|---|---|---|
| `src/expansion.rs:167` `to_rational`, `q * r` | `*` to `/` | No limit: the `while r > bound` loop has no cap, and `old_r - q / r` is no longer a smaller remainder, so `r` need not fall below the bound. |
| `src/gamma.rs:78` `morita_gamma`, `(1 << 20) / p` | `/` to `*` | The `while` loop stops (`power` grows by `p >= 2`), but `cap` grows, so the `for j in 1..n` loop can run near `2^40` steps: a limit exists but it is far too large. |
| `src/gamma.rs:79` `morita_gamma`, `power *= p` | `*=` to `/=` | No limit: `power` becomes 0 and stays 0, so `power <= (1 << 20) / p` is always true; only the overflow check on `cap += 1` (debug builds) stops it. |
| `src/gamma.rs:141` `factorial_unit`, `n % m` | `%` to `+` | The first loop stops after at most 64 quotients, but the remainder `n + m` can be near `2^64`, and the `while j < remainder` sweep runs that many steps. |
| `src/gamma.rs:141` `factorial_unit`, `n % m` | `%` to `/` | Same: the remainder `n / m` can be near `2^64 / m`, and the sweep has no cap other than that value. |
| `src/gamma.rs:149` `factorial_unit`, `j += 1` | `+=` to `*=` | No limit: `j` starts at 0 and `j *= 1` keeps it 0, so `while j < remainder` never ends for a positive remainder. |
| `src/modular.rs:12` `low` | replace with 0 | `low` has no loop; every `mul_mod` gives 0, and the long run is in a caller loop. |
| `src/modular.rs:12` `low` | replace with 1 | `low` has no loop; every `mul_mod` gives 1, and the long run is in a caller loop. |
| `src/modular.rs:17` `mul_mod` | replace with 0 | No loop; the long run is in a caller loop. |
| `src/modular.rs:17` `mul_mod` | replace with 1 | No loop; the long run is in a caller loop. |
| `src/modular.rs:17` `mul_mod`, `a * b` | `*` to `+` | No loop; the long run is in a caller loop. |
| `src/modular.rs:17` `mul_mod`, `% m` | `%` to `+` | No loop; the result is not reduced, and the long run is in a caller loop. |
| `src/modular.rs:17` `mul_mod`, `% m` | `%` to `/` | No loop; the long run is in a caller loop. |
| `src/modular.rs:22` `pow_mod` | replace with 0 | No loop after the change; the long run is in a caller loop. |
| `src/modular.rs:22` `pow_mod` | replace with 1 | No loop after the change; the long run is in a caller loop. |
| `src/modular.rs:22` `pow_mod`, `b % m` | `%` to `/` | The `while e > 0` loop is limited to the 64 bits of `e`; the long run is in a caller loop. |
| `src/modular.rs:24` `pow_mod`, `1 % m` | `%` to `/` | The loop is limited to the 64 bits of `e`; the long run is in a caller loop. |
| `src/modular.rs:25` `pow_mod`, `e > 0` | `>` to `<` | `e` is a `u64`, so `e < 0` is false and the loop never runs; the long run is in a caller loop. |
| `src/modular.rs:25` `pow_mod`, `e > 0` | `>` to `==` | No limit: for `e = 0` the loop runs and `e >>= 1` keeps `e = 0`, so `e == 0` stays true. |
| `src/modular.rs:25` `pow_mod`, `e > 0` | `>` to `>=` | No limit: `e >= 0` is always true for a `u64`. |
| `src/modular.rs:26` `pow_mod`, `e & 1` | `&` to `^` | The loop is still limited to the 64 bits of `e`; the long run is in a caller loop. |
| `src/modular.rs:30` `pow_mod`, `e >>= 1` | `>>=` to `<<=` | Limited: each `<<= 1` moves the bits up, so `e` is 0 after at most 64 passes; the long run is in a caller loop. |
| `src/modular.rs:40` `inv_mod`, `r0 / r1` | `/` to `%` | No limit: the `while r1 != 0` loop has no cap, and with `q = r0 % r1` the pair can cycle (for `(5, 3)` it reaches `(2, 1)` twice). |
| `src/modular.rs:41` `inv_mod`, `q * r1` | `*` to `/` | No limit: the `while r1 != 0` loop has no cap, and `r0 - q / r1` is no longer a smaller remainder. |
| `src/modular.rs:107` `split_valuation`, `n != 0 && ...` | `&&` to `\|\|` | No limit: once `n` is 0, `n % q == 0` stays true and `n /= q` keeps 0; only the overflow check on `v += 1` (debug builds) stops it. |
