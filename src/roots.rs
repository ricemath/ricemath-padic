//! Square roots in `Q_p` and Teichmuller representatives.
//!
//! Status: planned. Row `SQUARE-ROOTS-AND-TEICHMULLER` writes this module and its test file
//! `tests/roots.rs`, and sets `status: implemented` in `spec/roots.yaml`. Nothing else is in
//! this file yet.
//!
//! Functions to write (keep the signatures exactly):
//!
//! ```text
//! pub fn sqrt(x: &Padic) -> Result<Padic, Error>
//! pub fn is_square(x: &Padic) -> Result<bool, Error>
//! pub fn teichmuller(p: u64, a: u64, prec: u32) -> Result<Padic, Error>
//! ```
//!
//! `sqrt` (value `p^v u`, relative precision `r`):
//!
//! ```text
//! zero O(p^a):     the zero O(p^ceil(a / 2))   (ceil also for a < 0)
//! v odd:           NoValue
//! p odd:           u mod p must be a quadratic residue (Euler's criterion), else NoValue.
//!                  y0 = a square root of u mod p (Tonelli-Shanks; the non-residue is the
//!                  first z = 2, 3, ... with Euler's criterion -1), then Newton
//!                  y <- (y + u / y) / 2 modulo p^r. Root choice: y mod p <= (p - 1) / 2,
//!                  else y <- p^r - y. Result: v / 2, y, r.
//! p = 2:           r < 3: NoValue (the precision does not decide). u mod 8 != 1: NoValue.
//!                  y = the root with y = 1 mod 4 of y^2 = u modulo 2^r, as a residue
//!                  modulo 2^(r-1): start y = 1; for k = 3 .. r-1, when y^2 != u mod 2^(k+1)
//!                  add 2^(k-1). Result: v / 2, y mod 2^(r-1), r - 1.
//! ```
//!
//! `is_square`: a zero gives `true`; `v` odd gives `false`; `p` odd: Euler's criterion of
//! `u mod p`; `p = 2`: `r < 3` gives `NoValue`, else `u mod 8 == 1`.
//!
//! `teichmuller`: the `(p-1)`-th root of unity `omega(a) = a mod p`, to relative precision
//! `prec`: `t = a`, then `prec - 1` times `t <- t^p mod p^prec`; result `(0, t, prec)`.
//! `a = 0` gives the zero `O(p^prec)`. Checks in order: `p` a prime (`InvalidInput` `p`);
//! `a < p` (`InvalidInput` `a`); `prec >= 1` and `p^prec <= 2^62` (`InvalidInput` `prec`).
//!
//! All residues stay below `2^62`; products go through `crate::modular::mul_mod`.
