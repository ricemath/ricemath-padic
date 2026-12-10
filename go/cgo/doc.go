// Package padiccgo calls Rust through the C API; pure Go padic is the default.
// It needs cgo and target/release/libricemath_padic_capi.a, built with
// cargo build --release -p ricemath-padic-capi. Padic, Vertex and RootValuation
// alias pure Go types. All 46 current mathematical functions and both constructors
// are covered; none are exclusive to pure Go. Without cgo, only this doc is built.
//
// The package is for tests in a clone of the repository. It builds only with the build
// tag ricemath_capi. Build the C library first (cargo build --release of the capi crate,
// as tools/gate.sh does). Then run go test -tags ricemath_capi ./cgo/... in the go folder.
// It does not work from the module cache.
package padiccgo
