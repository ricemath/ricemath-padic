//! Crate-internal modular arithmetic on `u64` with `u128` products (design point C5).
//!
//! Every modulus here is at most `2^64 - 1`; the products go through `u128`, so nothing
//! overflows. Rows may call these helpers: `mul_mod`, `pow_mod`, `inv_mod`, `is_prime`,
//! `check_prime`, `prime_power`, `residue`, `split_valuation`.

use crate::error::{Error, invalid};
use crate::padic::MAX_MODULUS;

/// The low 64 bits of a value that is known to be below `2^64` (a remainder modulo a `u64`).
fn low(x: u128) -> u64 {
    u64::try_from(x & u128::from(u64::MAX)).unwrap_or(u64::MAX)
}

/// `a * b mod m` (`m >= 1`).
pub(crate) fn mul_mod(a: u64, b: u64, m: u64) -> u64 {
    low(u128::from(a) * u128::from(b) % u128::from(m))
}

/// Reusable Montgomery arithmetic for a fixed odd modulus.
struct Montgomery {
    modulus: u64,
    inverse: u64,
    r_mod: u64,
    r_squared: u64,
}

impl Montgomery {
    fn new(modulus: u64) -> Self {
        let mut inverse = 1_u64;
        for _ in 0..6 {
            inverse = inverse.wrapping_mul(2_u64.wrapping_sub(modulus.wrapping_mul(inverse)));
        }
        // 2^64 mod m, from 2^64 - m (m is odd and above 1, so the value is exact).
        let r_mod = 0_u64.wrapping_sub(modulus) % modulus;
        let r_squared = mul_mod(r_mod, r_mod, modulus);
        Self {
            modulus,
            inverse,
            r_mod,
            r_squared,
        }
    }

    /// `value / 2^64 mod m` for `value < m * 2^64`.
    fn reduce(&self, value: u128) -> u64 {
        let high = low(value >> 64);
        let q = low(value).wrapping_mul(self.inverse);
        let sub = low((u128::from(q) * u128::from(self.modulus)) >> 64);
        let (diff, borrow) = high.overflowing_sub(sub);
        diff.wrapping_add(self.modulus & 0_u64.wrapping_sub(u64::from(borrow)))
    }

    fn multiply(&self, a: u64, b: u64) -> u64 {
        self.reduce(u128::from(a) * u128::from(b))
    }

    fn encode(&self, value: u64) -> u64 {
        self.multiply(value % self.modulus, self.r_squared)
    }

    fn decode(&self, value: u64) -> u64 {
        self.reduce(u128::from(value))
    }
}

/// `b^e mod m` (`m >= 1`; `b^0 = 1 mod m`).
pub(crate) fn pow_mod(b: u64, e: u64, m: u64) -> u64 {
    if m > 1 && m & 1 == 1 {
        let mont = Montgomery::new(m);
        let mut base = mont.encode(b % m);
        let mut e = e;
        let mut acc = mont.r_mod;
        while e > 0 {
            let product = mont.multiply(acc, base);
            acc = if e & 1 == 1 { product } else { acc };
            e >>= 1;
            if e > 0 {
                base = mont.multiply(base, base);
            }
        }
        return mont.decode(acc);
    }
    let mut base = b % m;
    let mut e = e;
    let mut acc = 1 % m;
    while e > 0 {
        if e & 1 == 1 {
            acc = mul_mod(acc, base, m);
        }
        base = mul_mod(base, base, m);
        e >>= 1;
    }
    acc
}

/// The inverse of `a` modulo `m` (`m >= 1`), or `None` when `gcd(a, m) > 1`.
pub(crate) fn inv_mod(a: u64, m: u64) -> Option<u64> {
    let (mut r0, mut r1) = (i128::from(m), i128::from(a % m));
    let (mut t0, mut t1) = (0_i128, 1_i128);
    while r1 != 0 {
        let q = r0 / r1;
        (r0, r1) = (r1, r0 - q * r1);
        (t0, t1) = (t1, t0 - q * t1);
    }
    if r0 != 1 {
        return if m == 1 { Some(0) } else { None };
    }
    u64::try_from(t0.rem_euclid(i128::from(m))).ok()
}

