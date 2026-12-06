Mutants not caught before this row: 20; killed by this row: 1; listed as equivalent: 19.

Locations below use the packet's line numbers and identify the expression as well.
Production code is unchanged. Values in the tests follow exact integer arithmetic,
not a new fixture. Equivalence means identical public results for valid inputs,
including errors, rather than identical execution time or internal step counts.

## Killed

| Location | Mutation | Observable difference and test |
|---|---|---|
| `src/expansion.rs:162`, `to_rational`, `(m - 1) / 2` | `-` to `/` | At modulus 2 the specified reconstruction bound is 0, whereas the mutant admits the fraction 1/1; `reconstruction_requires_a_nonzero_uniqueness_bound` in `tests/mutants_3_hensel_arith.rs` requires `NoValue`. |

## Equivalent

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| `src/arith.rs:114`, `add`, operand guard | `&&` to `||` | A zero contributes unit 0, while a nonzero operand with valuation at least the output absolute precision contributes a multiple of the output modulus, so the additional terms vanish and their nonnegative shifts fit `u64`. |
| `src/arith.rs:114`, `add`, valuation comparison | `<` to `<=` | At equality the shift is exactly the output relative precision, so `pow_mod` returns 0 modulo that prime power. |
| `src/arith.rs:117`, `add`, sum reduction | `%` to `+` | The two summands remain congruent modulo `m`, the final `Padic::normalized` reduces again, and even the unreduced two-operand sum is at most `4*m-2 < 2^64`. |
| `src/arith.rs:229`, `mul`, zero guard | `||` to `&&` | With exactly one zero, the fallthrough has relative precision 0 and modulus 1, so normalization returns the same zero and valuation as the original early return. |
| `src/arith.rs:357`, `pow`, inverse selection | `<` to `<=` | The added case is exponent 0 on a nonzero unit, whose inverse exists and whose zeroth power is the same 1 modulo `m`. |
| `src/convert.rs:20`, `split`, sign selection | `<` to `<=` | Public callers skip a zero numerator and reject a zero denominator, and even a direct zero input has remainder 0 and identical signed residues. |
| `src/expansion.rs:170`, `to_rational`, sign selection | `<` to `<=` | Euclidean denominator coefficients begin at 0 and 1, and each subsequent coefficient has opposite sign to its nonzero predecessor and magnitude at least 1, so the current `t` never equals 0. |
| `src/gamma.rs:69`, `morita_gamma`, prime cap | `>` to `>=` | A `Padic` prime cannot equal the composite boundary `2^20`. |
| `src/gamma.rs:126`, `factorial_unit`, prime cap | `>` to `>=` | `check_prime` rejects the composite boundary `2^20` before this comparison. |
| `src/gamma.rs:212`, `binomial_padic`, valuation cap | `>` to `==` | Kummer carries for two `u64` summands bound the binomial valuation by 64, below `2^30`, so both comparisons are false. |
| `src/gamma.rs:212`, `binomial_padic`, valuation cap | `>` to `>=` | The binomial valuation is at most 64 for `u64` inputs, so equality to `2^30` is unreachable. |
| `src/hensel.rs:47`, `check_trial`, prime cap | `>` to `>=` | `check_prime` rejects `MAX_TRIAL_PRIME = 2^20` before this comparison. |
| `src/hensel.rs:111`, `lift`, Newton loop | `<` to `<=` | At equality the root already solves the polynomial modulo `m`, so the extra Newton correction is 0 and the normalized result is unchanged. |
| `src/hensel.rs:217`, `general_derivative`, evaluation argument | `%` to `+` | Horner evaluation uses modular products, so congruent arguments give the same derivative, and `a0 + modulus <= 2^63` cannot overflow. |
| `src/hensel.rs:283`, `hensel_lift_general`, evaluation argument | `%` to `+` | The polynomial is evaluated modulo `modulus` in either case and `a0 + modulus <= 2^63`, so the condition is unchanged. |
| `src/hensel.rs:287`, `hensel_lift_general`, initial root | `%` to `+` | Congruent starting roots produce the same modular Newton correction and final residue, and the largest intermediate addition is at most `3*2^62`, below `2^64`. |
| `src/hensel.rs:289`, `hensel_lift_general`, Newton loop | `<` to `<=` | At equality the polynomial value has valuation at least `prec+2*d`, so any extra correction is divisible by the output modulus `p^prec`. |
| `src/hensel.rs:297`, `hensel_lift_general`, output reduction | `%` to `+` | `Padic::normalized` reduces modulo `output_modulus` again, and adding it to the bounded root cannot overflow `u64`. |
| `src/modular.rs:63`, `is_prime`, `(n - 1) >> s` | `-` to `/` | Trial division has excluded even `n`, so `s >= 1` and shifting removes the sole differing low bit of `n` and `n-1`. |

