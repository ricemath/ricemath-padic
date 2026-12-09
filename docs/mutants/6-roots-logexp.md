Not caught before this row: 39; killed by this row: 1; listed as equivalent: 38.

# Mutants of `src/roots.rs`, `src/logexp.rs` and `src/hensel.rs` (row 6)

Source list: cargo-mutants 27.1.0 at commit 32b6a0e0e2. The killing test is in
`tests/mutants_6_roots_logexp.rs`.

## Killed

| Location | Mutation | Test |
|---|---|---|
| `src/hensel.rs:537` (`roots_in_zp`) | `&&` to `||` | `double_root_reports_zero_derivative`, `double_root_with_simple_root_reports_zero_derivative`: the mutant sends a double root class down to the capacity limit, so the error reason changes |

## Equivalent

Shared code facts: `mul_mod` reduces its product modulo `m`, and `pow_mod` reduces its base
first (`src/modular.rs`); `evaluate` reads `x` only through `mul_mod`; `Padic::normalized`
reduces the residue modulo `p^prec`; for an odd `p`, `p / 1 / 2 == (p - 1) / 2`.

| Location | Mutation | Why it is equal |
|---|---|---|
| `src/hensel.rs:47` (`check_trial`) | `>` to `>=` | `2^20` is not a prime, and `check_prime` rejects it first. |
| `src/hensel.rs:111` (`lift`) | `<` to `<=` | One more Newton step on a root that is exact modulo `m` has `value = 0`, so the correction is 0. |
| `src/hensel.rs:217` (`general_derivative`) | `%` to `+` | `evaluate` reads `a0 + modulus` only through `mul_mod`, which reduces it, and the sum stays below `2^63`. |
| `src/hensel.rs:283` (`hensel_lift_general`) | `%` to `+` | Same as line 217: `evaluate` reduces `x` through `mul_mod`. |
| `src/hensel.rs:287` (`hensel_lift_general`) | `%` to `+` | Line 294 reduces `root` modulo `quotient_modulus` and line 297 reduces modulo `p^prec`, which divides `quotient_modulus`. |
| `src/hensel.rs:289` (`hensel_lift_general`) | `<` to `<=` | One more Newton step on a converged root has a correction that is 0 modulo `quotient_modulus`. |
| `src/hensel.rs:297` (`hensel_lift_general`) | `%` to `+` | `Padic::normalized` reduces the residue modulo `p^prec`, and `root + p^prec < 2^63`. |
| `src/hensel.rs:554` (`roots_in_zp`) | `*` to `+` | Lines 527-530 make `p^j <= modulus <= 2^62`, so `j <= 62`; the limit `prec + 66` is never reached. |
| `src/hensel.rs:554` (`roots_in_zp`) | `*` to `/` | `j <= 62` (lines 527-530) is below the changed limit `2 / prec + 64 >= 64`. |
| `src/hensel.rs:554` (`roots_in_zp`) | `+` to `*` | `j <= 62` (lines 527-530) is below `2 * prec * 64 >= 128`. |
| `src/logexp.rs:69` (`log1p`) | `*` to `+` | Terms with `k * s - v_p(k) < r` need `k <= r + v_p(k) <= r + 6`, below `r + 72`. |
| `src/logexp.rs:69` (`log1p`) | `*` to `/` | `r <= 62` (`p^r <= 2^62`), so the needed `k <= r + v_p(k) <= 64` is below the bound `70`. |
| `src/logexp.rs:69` (`log1p`) | `+` to `*` | More terms only add terms with `exponent >= r`, which line 73 skips. |
| `src/logexp.rs:73` (`log1p`) | `<` to `<=` | The term with `exponent == r` is multiplied by `p^r = m` and is 0 modulo `m`. |
| `src/logexp.rs:129` (`log`) | `%` to `+` | For `p = 2` and `r >= 2`, `log(-u) = log(u)` and `log(u + 2^r) = log(u)` modulo `2^r`, so the choice of `w` does not change the result. |
| `src/logexp.rs:129` (`log`) | `%` to `/` | Same fact as above: either choice of `w` gives the same logarithm modulo `2^r`. |
| `src/logexp.rs:129` (`log`) | `==` to `!=` | Same fact as above: `log(m - u) = log(u)` modulo `2^r`. |
| `src/logexp.rs:132` (`log`) | `-` to `+` | `log(m + u) = log(u) = log(-u)` modulo `2^r`, because `log(1 + 2^r y)` has valuation at least `r` for `r >= 2`. |
| `src/logexp.rs:195` (`exp`) | `+` to `*` | Terms need `k * v - v_p(k!) < b`, which gives `k <= 2b - 2`; the bound `2b` still covers them. |
| `src/logexp.rs:195` (`exp`) | `+` to `-` | Same bound: the needed `k <= 2b - 2` is covered by `2b - 1`. |
| `src/logexp.rs:201` (`exp`) | `<` to `<=` | The term with `exponent == b` is multiplied by `p^b = m` and is 0 modulo `m`. |
| `src/logexp.rs:340` (`nth_root_count`) | `>` to `>=` | `2^20` is not a prime, and `check_prime` rejects it first. |
| `src/logexp.rs:371` (`is_nth_power`) | `%` to `+` | `pow_mod` reduces its base modulo `p` first. |
| `src/roots.rs:97` (`sqrt`) | `%` to `+` | `tonelli` uses `u` only as a base of `pow_mod`, which reduces it modulo `p`. |
| `src/roots.rs:102` (`sqrt`) | `<` to `<=` | One more Newton step on a root exact modulo `m` gives the same root. |
| `src/roots.rs:104` (`sqrt`) | `%` to `+` | The outer `mul_mod` reduces its first factor, and `y + x + m < 2^64`. |
| `src/roots.rs:107` (`sqrt`) | `-` to `/` | `p` is odd here, so `p / 1 / 2 == (p - 1) / 2`. |
| `src/roots.rs:116` (`tonelli`) | `-` to `/` | `p - 1` has `s >= 1` trailing zero bits, so `p >> s == (p - 1) >> s`. |
| `src/roots.rs:118` (`tonelli`) | `-` to `/` | `p` is odd, so `p / 1 / 2 == (p - 1) / 2`. |
| `src/roots.rs:181` (`is_square`) | `%` to `+` | `pow_mod` reduces its base modulo `p` first. |
| `src/roots.rs:181` (`is_square`) | `-` to `/` | `p` is odd on this line (line 175 returns for 2), so `p / 2 == (p - 1) / 2`. |
| `src/roots.rs:230` (`least_non_residue`) | `-` to `/` | It is called only for odd `p`, so `p / 2 == (p - 1) / 2`. |
| `src/roots.rs:238` (`is_non_residue`) | `%` to `+` | `pow_mod` reduces its base modulo `p` first. |
| `src/roots.rs:238` (`is_non_residue`) | `-` to `/` | It is called only for odd `p`, so `p / 2 == (p - 1) / 2`. |
| `src/roots.rs:274` (`hilbert_symbol`) | `%` to `+` | `al + 2` has the parity of `al`, the other factor is 0 or 1, and with `al <= 2^30 + 2` no sum overflows `u32`; only the parity is read. |
| `src/roots.rs:275` (`hilbert_symbol`) | `%` to `+` | Same as line 274, for `be`. |
| `src/roots.rs:288` (`hilbert_symbol`) | `-` to `/` | `p` is odd in this branch, so `p / 1 / 2 == (p - 1) / 2`. |
| `src/roots.rs:404` (`hasse_invariant`) | `*=` to `/=` | `hilbert_symbol` gives only 1 or -1, and dividing by those is the same as multiplying. |

