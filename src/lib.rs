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
//! The functions are in the modules [`mod@valuation`], [`convert`], [`arith`],
//! [`expansion`], [`hensel`], [`roots`], [`logexp`] and [`gamma`]. Each one is also
//! re-exported at the crate root, so `ricemath_padic::from_rational` and
//! `ricemath_padic::convert::from_rational` are the same function. The file
//! `docs/validation-report.json` in the repository counts the reference rows that each
//! function reproduces.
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
//!
//! One function of each other function module, through the root path:
//!
//! ```
//! use ricemath_padic::{add, digits, from_integer, log, morita_gamma, neg};
//! use ricemath_padic::{roots_mod_p, sqrt};
//!
//! // arith: a + (-a) is zero.
//! let a = from_integer(5, 7, 4).unwrap();
//! assert!(add(&a, &neg(&a)).unwrap().is_zero());
//! // expansion: 7 = 2 + 1 * 5.
//! let mut out = [0; 62];
//! let n = digits(&a, &mut out).unwrap();
//! assert_eq!(out[..n], [2, 1, 0, 0]);
//! // hensel: x^2 - 2 has the roots 3 and 4 modulo 7.
//! let mut roots = [0; 2];
//! assert_eq!(roots_mod_p(7, &[-2, 0, 1], &mut roots), Ok(2));
//! assert_eq!(roots, [3, 4]);
//! // roots: the square root of 4 in Z_7 is 2.
//! let root = sqrt(&from_integer(7, 4, 4).unwrap()).unwrap();
//! assert_eq!((root.valuation(), root.unit()), (0, 2));
//! // logexp: log 1 = 0.
//! assert!(log(&from_integer(5, 1, 4).unwrap()).unwrap().is_zero());
//! // gamma: Gamma_5(0) = 1.
//! let g = morita_gamma(&from_integer(5, 0, 4).unwrap()).unwrap();
//! assert_eq!((g.valuation(), g.unit()), (0, 1));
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

// Root-level re-exports of every public function of the function modules.
pub use arith::{add, div, inverse, mul, neg, pow, sub};
pub use convert::{from_integer, from_rational};
pub use expansion::{digits, from_digits, to_rational};
pub use gamma::morita_gamma;
pub use hensel::{hensel_lift, roots_mod_p, simple_roots};
pub use logexp::{exp, log};
pub use roots::{is_square, sqrt, teichmuller};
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
