Mutants not caught before this row: 6; killed by this row: 1; listed as equivalent: 5.

Locations use the packet's line numbers and also name the function and the expression.
Production code is unchanged. Test values come from exact mathematics (`C(n, n) = 1`).
Equivalence means the same public results for valid inputs, including errors.
The kill was checked by hand: the mutation was applied, the new tests failed, and the
mutation was undone.

## Killed

| Location | Mutation | Observable difference and test |
|---|---|---|
| `src/gamma.rs:212` `binomial_padic`, `k > n` | `>` to `>=` | `binomial_padic(p, n, n, prec)` returns `InvalidInput` named `k` instead of `C(n, n) = 1`; `binomial_with_k_equal_to_n_is_one` in `tests/mutants_5_gamma_arith.rs`. |

## Equivalent

| Location | Mutation | Why no test can see it |
|---|---|---|
| `src/arith.rs:114` `add`, `!t.is_zero() && v < absolute` | `&&` to `\|\|` | A zero has `absolute_precision() == valuation()` (its `prec` is 0), so `v < absolute` is false for a zero; and a nonzero term with `v >= absolute` adds `unit * p^(v - w)` with `v - w >= r`, which `pow_mod` makes 0 modulo `m = p^r`. |
| `src/arith.rs:114` `add`, `v < absolute` | `<` to `<=` | When `v == absolute` the shift is `v - w = r`, and `pow_mod(p, r, p^r)` is 0, so the term adds 0 to the sum. |
| `src/convert.rs:20` `split`, `n < 0` | `<` to `<=` | For `n = 0` the residue `r` is 0 and `(m - 0) % m` is also 0, so both branches give the same value. |
| `src/gamma.rs:69` `morita_gamma`, `p > 1 << 20` | `>` to `>=` | Only `p == 2^20` differs, and the prime of a `Padic` is always a prime, which `2^20` is not. |
| `src/gamma.rs:126` `factorial_unit`, `p > 1 << 20` | `>` to `>=` | Only `p == 2^20` differs, and `check_prime("p", p)` on the line above already rejects `2^20` with the same error name `p`. |

## Mutants with a test run over 120 seconds

| Location | Mutation | Iteration limit |
|---|---|---|
| `src/arith.rs:117` `add`, `(sum + ...) % m` | `%` to `+` | The loop is `for t in [a, b]`: exactly two passes. Adding `m` does not change the sum modulo `m`, and `Padic::normalized` reduces it modulo `m` (sum stays below `2^64` because `m <= 2^62`); the long run is outside this loop. |
| `src/arith.rs:229` `mul`, `a.is_zero() \|\| b.is_zero()` | `\|\|` to `&&` | `mul` has no loop. With one zero operand, `r = 0`, `m = 1` and the product residue is 0, so the result is the same zero. |
| `src/arith.rs:357` `pow`, `e < 0` | `<` to `<=` | `pow` has no loop of its own; `pow_mod` loops once per bit of the exponent (at most 64). For `e = 0` the inverse raised to 0 is 1, the same as the unit raised to 0. |
| `src/gamma.rs:78` `morita_gamma`, `(1 << 20) / p` | `/` to `*` | The `while` loop still stops (`power` grows by a factor `p >= 2` toward `2^20 * p`), but `cap` grows, so the `for j in 1..n` loop can run up to about `p^cap` (near `2^40`) steps: a limit exists but it is far too large. |
| `src/gamma.rs:79` `morita_gamma`, `power *= p` | `*=` to `/=` | No limit: `power` becomes 0 and stays 0, so `power <= (1 << 20) / p` is always true; only the overflow check on `cap += 1` (debug builds, after `2^32` passes) stops it. |
| `src/gamma.rs:141` `factorial_unit`, `n % m` | `%` to `+` | The first loop stops after at most 64 quotients, but each remainder becomes `n + m` (up to `2^64`), and the `while j < remainder` sweep runs that many steps: bounded only by the value, not by a cap. |
| `src/gamma.rs:141` `factorial_unit`, `n % m` | `%` to `/` | Same as above: the remainder `n / m` can be near `2^64 / m`, and the sweep has no cap other than that value. |
| `src/gamma.rs:149` `factorial_unit`, `j += 1` | `+=` to `*=` | No limit: `j` starts at 0 and `j *= 1` keeps it 0, so `while j < remainder` never ends for a positive remainder. |
| `src/gamma.rs:212` `binomial_padic`, `k > n` | `>` to `==` | `binomial_padic` has no loop; this mutant is now killed fast by both tests in `tests/mutants_5_gamma_arith.rs` (checked by hand). |
