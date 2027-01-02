# Performance baseline of the Blood port

This page is for the developers of the library. It records the measurements made before any optimization.
The library code is unchanged since these runs. The gate only compiles `blood/bench/` with `blood check`;
it runs no benchmark and compares no time.

## Environment

| Item | Value |
|---|---|
| Compiler | `blood 0.0.25 (store vintage #e480e909)` |
| Operating system | Linux 7.0.0-1022-gcp |
| Architecture | x86_64, Intel Xeon 2.80 GHz, 32 logical CPUs |
| Build | `blood bench` default (`-O3`, overflow checks kept) |

## How to run

```text
cd <work copy of blood/>          # copy blood/ elsewhere: the tool writes .blood/ (ignored by git)
export BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1
ulimit -v 8388608
nice -n 10 blood bench --save before     # first run
nice -n 10 blood bench --compare before  # later runs
nice -n 10 blood profile example.main --alloc
```

## Benchmarks

`blood/bench/main.blood` holds 40 functions `bench_NAME(mut b: std.perf.Bencher) -> u64`. Inputs are fixed
in source (prime 5 or 11, small integers, precision 8 or 10, small polynomials such as `x^2 - 2`).
Each result feeds the returned sum, so the compiler cannot drop the call.

The library has 46 public functions that compute a result. The 40 benchmarks follow the module order;
the functions that `blood/example/main.blood` uses (`valuation`, `from_rational`, `digits`, `to_rational`)
are among them. Omitted, with no benchmark:

- `teichmuller`, `hilbert_symbol`, `square_class`, `form_discriminant`, `hasse_invariant`, `is_isotropic`

The constructors `Padic.new` and `Padic.zero`, the accessors and `Error.display` are not benchmarked.

## Baseline (before)

Two full runs on one computer (first run saved as `before`, second run compared). Medians in ns per iteration.
No median differs by more than 10 % between the runs (largest: `roots_in_zp` +2.8 %), so no range is given.
The p95 values vary more (for example `sub` 565 and 1142): they show noise from other load, not a change.

| Benchmark | Run 1 | Run 2 |
|---|---|---|
| add | 531.8 | 532.0 |
| binomial_padic | 63992 | 63499 |
| binomial_valuation | 20.33 | 20.32 |
| digits | 2.67 | 2.67 |
| div | 274.6 | 278.1 |
| exp | 6934.9 | 6902.1 |
| factorial_padic | 28087 | 28006 |
| factorial_unit | 28062 | 27982 |
| factorial_valuation | 7.14 | 7.13 |
| from_digits | 9.26 | 9.36 |
| from_integer | 905.8 | 901.0 |
| from_rational | 912.9 | 905.0 |
| hensel_lift | 1012.1 | 1027.4 |
| hensel_lift_general | 5001.8 | 4998.1 |
| inverse | 158.6 | 158.6 |
| is_nth_power | 162.4 | 163.2 |
| is_square | 142.7 | 142.6 |
| log | 15035 | 15045 |
| mahler_coefficients | 1695.4 | 1694.9 |
| mahler_values | 3169.8 | 3167.9 |
| morita_gamma | 680.8 | 680.7 |
| mul | 126.0 | 125.3 |
| neg | 18.21 | 17.74 |
| newton_polygon | 269.3 | 268.8 |
| nth_root | 3482.5 | 3514.3 |
| nth_root_count | 6.92 | 6.91 |
| padic_abs | 915.8 | 927.7 |
| pow | 196.0 | 195.7 |
| principal_root | 11.76 | 11.73 |
| principal_unit | 1397.9 | 1398.1 |
| rational_valuation | 874.7 | 871.5 |
| root_valuations | 278.4 | 278.5 |
| roots_in_zp | 8647.5 | 8888.8 |
| roots_mod_p | 7811.5 | 7807.5 |
| simple_roots | 7863.0 | 7804.2 |
| sqrt | 1847.0 | 1874.0 |
| sub | 549.0 | 550.4 |
| to_rational | 59.75 | 63.63 |
| unit_power | 281.5 | 281.5 |
| valuation | 747.8 | 754.6 |

Peak resident memory was 2.1 to 2.2 MiB for every benchmark.

`blood bench --compare before` reported `CHECKSUM_MISMATCH` for `from_rational`, `rational_valuation` and `sub`.
The checksum sums the results over all iterations, and the iteration count differs between runs, so this is
expected here and is not a change of result.

Caution: `digits` (2.7 ns), `from_digits`, `nth_root_count`, `principal_root` and `factorial_valuation` are
so fast that their fixed input may end in an error or an early return. Check the input before you use
these numbers as evidence of a speed change.

## Profiling findings

- Line samples were not available: the kernel setting `perf_event_paranoid` is 4 on this computer, so
  `blood profile --lines` was not run. The findings below come from `blood bench`, `blood profile --alloc`
  and reading of the code.
- Time: the slowest calls are `binomial_padic` (about 64 us), `factorial_unit` and `factorial_padic`
  (about 28 us each), `log` (about 15 us), `roots_in_zp` (about 8.7 us), `roots_mod_p` and `simple_roots`
  (about 7.8 us) and `exp` (about 6.9 us). The factorial and binomial functions loop over n and are the
  first candidates.
- Allocation: `blood profile example.main --alloc` shows 9 allocations, 512 bytes, 0 buffer copies. All 5
  runtime sites are text output (`std.bytes.of_str`, `Show_for_str`, `Error.display`) and none is in the
  library arithmetic. The library loops do not allocate, so a speed gain must come from less work per
  step, not from fewer allocations.
- The profile lists loop traps (integer overflow checks) in `std.rt` helpers; they are not library code.

## Replay coverage and test counts (for regression checks)

- `node blood/check_modules.mjs` reports `Blood source tests: 71` (Blood tests under `blood/`, now with
  the benchmark member present; the benchmark file has no `test`).
- The replay `check.main` compares every function that the Rust table `examples/blood_table.rs` writes, with
  the bits of Rust. Later changes must keep every compared function, must not lower the compared-line count
  and the test count, and must add no `Not ported` line.

## Refactoring trials

Machine and build as above. Line samples were not available (`perf_event_paranoid` is 4), so `blood profile --lines` was not used.

| Candidate | Target | Result | Kept |
|---|---|---|---|
| `factorial_unit`: sort and sweep only the used remainders, not all 64 slots | `factorial_unit`, `factorial_padic`, `binomial_padic` | 3 runs of `factorial_unit`: 30.7, 39.6, 42.4 us (baseline 28.0 us); `binomial_padic`: 85.7 to 128 us (baseline 64 us). The range is above 10 %, and no run was faster than the baseline. `blood test`: 71 of 71 passed. | No, reverted |

Gain: none. The other hotspots (`log`, `roots_in_zp`, `roots_mod_p`, `exp`) were not changed in this task.
Their code already uses `fails`, borrowed parameters and no allocation, so no measured gain was found. Every module
other than `gamma` is untouched; the limit of 3000 changed lines and 30 files was not reached (this change: about 20 lines, 1 file).
No compiler or tool fault was found, so `blood/COMPILER-BUGS.md` is unchanged. No public signature changed, so no change-log fragment is needed.
