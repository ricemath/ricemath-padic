//! Digit expansions and rational reconstruction of p-adic values.
//!
//! Status: planned. Row `DIGITS-AND-RATIONAL-RECONSTRUCTION` writes this module and its
//! test file `tests/expansion.rs`, and sets `status: implemented` in
//! `spec/expansion.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep the signatures exactly):
//!
//! ```text
//! pub fn digits(x: &Padic, out: &mut [u64]) -> Result<usize, Error>
//! pub fn from_digits(p: u64, val: i32, digits: &[u64]) -> Result<Padic, Error>
//! pub fn to_rational(x: &Padic) -> Result<(i128, i128), Error>
//! ```
//!
//! `digits`: writes the `r` base-p digits `d_0 .. d_(r-1)` of the unit `u` (lowest first,
//! `u = sum d_i p^i`, so `x = p^v sum d_i p^i`) into `out` and returns `r`; a zero writes
//! nothing and returns 0. `InvalidInput` `out` when `out.len() < r`.
//!
//! `from_digits`: the value `p^val * sum d_i p^i` known modulo `p^(val + digits.len())`,
//! through `Padic::normalized` (leading zero digits move into the valuation; all digits 0
//! give the zero `O(p^(val + len))`). Checks in order: `p` a prime (`InvalidInput` `p`);
//! `|val| <= MAX_VALUATION` (`InvalidInput` `val`); `digits` not empty, each digit `< p`,
//! and `p^len <= 2^62` (`InvalidInput` `digits`).
//!
//! `to_rational`: rational reconstruction. A zero gives `(0, 1)`. Else with `m = p^r` and
//! `N = floor(sqrt((m - 1) / 2))`, find `a / b` with `a = u b mod m`, `|a| <= N`,
//! `0 < b <= N`, `gcd(a, b) = 1` (it is unique when it exists): run the extended Euclidean
//! algorithm on `(m, u)` (remainders `r_i`, cofactors `t_i` with `r_i = t_i u mod m`) and
//! stop at the first remainder `r_i <= N`; then `a = r_i`, `b = t_i`, both negated when
//! `b < 0`. `NoValue` when `b = 0`, `b > N` or `gcd(a, b) > 1`. Then multiply by `p^v`:
//! `(a p^v, b)` for `v >= 0`, `(a, b p^(-v))` for `v < 0`, with checked `i128` arithmetic
//! (`NoValue` on overflow). Use the integer square root (no float).
