//! The p-adic logarithm (Iwasawa branch, `log p = 0`) and the p-adic exponential.
//!
//! Status: planned. Row `LOGARITHM-AND-EXPONENTIAL` writes this module and its test file
//! `tests/logexp.rs`, and sets `status: implemented` in `spec/logexp.yaml`. Nothing else is
//! in this file yet.
//!
//! Functions to write (keep the signatures exactly):
//!
//! ```text
//! pub fn log(x: &Padic) -> Result<Padic, Error>
//! pub fn exp(x: &Padic) -> Result<Padic, Error>
//! ```
//!
//! `log` (value `p^v u`, relative precision `r`, `m = p^r`): a zero gives `NoValue`. The
//! result depends on `u` only (`log p = 0`) and is known modulo `p^r`:
//!
//! ```text
//! p odd: w = u^(p-1) mod m (w = 1 mod p); L = log1p(w - 1) * (p - 1)^(-1) mod m
//! p = 2: w = u if u = 1 mod 4 else m - u (log(-1) = 0); for r = 1, w = 1; L = log1p(w - 1)
//! log1p(t) = sum_{k >= 1} (-1)^(k+1) t^k / k mod m, with t = p^s t' (s = v(t)):
//!   term k = p^(k s - v(k)) * t'^k * (k / p^v(k))^(-1) mod m; skip it when
//!   k s - v(k) >= r; k runs from 1 to 2 r + 70 (then every later term is 0 mod m).
//! result: Padic::normalized(p, 0, L, r)
//! ```
//!
//! `exp` (absolute precision `A = v + r`; `lowest = 1` for `p` odd, `2` for `p = 2`;
//! `top` = the largest `n` with `p^n <= 2^62`):
//!
//! ```text
//! zero O(p^a): a < lowest: NoValue; else the value 1 at relative precision min(a, top).
//! v < lowest: NoValue (outside the disc of convergence).
//! B = min(A, top), m = p^B; sum_{k = 0}^{2B + 1} x^k / k! mod m with x^k / k! =
//!   p^(k v - v(k!)) * u^k * (k! / p^v(k!))^(-1); skip a term when k v - v(k!) >= B
//!   (keep the unit part of k! and v(k!) as running values).
//! result: Padic::normalized(p, 0, sum, B)
//! ```
//!
//! Use `crate::modular::{mul_mod, pow_mod, inv_mod, prime_power}`; no float, no allocation.
