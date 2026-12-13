12 mutants were not caught before this row; 0 are killed by this row; 12 are listed as equivalent.

Locations below identify the exact expressions in the packet, rather than nearby
operators with different effects. In particular, gamma line 212 tests `val`, not
`k`, and modular line 63 changes `-`, not `>>` or the line 62 subtraction.
The tests in `tests/mutants_11_arith_gamma.rs` exercise observable boundary results;
`convert::mutant_tests::split_zero_has_zero_unit_for_either_sign_branch` exercises
the private zero split. No fixture values were added or changed.

## Equivalent mutants

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| `src/arith.rs:114`, `add`, `!t.is_zero() && valuation < absolute` | `&&` to `\|\|` | A zero has valuation at least the common absolute precision and is still skipped, while any newly included nonzero term has shift at least `r` and contributes zero modulo `p^r`. |
| `src/arith.rs:114`, `add`, `valuation < absolute` | `<` to `<=` | At equality the scale is `p^r`, hence the extra term contributes zero modulo `p^r`. |
| `src/arith.rs:117`, `add`, `(sum + term) % m` | `%` to `+` | The two-term unreduced sum stays below `4m <= 2^64`, and the final `Padic::normalized` reduces it modulo `m`, removing both added multiples of `m`. |
| `src/arith.rs:229`, `mul`, zero predicate | `\|\|` to `&&` | With exactly one zero, the general branch uses relative precision zero and modulus one, yielding the same zero with the already checked sum of valuations. |
| `src/arith.rs:357`, `pow`, `e < 0` | `<` to `<=` | At exponent zero a nonzero unit has an inverse, and either base raised to zero gives one with the same precision. |
| `src/convert.rs:20`, `split`, `n < 0` | `<` to `<=` | At zero `r = 0`, so the added branch returns `(m - 0) % m = 0`, the same unit. |
| `src/expansion.rs:170`, `to_rational`, `t < 0` | `<` to `<=` | If `t` were zero, negation leaves it zero and the subsequent `t == 0` check returns the same error regardless of the numerator sign. |
| `src/gamma.rs:69`, `morita_gamma`, `p > 1 << 20` | `>` to `>=` | Only the composite `2^20` differs, and no valid `Padic` can have that prime. |
| `src/gamma.rs:126`, `factorial_unit`, `p > 1 << 20` | `>` to `>=` | The preceding `check_prime` already rejects the only changed input, the composite `2^20`. |
| `src/gamma.rs:212`, `binomial_padic`, `val > 1 << 30` | `>` to `==` | The binomial valuation counts base-p carries of u64 arguments and is at most 64, so neither comparison can be true. |
| `src/gamma.rs:212`, `binomial_padic`, `val > 1 << 30` | `>` to `>=` | The same carry bound is strictly below `2^30`, so both comparisons are false. |
| `src/modular.rs:63`, `is_prime`, `(n - 1) >> s` | `-` to `/` | After small-factor rejection n is odd and `s = trailing_zeros(n - 1) >= 1`, so `(n / 1) >> s` equals `(n - 1) >> s`. |

## Timeout audit (all 24 packet entries)

An explicit iteration counter is distinct from termination by a decreasing
integer. The real code terminates on valid inputs; this table describes the
changed code. Overflow panics are not iteration limits. No production fixes
are made here. A finite range can still be impractically large.