## Timeout audit

These are termination arguments from the code, not attempts to run an unbounded
mutant for 120 seconds. A data-dependent termination argument is distinguished
from an explicit iteration cap. Arithmetic panics can stop a mutant sooner.
The original algorithms terminate; no production defect was found.

| Location | Mutation | Limit and termination |
|---|---|---|
| `src/expansion.rs:167`, `to_rational`, denominator recurrence | `*` to `/` | The unchanged nonnegative Euclidean remainders strictly decrease, so the loop remains finite; the changed denominator can instead cause division by zero. |
| `src/gamma.rs:78`, `morita_gamma`, cap calculation | `/` to `*` | Still finite: `power` multiplies by `p >= 2` until it exceeds `2^20*p <= 2^40`, with the next power at most `2^60`, though the resulting product sweep can become impractically large. |
| `src/gamma.rs:141`, `factorial_unit`, remainder | `%` to `+` | The outer array has exactly 64 entries and the sweep increments `j` toward a finite remainder, but the mutation loses the `2^20` sweep bound and can overflow or require nearly `2^64` iterations. |
| `src/gamma.rs:141`, `factorial_unit`, remainder | `%` to `/` | The 64-entry array remains fixed and `j` increases toward each finite quotient, but the sweep loses the `2^20` bound and can require nearly `2^63` iterations. |
| `src/gamma.rs:149`, `factorial_unit`, sweep increment | `+=` to `*=` | **No limit:** `j` starts at 0 and multiplication by 1 leaves it there when a remainder is positive. |
| `src/hensel.rs:117`, `lift`, precision update | `*=` to `/=` | **No limit:** division sends `digits` from 1 to 0, which never reaches a positive target precision. |
| `src/hensel.rs:288`, `hensel_lift_general`, initial precision | `+` to `*` | **No limit:** `digits = d` makes `2*digits-d` stay at `d`, below `prec+d`. |
| `src/hensel.rs:295`, `hensel_lift_general`, precision update | `*` to `/` | **No limit:** for `d=0` the update `2/digits` cycles between 1 and 2 and never reaches a target above 2. |
| `src/hensel.rs:295`, `hensel_lift_general`, precision update | `-` to `/` | **No limit:** for `d=2` the update `2*digits/d` leaves initial `digits=3` fixed; for `d=0` it panics. |
| `src/modular.rs:12`, `low` | return 0 | No loop in `low`; callers can lose their modular invariants, so this replacement supplies no termination guarantee for caller loops. |
| `src/modular.rs:12`, `low` | return 1 | No loop in `low`; callers can lose their modular invariants, so this replacement supplies no termination guarantee for caller loops. |
| `src/modular.rs:17`, `mul_mod` | return 0 | No loop in `mul_mod`; `pow_mod` still has at most 64 iterations, but dependent caller loops can lose their progress conditions. |
| `src/modular.rs:17`, `mul_mod` | return 1 | No loop in `mul_mod`; `pow_mod` still has at most 64 iterations, but dependent caller loops can lose their progress conditions. |
| `src/modular.rs:17`, `mul_mod`, product reduction | `%` to `+` | No loop in `mul_mod`; overflow or an out-of-range saturated result can break downstream modular invariants and caller termination arguments. |
| `src/modular.rs:17`, `mul_mod`, product reduction | `%` to `/` | No loop in `mul_mod`; the incorrect quotient can break downstream modular invariants and caller termination arguments. |
| `src/modular.rs:22`, `pow_mod` | return 0 | The replacement contains no loop, but downstream algorithms can lose progress when their modular power is wrong. |
| `src/modular.rs:22`, `pow_mod` | return 1 | The replacement contains no loop, but downstream algorithms can lose progress when their modular power is wrong. |
| `src/modular.rs:24`, `pow_mod`, base reduction | `%` to `/` | The exponent still shifts right, so this loop has at most 64 iterations. |
| `src/modular.rs:25`, `pow_mod`, loop condition | `>` to `<` | Unsigned `e < 0` is false, so this loop runs zero iterations. |
| `src/modular.rs:25`, `pow_mod`, loop condition | `>` to `==` | **No limit:** starting with exponent 0 leaves it at 0 forever. |
| `src/modular.rs:25`, `pow_mod`, loop condition | `>` to `>=` | **No limit:** every unsigned exponent satisfies `e >= 0`, including after right shifts reach 0. |
| `src/modular.rs:26`, `pow_mod`, parity test | `&` to `^` | The unchanged exponent shifts right to 0 in at most 64 iterations. |
| `src/modular.rs:30`, `pow_mod`, exponent update | `>>=` to `<<=` | Left shifts discard high bits, reaching 0 in at most 64 iterations, so this particular mutation remains bounded. |
| `src/modular.rs:40`, `inv_mod`, quotient | `/` to `%` | **No limit:** the changed update need not decrease remainders, for example `(r0,r1)=(2,1)` cycles through `(1,2)`, `(2,-1)`, `(-1,2)` and back to `(2,1)`, with bounded alternating coefficients. |
| `src/modular.rs:41`, `inv_mod`, remainder update | `*` to `/` | **No limit:** starting from `(r0,r1)=(3,2)` alternates with `(2,3)`, until coefficient overflow in checked builds; there is no iteration cap. |
| `src/modular.rs:107`, `split_valuation`, loop guard | `&&` to `||` | **No limit:** a nondivisible positive value eventually becomes 0, then `0 % q == 0` keeps the loop running, until counter overflow panics in checked builds. |

