# Benchmarks

## Modular power for an odd modulus

Method: the ignored test `modular::tests::bench_pow_mod` in `src/modular.rs`. It runs 200,000
calls of `b^e mod m` with a 64-bit odd modulus (`2^64 - 59`) and a 64-bit exponent. It times the
old code (a `u128` remainder after each product) and the Montgomery code on the same inputs, checks
that the results are equal, and prints the mean time of one call. Command:
`cargo test --release --lib bench_pow_mod -- --ignored --nocapture`. Three runs, release build,
x86-64.

| Code | Time of one call (64-bit modulus, 64-bit exponent) |
| --- | --- |
| Before (remainder) | about 1.0 microsecond |
| After (Montgomery) | about 0.5 microsecond |

The factor is about 2 (1.9 to 2.2 in three runs). It is below the 3 that the first plan named.
An even modulus keeps the old code, so its time is unchanged. The result bits are equal: the test
`pow_mod_equals_old_code_for_odd_moduli_of_each_bit_length` compares both codes for odd moduli of
every bit length from 2 to 64 and for moduli near the largest value.
