// Package padiccgo calls Rust through the C API; pure Go padic is the default.
// It needs cgo and target/release/libricemath_padic_capi.a, built with
// cargo build --release -p ricemath-padic-capi. Padic, Vertex and RootValuation
// alias pure Go types. All 46 current mathematical functions and both constructors
// are covered; none are exclusive to pure Go. Without cgo, only this doc is built.
package padiccgo
