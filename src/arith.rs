//! Field arithmetic of p-adic values with precision tracking: sum, difference, negation,
//! product, quotient, inverse and integer power.
//!
//! Status: planned. Row `ARITHMETIC` writes this module and its test file `tests/arith.rs`,
//! and sets `status: implemented` in `spec/arith.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the rules, the
//! citations and the routes):
//!
//! ```text
//! pub fn add(a: &Padic, b: &Padic) -> Result<Padic, Error>
//! pub fn sub(a: &Padic, b: &Padic) -> Result<Padic, Error>
//! pub fn neg(x: &Padic) -> Padic
//! pub fn mul(a: &Padic, b: &Padic) -> Result<Padic, Error>
//! pub fn div(a: &Padic, b: &Padic) -> Result<Padic, Error>
//! pub fn inverse(x: &Padic) -> Result<Padic, Error>
//! pub fn pow(x: &Padic, e: i64) -> Result<Padic, Error>
//! ```
//!
//! Notation: a value is `p^v u` with relative precision `r` and absolute precision `A = v + r`;
//! a zero `O(p^a)` has `v = a`, `u = 0`, `r = 0` (see [`Padic`](crate::Padic)). Every result
//! is built with the crate-internal `Padic::normalized(p, val, residue, prec)`.
//!
//! Input rule: two-argument functions need the same prime, else `InvalidInput` `b`.
//!
//! Rules (route O of the fixtures follows them exactly):
//!
//! ```text
//! neg:  u -> p^r - u (same v and r); a zero stays the same zero.
//! add:  A = min(A_a, A_b); w = min(v_a, v_b). If w >= A: the zero O(p^A).
//!       Else residue = sum over the operands t with u_t != 0 and v_t < A of
//!       u_t * p^(v_t - w), modulo p^(A - w); result normalized(p, w, residue, A - w).
//!       (A - w is at most the larger relative precision, so p^(A - w) <= 2^62.)
//! sub:  add(a, neg(b)).
//! mul:  any zero involved: the zero O(p^(v_a + v_b)). Else v = v_a + v_b,
//!       r = min(r_a, r_b), u = u_a u_b mod p^r.
//! div:  b a zero: NoValue. a a zero: the zero O(p^(v_a - v_b)). Else v = v_a - v_b,
//!       r = min(r_a, r_b), u = u_a * u_b^(-1) mod p^r.
//! inverse: a zero: NoValue. Else v = -v, same r, u^(-1) mod p^r.
//! pow:  a zero with e <= 0: NoValue; a zero with e > 0: the zero O(p^(e v)).
//!       Else v = e v, same r, u^e mod p^r (e < 0: (u^(-1))^|e|; e = 0 gives 1 at
//!       precision r). e = i64::MIN must work.
//! Every result valuation with |v| > MAX_VALUATION (compute it in i128): NoValue.
//! ```
//!
//! Use the crate-internal helpers `crate::modular::{mul_mod, pow_mod, inv_mod, prime_power}`
//! and `crate::error::{invalid, no_value}`. Products go through `u128`; nothing allocates.
