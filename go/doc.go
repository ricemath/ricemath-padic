// Package padic calculates with p-adic numbers at fixed precision.
//
// The package is a port of the Rust crate ricemath-padic. It is pure Go and
// uses only the standard library. It needs no cgo and no other module.
// Results are exact. Precision counts base-p digits, valuations count powers
// of p, and residues represent integers modulo p to the stated precision.
//
// # Functions
//
// The package gives valuations, conversions, arithmetic with precision
// tracking, digit expansions, rational reconstruction, Hensel lifting, square
// roots, Teichmuller representatives, the p-adic logarithm and exponential,
// and Morita's p-adic gamma function. Make a value with [NewPadic], [Zero],
// [FromInteger] or [FromRational]. Add two values with [Add]. Find a square
// root with [Sqrt].
//
// # Types
//
// [Padic] holds a p-adic number. Pass pointers to [Padic] to the functions.
// The Go zero value of [Padic] is not a valid number. [Vertex] and
// [RootValuation] hold the results of [NewtonPolygon] and [RootValuations].
// Integers that are wider than 64 bits use [math/big.Int].
//
// # Errors
//
// A function that can fail returns a result and an error. Check the error
// before you use the result. [ErrInvalidInput] and [ErrNoValue] name the two
// categories. Use [errors.Is] to test a category. Use [errors.As] with
// [InvalidInputError] or [NoValueError] to read the detail.
//
// # Examples
//
// The examples in this package are run as tests. See [ExampleAdd] and
// [Example_errors] in the file example_test.go. The guide docs/go.md in the
// repository has the full tables.
package padic