## Timeouts (over 120 s)

No loop below has an iteration limit. The real code ends for every valid input; each mutant
makes the loop condition stay true for ever, so it runs without a limit.

| Location | Mutation | Iteration limit |
|---|---|---|
| `src/hensel.rs:117` (`lift`) | `*=` to `/=` | None: `digits` drops to 0 and `while digits < prec` never ends. |
| `src/hensel.rs:288` (`hensel_lift_general`) | `+` to `*` | None: with `d = 0`, `digits` stays 0 under line 295. |
| `src/hensel.rs:295` (`hensel_lift_general`) | `*` to `/` | None: `2 / digits - d` stays small, so `digits < prec + d` stays true. |
| `src/hensel.rs:295` (`hensel_lift_general`) | `-` to `/` | None: for `d >= 1`, `2 * digits / d` need not grow (it stays at `digits` for `d = 2`). |
| `src/hensel.rs:401` (`newton_polygon`) | `-=` to `/=` | None: `count /= 1` keeps `count`, so the hull pop loop repeats. |
| `src/hensel.rs:466` (`root_valuations`) | `%` to `/` | None: the gcd loop runs while `remainder != 0`, and `divisor / remainder` can repeat a nonzero value. |
| `src/hensel.rs:522` (`roots_in_zp`) | `-=` to `/=` | None: `depth /= 1` keeps the finished frame, and `loop` reads it again. |
| `src/hensel.rs:526` (`roots_in_zp`) | `+=` to `*=` | None: the digit 0 stays 0, so the frame is never finished. |
| `src/logexp.rs:46` (`split`) | `%` to `/` | None: for `k < p`, `k / p == 0` and then `k` stays 0. |
| `src/logexp.rs:47` (`split`) | `/=` to `%=` | None: `k %= p` gives 0, and `0 % p == 0` for ever. |
| `src/logexp.rs:183` (`exp`) | `+=` to `*=` | None: `top` stays 0 and `prime_power(p, 1)` is always found. |
| `src/logexp.rs:280` (`unit_power`) | `==` to `!=` | None: for unit 1 the mutant calls `split(p, 0)`, and `0 % p == 0` for ever. |
| `src/roots.rs:97` (`sqrt`) | `%` to `/` | None: `tonelli` gets a value that is not a residue, and its `while t != 1` loop does not end. |
| `src/roots.rs:105` (`sqrt`) | `*=` to `/=` | None: `digits` stays 1 and `while digits < r` never ends. |
| `src/roots.rs:116` (`tonelli`) | `-` to `+` | None: a wrong `q` makes `t` never reach 1. |
| `src/roots.rs:118` (`tonelli`) | `/` to `%`, `/` to `*`, `-` to `+`, `-` to `/` | None: the search for `z` never finds `p - 1`. |
| `src/roots.rs:119` (`tonelli`) | `+=` to `*=` | None: `z` stays 2, so for `p = 1 mod 8` (2 is a residue) the loop never ends. |
| `src/roots.rs:131` (`tonelli`) | `-` to `+`, `-` to `/` (both columns) | None: a wrong exponent of `c` makes `t` never reach 1. |
| `src/roots.rs:230` (`least_non_residue`) | `-` to `+`, `/` to `%`, `/` to `*`, `-` to `+`, `-` to `/` | None: the search for `n` never finds `p - 1`. |
| `src/roots.rs:231` (`least_non_residue`) | `+=` to `*=` | None: `n` stays 2, so for `p = 1 mod 8` the loop never ends. |