/// Whether `n` is a prime: deterministic Miller-Rabin with the 12 prime bases 2 to 37
/// (exact for every `u64`).
pub(crate) fn is_prime(n: u64) -> bool {
    const BASES: [u64; 12] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];
    if n < 2 {
        return false;
    }
    for b in BASES {
        if n % b == 0 {
            return n == b;
        }
    }
    let s = (n - 1).trailing_zeros();
    let d = (n - 1) >> s;
    'bases: for b in BASES {
        let mut y = pow_mod(b, d, n);
        if y == 1 || y == n - 1 {
            continue;
        }
        for _ in 1..s {
            y = mul_mod(y, y, n);
            if y == n - 1 {
                continue 'bases;
            }
        }
        return false;
    }
    true
}

/// `Ok(())` when `p` is a prime, else the error `InvalidInput` of the argument `name`.
pub(crate) fn check_prime(name: &'static str, p: u64) -> Result<(), Error> {
    if is_prime(p) {
        Ok(())
    } else {
        Err(invalid(name, "must be a prime"))
    }
}

/// `p^n` when it is at most [`MAX_MODULUS`], else `None` (`p >= 2`).
pub(crate) fn prime_power(p: u64, n: u32) -> Option<u64> {
    let mut acc: u64 = 1;
    for _ in 0..n {
        acc = acc.checked_mul(p).filter(|&v| v <= MAX_MODULUS)?;
    }
    Some(acc)
}

/// `n mod m` in `0..m` (`m >= 1`), also for a negative `n`.
pub(crate) fn residue(n: i128, m: u64) -> u64 {
    low(n.rem_euclid(i128::from(m)).unsigned_abs())
}

/// `(v, n / p^v)` with `v` the count of factors `p` in `n` (`n >= 1`, `p >= 2`).
pub(crate) fn split_valuation(p: u64, n: u128) -> (u32, u128) {
    let (mut v, mut n) = (0, n);
    let q = u128::from(p);
    while n != 0 && n % q == 0 {
        n /= q;
        v += 1;
    }
    (v, n)
}

#[cfg(test)]
mod tests {
    use super::{
        check_prime, inv_mod, is_prime, low, mul_mod, pow_mod, prime_power, residue,
        split_valuation,
    };