| Location | Mutation | Iteration limit and termination |
|---|---|---|
| `src/expansion.rs:167`, `to_rational`, `q * r` | `*` to `/` | No counter: the Euclidean remainder need not decrease; an unchanged state can repeat (for example unit 2 modulo 5). |
| `src/expansion.rs:218`, `step` | return `Ok(())` | No loop in `step`; both Mahler callers use finite nested ranges with input length at most 64, so the changed step cannot make those loops infinite. |
| `src/gamma.rs:78`, `morita_gamma`, cap condition | `/` to `*` | No counter, but `power *= p` grows toward a finite threshold at most `2^40`; the later product is a finite range, potentially near `2^60` terms. |
| `src/gamma.rs:141`, `factorial_unit`, `n % m` | `%` to `+` | The quotient loop has 64 slots; the prefix sweep still increments j toward a finite remainder, but that remainder can approach `u64::MAX` (or addition can panic). |
| `src/gamma.rs:141`, `factorial_unit`, `n % m` | `%` to `/` | The quotient loop has 64 slots; the prefix sweep is finite but its upper bound can approach `u64::MAX / m`. |
| `src/gamma.rs:149`, `factorial_unit`, `j += 1` | `+=` to `*=` | No counter: j starts at zero and multiplication by one keeps it zero forever for a positive remainder. |
| `src/modular.rs:12`, `low` | return 0 | No local loop; the constant corrupts pow_mod and leaves the non-residue search in `roots.rs:118` or `:230` without a matching value or iteration cap. |
| `src/modular.rs:12`, `low` | return 1 | No local loop; the constant corrupts pow_mod and leaves the non-residue search in `roots.rs:118` or `:230` without a matching value or iteration cap. |
| `src/modular.rs:17`, `mul_mod` | return 0 | No local loop; pow_mod still has at most 64 shifts, but the non-residue searches in `roots.rs:118` and `:230` have no cap and cannot find p-1 from this constant result. |
| `src/modular.rs:17`, `mul_mod` | return 1 | No local loop; pow_mod still has at most 64 shifts, but the non-residue searches in `roots.rs:118` and `:230` have no cap and cannot find p-1 from this constant result. |
| `src/modular.rs:17`, `mul_mod`, remainder | `%` to `+` | No local loop; the result can cease to be a reduced residue, and the dependent non-residue searches in `roots.rs:118` and `:230` have no iteration cap. |
| `src/modular.rs:17`, `mul_mod`, remainder | `%` to `/` | No local loop; pow_mod remains bounded by 64 shifts, but its callers at `roots.rs:118` and `:230` have no cap if the required non-residue never appears. |
| `src/modular.rs:22`, `pow_mod` | return 0 | Replacing the body removes its loop; the non-residue searches in `roots.rs:118` and `:230` have no cap and can never see p-1 for an odd prime from this constant. |
| `src/modular.rs:22`, `pow_mod` | return 1 | Replacing the body removes its loop; the non-residue searches in `roots.rs:118` and `:230` have no cap and can never see p-1 for an odd prime from this constant. |
| `src/modular.rs:22`, `pow_mod`, `b % m` | `%` to `/` | No explicit counter, but e still shifts right to zero in at most 64 iterations. |
| `src/modular.rs:24`, `pow_mod`, `1 % m` | `%` to `/` | No explicit counter, but e still shifts right to zero in at most 64 iterations. |
| `src/modular.rs:25`, `pow_mod`, `e > 0` | `>` to `<` | Unsigned e cannot be negative, so the loop executes zero times and returns 1; the non-residue searches in `roots.rs:118` and `:230` then have no cap and no matching value. |
| `src/modular.rs:25`, `pow_mod`, `e > 0` | `>` to `==` | No limit: when initially zero, e remains zero forever. |
| `src/modular.rs:25`, `pow_mod`, `e > 0` | `>` to `>=` | No limit: an unsigned e is always at least zero and stays zero after its bits are exhausted. |
| `src/modular.rs:26`, `pow_mod`, `e & 1` | `&` to `^` | No explicit counter, but the unchanged right shift bounds the loop to 64 passes. |
| `src/modular.rs:30`, `pow_mod`, `e >>= 1` | `>>=` to `<<=` | No explicit counter, but all bits shift out of the u64 in at most 64 passes, leaving zero. |
| `src/modular.rs:40`, `inv_mod`, `r0 / r1` | `/` to `%` | No limit: the Euclidean pair can cycle, for example (2, 1) returns to itself after four passes. |
| `src/modular.rs:41`, `inv_mod`, `q * r1` | `*` to `/` | No limit: the new remainder need not decrease, for example (3, 2) and (2, 3) alternate. |
| `src/modular.rs:107`, `split_valuation` | `&&` to `\|\|` | No limit: division eventually reaches zero, after which the condition remains true and only a debug counter-overflow panic stops it. |

The loop audit identifies possible nontermination from the changed expressions,
not a proof that every historical timeout was a hang; helper replacements have
no local loop and a slow caller is not automatically an infinite caller.

For the remaining pow_mod arithmetic changes, its own 64-shift termination
argument does not bound its callers: the non-residue searches at
`src/roots.rs:118` and `:230`, and the Tonelli loops at `:124` and `:127`,
have no explicit iteration cap. This identifies possible propagation paths,
without claiming to reproduce the historical timing measurements.

## Validation

Cargo-mutants 27.1.0 completed the focused run of all twelve exact packet
expressions with `--no-shuffle -j 2 -- --lib --test mutants_11_arith_gamma`:
**12 tested, 12 missed, 0 caught, 0 timed out** in nine minutes (exit 2 is the
expected result for equivalent survivors). Selection used the locations and
replacement operators in the table above. The unmutated focused tests passed;
the integration suite took 0.17 seconds in its initial run.

The initial unrestricted command discovered 309 mutants and passed its
unmutated baseline (39 seconds build, 42 seconds tests), but was interrupted
before completing the scan. At the observed build rate the full scan cannot
fit this session. A longer unrestricted run is still required to check for
additional survivors beyond the twelve packet entries; no full-scan result
is claimed here. Two workers respect the repository CPU limit.

The project gate did not reach `GATE GREEN` in this session. Its first run
passed Rust, no_std and C checks, then failed because staticcheck tried to
write its default cache on a read-only filesystem. Staticcheck passed with
`XDG_CACHE_HOME="$PWD/target/gate-cache"`; the unchanged gate rerun passed
Go lint and race tests but was interrupted during Go cross builds at the
session limit. The complete gate remains required with that writable cache.
