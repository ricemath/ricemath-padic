Mutants not caught before this row: 38; killed by this row: 1; listed as equivalent: 37 (and 1 more from the time-out list, src/hensel.rs:47 `>` to `>=`).

# Surviving mutants of `src/roots.rs`, `src/logexp.rs` and `src/hensel.rs`

Run: `cargo mutants -p ricemath-padic -f src/roots.rs -f src/logexp.rs -f src/hensel.rs --no-shuffle -j 4`
(cargo-mutants 27.1.0). New tests: `tests/mutants_4_roots_logexp.rs`.

## Killed by this row

| Location | Mutation | Test |
|---|---|---|
| src/logexp.rs:371 (`is_nth_power`) | `%` to `+` | `nth_power_test_accepts_valuation_zero` (4 is a square with valuation 0) |

## Equivalent mutants

| Location | Mutation | Why the result is the same |
|---|---|---|
| src/roots.rs:97 (`sqrt`) | `u % p` to `u + p` | `tonelli` uses `pow_mod`, which reduces its base modulo `p` first (`src/modular.rs`). |
| src/roots.rs:102 (`sqrt`) | `<` to `<=` | One more Newton step on a root that is exact modulo `m` gives `(y + u/y)/2 = y`, so `y` does not change. |
| src/roots.rs:104 (`sqrt`) | `% m` to `+ m` | `mul_mod` reduces the `u128` product modulo `m`, and `(a + m) b = a b mod m`; `a + m < 2^64`. |
| src/roots.rs:107 (`sqrt`) | `(p - 1) / 2` to `(p / 1) / 2` | For odd `p`, `p / 2 = (p - 1) / 2` in integer division. |
| src/roots.rs:116 (`tonelli`) | `(p - 1) >> s` to `(p / 1) >> s` | `p - 1 = q 2^s` with `s >= 1`, so `p >> s = q` as well. |
| src/roots.rs:118 (`tonelli`) | `(p - 1) / 2` to `(p / 1) / 2` | For odd `p`, `p / 2 = (p - 1) / 2`. |
| src/roots.rs:181 (`is_square`) | `x.unit() % x.prime()` to `+` | `pow_mod` reduces its base modulo `p` first. |
| src/roots.rs:181 (`is_square`) | `(x.prime() - 1) / 2` to `(x.prime() / 1) / 2` | The line is reached only for odd `p`, where `p / 2 = (p - 1) / 2`. |
| src/roots.rs:230 (`least_non_residue`) | `(p - 1) / 2` to `(p / 1) / 2` | The function is called only for odd `p`, where `p / 2 = (p - 1) / 2`. |
| src/roots.rs:238 (`is_non_residue`) | `t % p` to `t + p` | `pow_mod` reduces its base modulo `p` first. |
| src/roots.rs:238 (`is_non_residue`) | `(p - 1) / 2` to `(p / 1) / 2` | The function is called only for odd `p`, where `p / 2 = (p - 1) / 2`. |
| src/roots.rs:274 (`hilbert_symbol`) | `% 2` to `+ 2` on the valuation of `a` | Only the parity of `al` enters `odd(sum)`, `al + 2` has the same parity, and `be <= 1` with `|v| <= 2^30` keeps every product in `u32`. |
| src/roots.rs:275 (`hilbert_symbol`) | `% 2` to `+ 2` on the valuation of `b` | Same as line 274 with the roles of `a` and `b` swapped. |
| src/roots.rs:288 (`hilbert_symbol`) | `(p - 1) / 2` to `(p / 1) / 2` | This branch is for odd `p`, where `p / 2 = (p - 1) / 2`. |
| src/roots.rs:404 (`hasse_invariant`) | `*=` to `/=` | `hilbert_symbol` returns only `1` or `-1`, and `x / h = x * h` for these values. |
| src/logexp.rs:69 (`log1p`) | `2 * r + 70` to `2 + r + 70`, `2 / r + 70`, `2 * r * 70` | A term with `k s - v_p(k) >= r` is skipped; with `s >= 1` (`s >= 2` at `p = 2`) and `p^r <= 2^62` every kept term has `k <= 70`, and all three bounds are at least 70. |
| src/logexp.rs:73 (`log1p`) | `<` to `<=` | The extra term with exponent `r` is a multiple of `p^r = m`, so it adds 0 modulo `m`. |
| src/logexp.rs:129 (`log`) | `unit % 4 == 1` to `unit + 4 == 1`, `unit / 4 == 1`, `unit % 4 != 1` | The branch only chooses `w = u` or `w = -u mod 2^r`, and `log(-u) = log(u)` because `log(-1) = 0`; `log1p` sums the series exactly for any `t` with `v(t) >= 1`. |
| src/logexp.rs:132 (`log`) | `m - unit` to `m + unit` | `w = m + unit = unit mod m`, `log1p` only uses `t^k` modulo `m`, and `log(unit) = log(-unit)` because `log(-1) = 0`. |
| src/logexp.rs:195 (`exp`) | `2 * b + 1` to `2 * b * 1`, `2 * b - 1` | A term with `k v - v_p(k!) >= b` is skipped, and `v_p(k!) <= (k - 1)/(p - 1)` makes every kept term have `k < b + 1 <= 2b - 1` for `b >= 2`. |
| src/logexp.rs:201 (`exp`) | `<` to `<=` | The extra term with exponent `b` is a multiple of `p^b = m`, so it adds 0 modulo `m`. |
| src/logexp.rs:340 (`nth_root_count`) | `p > 1 << 20` to `>=` | `check_prime` runs first, and `2^20` is not prime, so `p = 2^20` never reaches this line. |
| src/hensel.rs:111 (`lift`) | `<` to `<=` | One more Newton step on a root exact modulo `m` has `value = 0`, so the correction is 0. |
| src/hensel.rs:217 (`general_derivative`) | `a0 % modulus` to `a0 + modulus` | `evaluate` uses `mul_mod` (product in `u128`, reduced modulo `m`), so `x + m` and `x` give the same residues. |
| src/hensel.rs:283 (`hensel_lift_general`) | `a0 % modulus` to `a0 + modulus` | Same as line 217: `evaluate` reduces every product modulo `m`. |
| src/hensel.rs:287 (`hensel_lift_general`) | `a0 % quotient_modulus` to `+` | Both starts agree modulo `p^(prec + d)`; the first Newton step reduces `root`, and if there is no step, `root % output_modulus` removes the multiple of `p^(prec + d)`. |
| src/hensel.rs:289 (`hensel_lift_general`) | `<` to `<=` | One more Newton step on a converged root has `value / divisor = 0` modulo `p^(prec + d)`, so the correction is 0. |
| src/hensel.rs:297 (`hensel_lift_general`) | `root % output_modulus` to `+` | `Padic::normalized` reduces the residue modulo `p^prec` (`src/padic.rs`). |
| src/hensel.rs:537 (`roots_in_zp`) | `&&` to `\|\|` | With `d = 64` the class is split further until `next` reaches the largest modulus `p^k <= 2^62`, where the value of a simple root is 0 modulo that modulus, so `general_derivative` runs and the same root is lifted (depth stays below 63, under the limit of line 554). |
| src/hensel.rs:554 (`roots_in_zp`) | `2 * prec + 64` to `2 + prec + 64`, `2 / prec + 64`, `2 * prec * 64` | `next = step * p <= modulus <= 2^62` stops the descent with an error before depth 63, so a bound of 64 or more is never reached. |