    #[test]
    fn primes() {
        let small: [u64; 10] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29];
        let mut found = 0;
        for n in 0..30_u64 {
            if is_prime(n) {
                assert_eq!(small.get(found), Some(&n));
                found += 1;
            }
        }
        assert_eq!(found, 10);
        assert!(is_prime((1 << 61) - 1));
        assert!(is_prime(18_446_744_073_709_551_557));
        assert!(!is_prime(u64::MAX));
        // Strong pseudoprimes to several small bases.
        assert!(!is_prime(3_215_031_751));
        assert!(!is_prime(3_825_123_056_546_413_051));
        assert!(check_prime("p", 4).is_err() && check_prime("p", 7).is_ok());
    }

    #[test]
    fn montgomery_matches_remainder_for_odd_moduli() {
        let moduli = [
            3_u64,
            5,
            17,
            (1_u64 << 31) - 1,
            (1_u64 << 61) - 1,
            u64::MAX - 58,
        ];
        for modulus in moduli {
            let mut state = 0x9e37_79b9_7f4a_7c15_u64;
            for _ in 0..512 {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1);
                let a = state;
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1);
                let b = state;
                let expected =
                    low(u128::from(a % modulus) * u128::from(b % modulus) % u128::from(modulus));
                assert_eq!(mul_mod(a, b, modulus), expected);
            }
            for exponent in [0_u64, 1, 2, 17, 40] {
                let mut expected = 1 % modulus;
                for _ in 0..exponent {
                    expected = low(u128::from(expected) * 7 % u128::from(modulus));
                }
                assert_eq!(pow_mod(7, exponent, modulus), expected);
            }
        }
    }

    /// The old code: plain `u128` remainder at each step.
    fn pow_mod_remainder(b: u64, e: u64, m: u64) -> u64 {
        let mut base = b % m;
        let mut e = e;
        let mut acc = 1 % m;
        while e > 0 {
            if e & 1 == 1 {
                acc = mul_mod(acc, base, m);
            }
            base = mul_mod(base, base, m);
            e >>= 1;
        }
        acc
    }

    #[test]
    fn pow_mod_equals_old_code_for_odd_moduli_of_each_bit_length() {
        let mut state = 0x1234_5678_9abc_def1_u64;
        let mut next = || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            state
        };
        for bits in 2..=64_u32 {
            for _ in 0..8 {
                let m = (next() >> (64 - bits)) | 1 | (1_u64 << (bits - 1));
                for _ in 0..8 {
                    let (b, e) = (next(), next());
                    assert_eq!(pow_mod(b, e, m), pow_mod_remainder(b, e, m));
                }
            }
        }
        for m in [u64::MAX, u64::MAX - 2, (1_u64 << 62) - 1, (1_u64 << 62) + 1] {
            for (b, e) in [
                (0, 0),
                (0, 5),
                (1, u64::MAX),
                (m - 1, u64::MAX),
                (u64::MAX, 12_345),
            ] {
                assert_eq!(pow_mod(b, e, m), pow_mod_remainder(b, e, m));
            }
        }
    }

    /// Kept benchmark. Run: `cargo test --release bench_pow_mod -- --ignored --nocapture`.
    #[test]
    #[cfg(feature = "std")]
    #[ignore = "benchmark: run in release mode"]
    fn bench_pow_mod() {
        use core::hint::black_box;
        use std::time::Instant;
        let m = u64::MAX - 58;
        let n = 200_000_u64;
        let t = Instant::now();
        let mut x = 0_u64;
        for i in 0..n {
            x ^= pow_mod_remainder(black_box(i + 3), black_box(u64::MAX - i), m);
        }
        let old = t.elapsed();
        let t = Instant::now();
        let mut y = 0_u64;
        for i in 0..n {
            y ^= pow_mod(black_box(i + 3), black_box(u64::MAX - i), m);
        }
        let new = t.elapsed();
        assert_eq!(x, y);
        println!(
            "old {:?} new {:?} factor {:.2}",
            old / 200_000,
            new / 200_000,
            old.as_secs_f64() / new.as_secs_f64()
        );
    }

    #[test]
    fn modular() {
        let m = (1_u64 << 61) - 1;
        assert_eq!(mul_mod(m - 1, m - 1, m), 1);
        assert_eq!(pow_mod(3, 0, 1), 0);
        assert_eq!(pow_mod(2, 10, 1000), 24);
        assert_eq!(inv_mod(3, 625), Some(417));
        assert_eq!(inv_mod(5, 625), None);
        assert_eq!(inv_mod(4, 1), Some(0));
        assert_eq!(prime_power(2, 62), Some(1 << 62));
        assert_eq!(prime_power(2, 63), None);
        assert_eq!(prime_power(3, 0), Some(1));
        assert_eq!(residue(-1, 9), 8);
        assert_eq!(residue(i128::MIN, 7), 5);
        assert_eq!(split_valuation(2, 96), (5, 3));
        assert_eq!(split_valuation(3, 1 << 100), (0, 1 << 100));
    }
}

#[cfg(test)]
mod mutant_tests {
    use super::{inv_mod, pow_mod};

    #[test]
    fn pow_mod_reduces_large_base_without_overflow() {
        // `u64::MAX + 2` would overflow: the base must be reduced with `%`.
        assert_eq!(pow_mod(u64::MAX, 1, 2), 1);
        assert_eq!(pow_mod(u64::MAX, 3, 7), 1);
        assert_eq!(pow_mod(u64::MAX, 0, 2), 1);
    }

    #[test]
    fn inv_mod_reduces_large_argument_without_overflow() {
        assert_eq!(inv_mod(u64::MAX, 2), Some(1));
        assert_eq!(inv_mod(u64::MAX, 4), Some(3));
        assert_eq!(inv_mod(u64::MAX, 5), None);
    }
}
