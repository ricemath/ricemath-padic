# Benchmarks

## Modular power for an odd modulus

Method: the ignored test `modular::tests::bench_pow_mod` in `src/modular.rs`. It runs 200,000
calls of `b^e mod m` with a 64-bit odd modulus (`2^64 - 59`) and a 64-bit exponent. It times the
old code (a `u128` remainder after each product) and the Montgomery code on the same inputs, checks
that the results are equal, and prints the mean time of one call. Command:
`cargo test --release --lib bench_pow_mod -- --ignored --nocapture`. Three runs, release build,
x86-64.

Environment of the table below:

- Processor family: x86-64 (the family was not written down in the runs of 2026-12-14; the name of the machine is not given here).
- rustc: not written down for the runs of 2026-12-14. The version used to check this page on 2026-12-27 is `rustc 1.100.0 (0ef1bc386 2026-11-09)`.
- Date of the runs: 2026-12-14 (the date of release 0.1.2).
- Command: `cargo test --release --lib bench_pow_mod -- --ignored --nocapture`.

| Code | Time of one call (64-bit modulus, 64-bit exponent) |
| --- | --- |
| Before (remainder) | about 1.0 microsecond |
| After (Montgomery) | about 0.5 microsecond |

The factor is about 2 (1.9 to 2.2 in three runs on this processor family). It is below the 3 that the first plan named.
The ratio depends on the processor: the same command on a newer x86-64 processor gives about 1.7 times, so the range above holds only for the processor of these runs.
An even modulus keeps the old code, so its time is unchanged. The result bits are equal: the test
`pow_mod_equals_old_code_for_odd_moduli_of_each_bit_length` compares both codes for odd moduli of
every bit length from 2 to 64 and for moduli near the largest value.

## Table batches and SIMD

**Batch selection: none (0 functions).** This is an exact p-adic library, with integer,
rational-pair and `Padic` inputs and results, rather than plain `f64` functions for table
rows. The public signatures in `src/valuation.rs`, `src/convert.rs`, `src/arith.rs`,
`src/expansion.rs`, `src/hensel.rs`, `src/roots.rs`, `src/logexp.rs` and `src/gamma.rs`
are the basis for this choice. The [number-forms index](number-forms.tsv) records no
real-number form for each of these functions. `ExactNumber::to_f64` is an input conversion
helper, not a p-adic table formula.

The table below covers every mathematical function in that index. A SIMD candidate for
this task must mainly use a fixed sequence of floating-point addition, subtraction,
multiplication, division and square root, or an array sum. None meets that criterion.
Even `add`, `mul` and `sqrt` operate on exact p-adic representations, with modular
arithmetic and precision rules; their names do not imply ordinary real arithmetic.

| Functions | SIMD candidate for this task? | Reason |
| --- | --- | --- |
| `valuation`, `rational_valuation`, `factorial_valuation`, `binomial_valuation`, `padic_abs` | No | Integer divisibility and valuation loops; the absolute value is an exact numerator/denominator pair. |
| `from_integer`, `from_rational` | No | Exact residue conversion, valuation extraction and modular inversion. |
| `add`, `sub`, `neg`, `mul`, `div`, `inverse`, `pow` | No | Modular integer arithmetic with normalization and precision tracking; inversion and powers have dependent iterations. |
| `digits`, `from_digits`, `to_rational` | No | Integer digit extraction or accumulation and exact rational reconstruction, rather than a real array sum. |
| `mahler_coefficients`, `mahler_values` | No | Whole-array algorithms with successive p-adic differences or sums and precision tracking. |
| `roots_mod_p`, `hensel_lift`, `hensel_lift_general`, `simple_roots`, `newton_polygon`, `root_valuations`, `roots_in_zp` | No | Integer polynomial evaluation, root search, lifting or polygon construction with input-dependent control flow. |
| `sqrt`, `is_square`, `teichmuller`, `hilbert_symbol`, `square_class`, `form_discriminant`, `hasse_invariant`, `is_isotropic` | No | Modular root and power calculations, valuation and square-class decisions, or operations on whole quadratic forms. |
| `log`, `exp`, `principal_unit`, `unit_power`, `principal_root`, `nth_root_count`, `is_nth_power`, `nth_root` | No | Exact p-adic series, modular powers and root conditions; these are not real floating-point formulas. |
| `morita_gamma`, `factorial_unit`, `factorial_padic`, `binomial_padic` | No | Modular integer products with valuation and precision handling. |

Accordingly, this task adds no Rust, C or Python batch calls and no SIMD kernel. There are
no new batch functions awaiting wrappers in other languages. A future integer SIMD or
p-adic batch design would need its own API and measurements. No new speed measurement was
made for this assessment; the modular-power timings above describe their recorded runs
only and do not establish a batch or SIMD speedup.
