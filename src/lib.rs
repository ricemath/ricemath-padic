//! p-adic numbers at a fixed precision: valuations, conversions, field arithmetic with
//! precision tracking, digit expansions, rational reconstruction, Hensel lifting, square
//! roots, Teichmuller representatives, the p-adic logarithm and exponential, and Morita's
//! p-adic gamma function. Every result is exact.
//!
//! A [`Padic`] is `p^v * u + O(p^(v + r))` in normal form, with `p^r <= 2^62`
//! ([`MAX_MODULUS`]), so residues are `u64` and products `u128`; it is `Copy` and needs no
//! allocation. Precision follows the capped relative model: each function states the
//! precision of its result, and a value never claims a digit that its inputs do not fix.
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the modules [`mod@valuation`] and [`convert`] are written. Each other function module
//! holds the description of the functions that a row writes; functions are called by their
//! module path, for example `ricemath_padic::convert::from_rational`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing, has no
//! dependency and uses no floating point.
//!
//! ```
//! use ricemath_padic::{from_rational, valuation};
//! assert_eq!(valuation(2, 96), Ok(5));
//! let third = from_rational(5, 1, 3, 4).unwrap(); // 1/3 in Z_5 modulo 5^4
//! assert_eq!((third.valuation(), third.unit(), third.precision()), (0, 417, 4));
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod error;
mod modular;
mod padic;

pub mod arith;
pub mod convert;
pub mod expansion;
pub mod gamma;
pub mod hensel;
pub mod logexp;
pub mod roots;
pub mod valuation;

pub use error::Error;
pub use padic::{MAX_MODULUS, MAX_VALUATION, Padic};

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use convert::{from_integer, from_rational};
pub use valuation::{
    binomial_valuation, factorial_valuation, padic_abs, rational_valuation, valuation,
};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(super::VERSION.contains('.'));
    }
}
