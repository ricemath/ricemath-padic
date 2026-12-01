//! Morita's p-adic gamma function on `Z_p`.
//!
//! Status: planned. Row `MORITA-GAMMA` writes this module and its test file
//! `tests/gamma.rs`, and sets `status: implemented` in `spec/gamma.yaml`. Nothing else is in
//! this file yet.
//!
//! Function to write (keep the signature exactly):
//!
//! ```text
//! pub fn morita_gamma(x: &Padic) -> Result<Padic, Error>
//! ```
//!
//! Definition: `Gamma_p(n) = (-1)^n * prod_{1 <= j < n, p does not divide j} j` for integers
//! `n >= 0` (`Gamma_p(0) = 1`, `Gamma_p(1) = -1`), extended to `Z_p` by continuity.
//!
//! Rules (value `p^v u`, absolute precision `A = v + r`; a zero `O(p^a)` has `A = a`):
//!
//! ```text
//! p > 2^20:                InvalidInput x (checked first)
//! v < 0, or A < 1:         NoValue (x is not known in Z_p to one digit)
//! B = min(A, cap), cap = the largest b with p^b <= 2^20; for p = 2, B = 2 becomes B = 1
//!   (Gamma_2 modulo 4 is not a function of x modulo 4)
//! m = p^B; n = (p^v u) mod m (0 for a zero, and 0 when v >= B)
//! result: (0, Gamma_p(n) mod m, B), the product formula modulo m (at most 2^20 steps)
//! ```
//!
//! `Gamma_p(n) mod p^B` depends only on `n mod p^B` (for `p = 2` when `B != 2`): the
//! product over a full block of `p^B` integers prime to `p` is `-1 mod p^B` for `p` odd and
//! `1 mod 2^B` for `B >= 3`. Use `crate::modular::{mul_mod, prime_power}`.
