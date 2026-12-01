//! The error type of every function, and the shared error constructors.
//!
//! Design point C3 (`PLAN.md`). A function checks its inputs first, in the order of its
//! arguments, and computes nothing before they pass. The first input that fails is the name
//! in the error.

use core::fmt;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: `p` is not a prime, a precision is 0 or makes `p^prec` larger
    /// than [`MAX_MODULUS`](crate::MAX_MODULUS), a digit or a residue is out of range, two
    /// values have different primes, or an output slice is too short.
    InvalidInput {
        /// The name of the argument, as in the signature of the function.
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The inputs are valid, but the result does not exist (the valuation of 0, a division by
    /// a zero, a square root of a non-square, a value outside the disc of convergence), or it
    /// does not fit the result type or the valuation range.
    NoValue {
        /// Why.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// The error [`Error::InvalidInput`] of the argument `name`.
pub(crate) fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// The error [`Error::NoValue`].
pub(crate) fn no_value(reason: &'static str) -> Error {
    Error::NoValue { reason }
}

#[cfg(test)]
mod tests {
    use super::{Error, invalid, no_value};

    #[test]
    fn constructors() {
        assert_eq!(
            invalid("x", "y"),
            Error::InvalidInput {
                name: "x",
                reason: "y"
            }
        );
        assert_eq!(no_value("r"), Error::NoValue { reason: "r" });
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        let e = invalid("p", "must be a prime");
        assert_eq!(e.to_string(), "invalid input p: must be a prime");
        assert_eq!(no_value("r").to_string(), "no value: r");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
