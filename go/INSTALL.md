# Install padic for Go

## Requirements

- Go 1.24 or later (the `go` line of go.mod).
- No C compiler.

## Install

```sh
go get ricemath.com/padic@latest
```

To fix a version, use `go get ricemath.com/padic@v0.1.1`.

Import the package:

```go
import "ricemath.com/padic"
```

## Check

```go
package main

import (
	"fmt"
	"math/big"

	"ricemath.com/padic"
)

func main() {
	v, err := padic.Valuation(2, big.NewInt(8))
	fmt.Println(v, err)
}
```

The program prints `3 <nil>`.

## GOPROXY=direct

With GOPROXY=direct, use Go 1.25 or later. The ricemath.com go-import page names the go/ folder of the repository. Go reads this from version 1.25.

## Offline builds

Run `go mod vendor` in your module. Then build with `go build -mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-padic
cd ricemath-padic/go
go test ./...
```

Some tests read files of the repository. They run only in a clone.

## For maintainers

The optional cgo package is in the folder cgo. It needs a C compiler and the static library of the Rust crate. Build it with the tag `ricemath_capi`.
