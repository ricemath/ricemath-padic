# Contributing to padic for Go

The Go code is a port. Its behaviour comes from the Rust crate and from spec/ in this repository. A change starts there.

## Test

- In go/, run `go test ./...`.
- In the repository root, run `tools/gate.sh` for everything. The last line must be `GATE GREEN`.

## Format and lint

The gate runs gofumpt, goimports, staticcheck and golangci-lint. The configuration is in [.golangci.yml](.golangci.yml).

## Fixtures

The files in testdata/fixtures are copies of tests/fixtures. The gate checks this. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-padic/issues.
