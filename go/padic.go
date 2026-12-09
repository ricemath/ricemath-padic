// Package padic ports the Rust crate ricemath-padic in this repository.
// It provides p-adic numbers at fixed precision: valuations, conversions,
// arithmetic with precision tracking, digit expansions, rational reconstruction,
// Hensel lifting, square roots, Teichmuller representatives, the p-adic logarithm
// and exponential, and Morita's p-adic gamma function. Results are exact;
// precision counts base-p digits, valuations count powers of p, and residues
// represent integers modulo p to the stated precision, as in src/lib.rs.
package padic

// Version is the version of the Rust crate ported by this package.
const Version = "0.1.1"
