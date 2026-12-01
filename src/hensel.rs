//! Roots of integer polynomials modulo `p` and Hensel lifting of simple roots to `Z_p`.
//!
//! Status: planned. Row `HENSEL-LIFTING` writes this module and its test file
//! `tests/hensel.rs`, and sets `status: implemented` in `spec/hensel.yaml`. Nothing else is
//! in this file yet.
//!
//! Functions to write (keep the signatures exactly):
//!
//! ```text
//! pub fn roots_mod_p(p: u64, coeffs: &[i64], out: &mut [u64]) -> Result<usize, Error>
//! pub fn hensel_lift(p: u64, coeffs: &[i64], a0: u64, prec: u32) -> Result<Padic, Error>
//! pub fn simple_roots(p: u64, coeffs: &[i64], prec: u32, out: &mut [Padic]) -> Result<usize, Error>
//! ```
//!
//! The polynomial is `f(x) = sum coeffs[i] x^i` (coefficients from `x^0` up; reduce each
//! coefficient with `crate::modular::residue`). Constants: `MAX_TRIAL_PRIME = 2^20`,
//! at most 33 coefficients (degree 32); define them as private constants of this module.
//!
//! `roots_mod_p`: every `t` in `0..p` with `f(t) = 0 mod p`, ascending, by trial (Horner
//! modulo `p`); writes them into `out` and returns the count. Checks in order: `p` a prime
//! and `p <= 2^20` (`InvalidInput` `p`); `coeffs` 1 to 33 values (`InvalidInput`
//! `coeffs`); `out.len() >= coeffs.len() - 1` (`InvalidInput` `out`). `NoValue` when every
//! coefficient is `0 mod p` (every residue is a root).
//!
//! `hensel_lift`: the root `a` of `f` in `Z_p` with `a = a0 mod p`, for a simple root
//! (`f(a0) = 0 mod p` and `f'(a0) != 0 mod p`), to absolute precision `prec`: the result is
//! `Padic::normalized(p, 0, a mod p^prec, prec)` (a root `0 mod p^prec` gives the zero
//! `O(p^prec)`). Method: Newton `t <- t - f(t) / f'(t)` modulo `p^prec` from `t = a0`; each
//! step doubles the correct digits, so `ceil(log2(prec)) + 1` steps suffice. Checks in
//! order: `p` a prime (`InvalidInput` `p`); `coeffs` 1 to 33 values; `a0 < p` (`InvalidInput`
//! `a0`); `prec >= 1` and `p^prec <= 2^62` (`InvalidInput` `prec`). `NoValue` when `a0` is not
//! a root modulo `p` or not a simple one.
//!
//! `simple_roots`: the lifts (as `hensel_lift`) of every root `t` of `roots_mod_p` with
//! `f'(t) != 0 mod p`, ascending by `t`, into `out`; returns the count. Checks in order:
//! `p` (prime, `<= 2^20`), `coeffs`, `prec`, `out` (`out.len() >= coeffs.len() - 1`).
//! `NoValue` when every coefficient is `0 mod p`.