## Mutants with a test run over 120 seconds

"No limit" means that the changed line can make the loop run with no iteration limit; the code is
not changed in this row.

| Location | Mutation | Iteration limit |
|---|---|---|
| src/hensel.rs:46 (`check_trial`) | body to `Ok(())` | No practical limit: the trial loops run over all `p` residues, and without the check `p` can be near `2^62`. |
| src/hensel.rs:47 (`check_trial`) | `>` to `==` | No practical limit: primes above `2^20` pass, as for line 46. |
| src/hensel.rs:47 (`check_trial`) | `>` to `>=` | Bounded and equivalent: `check_prime` runs first and `2^20` is not prime, so the same primes pass; the run after this row reports it as MISSED, not TIMEOUT. |
| src/hensel.rs:117 (`lift`) | `digits *= 2` to `/=` | No limit: `digits` becomes 0 and `while digits < prec` never ends. |
| src/hensel.rs:288 (`hensel_lift_general`) | `d + 1` to `d * 1` | No limit when `d = 0`: `digits = 2 * 0 - 0` stays 0. |
| src/hensel.rs:295 (`hensel_lift_general`) | `2 * digits` to `2 / digits` | No limit: `digits` does not grow past 2. |
| src/hensel.rs:295 (`hensel_lift_general`) | `- d` to `/ d` | No limit when `d = 2` (`digits` does not change); division by zero when `d = 0`. |
| src/hensel.rs:393 (`newton_polygon`) | `count - 2` to `count / 2` | Bounded: each pass of `while count >= 2` decreases `count` or breaks. |
| src/hensel.rs:398 (`newton_polygon`) | `> 0` to `>= 0` | Bounded: each pass decreases `count` or breaks. |
| src/hensel.rs:401 (`newton_polygon`) | `count -= 1` to `/=` | No limit: `count / 1` does not change, so `while count >= 2` never ends. |
| src/hensel.rs:411 (`turn`) | body to `0`, to `1` | Bounded: the `newton_polygon` loop decreases `count` or breaks; later loops in callers can run long on the wrong hull. |
| src/hensel.rs:412 (`turn`) | `-` to `+` | Bounded in `newton_polygon`, as for line 411. |
| src/hensel.rs:466 (`root_valuations`) | `divisor % remainder` to `/` | No limit: the Euclid loop can repeat a pair, for example `(1, 1)`. |
| src/hensel.rs:522 (`roots_in_zp`) | `depth -= 1` to `/=` | No limit: `depth` does not change, so the same finished frame is read again and again. |
| src/hensel.rs:526 (`roots_in_zp`) | `frame.2 += 1` to `*=` | No limit: the digit stays 0, so the same class is tried again and again. |
| src/logexp.rs:46 (`split`) | `k % p` to `k / p` | No limit: for `k < p` the value `k` becomes 0 and stays 0 (only a `u32` overflow of `valuation` after `2^32` passes stops it). |
| src/logexp.rs:47 (`split`) | `k /= p` to `%=` | No limit: `k` becomes 0 and stays 0, as for line 46. |
| src/logexp.rs:183 (`exp`) | `top += 1` to `*=` | No limit: `top` stays 0 and `prime_power(p, 1)` is always present. |
| src/logexp.rs:280 (`unit_power`) | `== 1` to `!= 1` | No limit: for `unit = 1` the call `split(p, 0)` never ends. |
| src/logexp.rs:348 (`nth_root_count`) | `a % b` to `a / b` | No limit: the Euclid loop can repeat a pair, for example `(1, 1)`. |
| src/roots.rs:97 (`sqrt`) | `u % p` to `u / p` | No limit: `tonelli` of 0 or of a non-residue never reaches `t = 1` or `power = 1`. |
| src/roots.rs:105 (`sqrt`) | `digits *= 2` to `/=` | No limit: `digits` becomes 0. |
| src/roots.rs:116 (`tonelli`) | `p - 1` to `p + 1` | No limit: with a wrong `q`, `t` can avoid 1, and the squaring loop has no bound. |
| src/roots.rs:118 (`tonelli`) | `/ 2` to `% 2`, `* 2`; `p - 1` to `p + 1`, `p / 1` (col 43) | No limit: the search for a non-residue `z` has no bound and its condition can be never true. |
| src/roots.rs:119 (`tonelli`) | `z += 1` to `*=` | No limit when 2 is a residue: `z` stays 2. |
| src/roots.rs:131 (`tonelli`) | `s - i - 1` to `+` or `/` | No limit: a wrong `b` keeps `t != 1`, or the shift overflows. |
| src/roots.rs:230 (`least_non_residue`) | `-` to `+`; `/ 2` to `% 2`, `* 2`; col 43 `-` to `+`, `/` | No limit: the search loop has no bound and its condition can be never true. |
| src/roots.rs:231 (`least_non_residue`) | `n += 1` to `*=` | No limit when 2 is a residue: `n` stays 2. |