## Validation

The unrestricted command discovered 518 mutants and passed its unmutated baseline;
it was interrupted to keep within the session budget. The final repeat restricts the
mutation names to the 20 specified survivors and runs
`--test mutants_3_hensel_arith`, while the gate checks the full workspace.
It uses two workers, an explicit 120-second timeout, and a process-local
`TMPDIR` under `target/tmp` because the system temporary volume filled up.
Earlier interrupted, timed-out, or space-failed passes are not kill evidence.
Results are recorded below.

For modular helper replacements, the relevant caller is `src/roots.rs`'s
`tonelli`: the nonresidue search and the inner repeated-squaring search have no
explicit iteration cap and rely on correct modular powers and products. A helper
mutation can remove those mathematical progress guarantees; a timeout there is
not evidence that the helper itself contains a loop.

The final focused cargo-mutants 27.1.0 run completed: **20 tested, 19 missed,
1 caught, no timeouts or unviable mutants** (5 minutes; exit 2 reflects the
19 equivalent survivors). Every reported survivor has a row above. The unmutated
regression file passed all four tests, including the common helper check, in
0.03 seconds in the initial focused test run. The unrestricted 518-mutant scan
was not completed; this report claims coverage of the packet's 20 survivors.

The project gate did **not** reach `GATE GREEN` within the session. Its final
retry passed Rust workspace and no_std tests, validation reporting, documentation,
microcontroller and C checks, Go checks and cross-builds, all 6291 Perl tests,
WebAssembly's 6821-row equal-bit replay and example, and Python lint. It was
interrupted during `python/tests` at the session deadline; the remaining Python,
MATLAB, Excel and XLL stages need a full gate run. The successful retry environment
used `TMPDIR=target/tmp`, `XDG_CACHE_HOME=target/cache`,
`GOCACHE=target/cache/go-build`, and `GOLANGCI_LINT_CACHE=target/cache/golangci-lint`
(all resolved to absolute checkout paths), avoiding full or read-only default
locations without changing repository configuration.
