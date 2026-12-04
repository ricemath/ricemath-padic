// Package padiccgo calls the Rust p-adic library through its C API.
// It requires cgo, a C compiler and target/release/libricemath_padic_capi.a;
// build the static library with cargo build --release -p ricemath-padic-capi.
// Padic, Vertex and RootValuation alias the pure Go types. All 46 mathematical
// functions and both constructors in the current C header are covered; no
// mathematical function is exclusive to pure Go in this revision.
// The pure Go package padic is the default for portable, dependency-free builds.
// With cgo disabled this package contains documentation only.
package padiccgo
