# Go library (`go/`)

The pure Go package `padic` ports every public function of the Rust crate. It uses only the standard library and has no cgo requirement.
Results are exact, at the same stated precision. It is not published.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Package, errors and fixture reader | done |
| 2 | Padic constructors and accessors | done |
| 3 | Conversions | done |
| 4 | Arithmetic | done |
| 5 | Expansions and Hensel lifting | done |
| 6 | Roots and quadratic forms | done |
| 7 | Logarithms, exponentials, valuations and gamma | done |
| 8 | Document and checked examples | done |
| 9 | cgo package | done |

## Use

Use Go 1.24 or newer. The module path is `github.com/ricemath/ricemath-padic-rust/go`, and the package name is `padic`. Import it with:

```go
import padic "github.com/ricemath/ricemath-padic-rust/go"
```

Since the module is not published, clone the repository and add a local replacement to your application’s `go.mod` (adjust the path to your
clone):

```gomod
require github.com/ricemath/ricemath-padic-rust/go v0.0.0
replace github.com/ricemath/ricemath-padic-rust/go => ../ricemath-padic-rust/go
```

The port has no third-party module dependency. Integer inputs represented by `*big.Int` use `math/big` from the standard library; for
example, `big.NewInt(1)`.

## API

All numbers are dimensionless. Valuations count powers of the prime `p`; precision counts base-p digits. A nonzero `Padic` is `p^v*u +
O(p^(v+r))`, where `0 < u < p^r`, `p` does not divide `u`, and `r >= 1`. A zero is `O(p^a)`, stored with valuation `a`, unit 0 and precision
0. The bounds are `p^r <= 2^62` and `|v| <= 2^30`. Construct values with `NewPadic` or `Zero`; the Go zero value of `Padic` is not a valid
p-adic number.

| Rust function | Go function | Result and units |
|---|---|---|
| `valuation` | `Valuation` | exponent of p, `uint32` |
| `rational_valuation` | `RationalValuation` | exponent of p, `int32` |
| `factorial_valuation` | `FactorialValuation` | exponent of p in n!, `uint64` |
| `binomial_valuation` | `BinomialValuation` | exponent of p in C(n,k), `uint64` |
| `padic_abs` | `PadicAbs` | exact unsigned fraction, two `*big.Int` |
| `from_integer` | `FromInteger` | `Padic`, relative precision in digits |
| `from_rational` | `FromRational` | `Padic`, relative precision in digits |
| `add` | `Add` | sum, smaller absolute precision |
| `sub` | `Sub` | difference, smaller absolute precision |
| `neg` | `Neg` | negation, same precision; cannot fail |
| `mul` | `Mul` | product, smaller relative precision |
| `div` | `Div` | quotient, smaller relative precision |
| `inverse` | `Inverse` | reciprocal, same relative precision |
| `pow` | `Pow` | integer power, same relative precision |
| `digits` | `Digits` | count and unit digits, lowest first |
| `from_digits` | `FromDigits` | value with absolute precision val + digit count |
| `to_rational` | `ToRational` | exact signed fraction, two `*big.Int` |
| `mahler_coefficients` | `MahlerCoefficients` | count and finite-difference coefficients |
| `mahler_values` | `MahlerValues` | count and values of a Mahler expansion |
| `roots_mod_p` | `RootsModP` | count and ascending residues modulo p |
| `hensel_lift` | `HenselLift` | simple root, absolute precision in digits |
| `hensel_lift_general` | `HenselLiftGeneral` | root with nonunit derivative, absolute precision |
| `simple_roots` | `SimpleRoots` | count and lifted simple roots |
| `newton_polygon` | `NewtonPolygon` | count and lower-hull vertices |
| `root_valuations` | `RootValuations` | count and rational exponents with multiplicities |
| `roots_in_zp` | `RootsInZp` | count and integral roots, including nonunit derivatives |
| `sqrt` | `Sqrt` | square root; loses one relative digit at p = 2 |
| `is_square` | `IsSquare` | dimensionless bool |
| `teichmuller` | `Teichmuller` | representative at requested relative precision |
| `hilbert_symbol` | `HilbertSymbol` | dimensionless sign, `int8` |
| `square_class` | `SquareClass` | dimensionless representative, `*big.Int` |
| `form_discriminant` | `FormDiscriminant` | dimensionless square-class representative |
| `hasse_invariant` | `HasseInvariant` | dimensionless sign, `int8` |
| `is_isotropic` | `IsIsotropic` | dimensionless bool |
| `log` | `Log` | Iwasawa logarithm, log(p) = 0, r absolute digits |
| `exp` | `Exp` | exponential, absolute precision capped by 2^62 |
| `principal_unit` | `PrincipalUnit` | principal unit, r relative digits |
| `unit_power` | `UnitPower` | principal-unit power, precision from both inputs |
| `principal_root` | `PrincipalRoot` | principal root, r relative digits |
| `nth_root_count` | `NthRootCount` | dimensionless count of roots of unity, `uint64` |
| `is_nth_power` | `IsNthPower` | dimensionless bool |
| `nth_root` | `NthRoot` | root, r relative digits |
| `morita_gamma` | `MoritaGamma` | unit, absolute precision capped by 2^20 |
| `factorial_unit` | `FactorialUnit` | unit of n!, requested relative digits |
| `factorial_padic` | `FactorialPadic` | n!, requested relative digits |
| `binomial_padic` | `BinomialPadic` | C(n,k), requested relative digits |

| Rust type, method or constant | Go name | Meaning |
|---|---|---|
| `Padic` | `Padic` | private fields; pass pointers to functions |
| `Padic::new` | `NewPadic` | checked prime, valuation, unit and precision |
| `Padic::zero` | `Zero` | zero with given absolute precision |
| `Padic::prime` | `Padic.Prime` | prime base, `uint64` |
| `Padic::valuation` | `Padic.Valuation` | exponent, `int32` |
| `Padic::unit` | `Padic.Unit` | residue, `uint64` |
| `Padic::precision` | `Padic.Precision` | relative digits, `uint32` |
| `Padic::absolute_precision` | `Padic.AbsolutePrecision` | error exponent, `int32` |
| `Padic::is_zero` | `Padic.IsZero` | unit equals zero |
| `Error` | `error` | Go error interface |
| `Error::InvalidInput` | `InvalidInputError`, `ErrInvalidInput` | argument name and reason |
| `Error::NoValue` | `NoValueError`, `ErrNoValue` | reason |
| `(u32, u32)` polygon vertex | `Vertex` | `Index`, `Valuation` (`uint32`) |
| `(i64, u64, u32)` root valuation | `RootValuation` | `Numerator`, `Denominator`, `Count` |
| `VERSION` | `Version` | library version string |
| `MAX_MODULUS`, `MAX_VALUATION` | no exported Go constants | bounds 2^62 and 2^30 |
| `i128`, `u128` | `*big.Int` | checked to the corresponding Rust range |

Polynomial coefficients are `[]int64`, lowest degree first; degree is at most 32. Output arrays become caller-owned slices. Functions that
fill slices return a count; only that prefix holds results. `NewtonPolygon` and `RootValuations` require output capacity at least the number
of coefficients. `RootValuation` represents Numerator/Denominator powers of p, with Count roots. Integer input pointers must be nonnil and
within the signed 128-bit range where Rust takes i128. `FromInteger` and `FromRational` leave their integer inputs unchanged; returned big
integers are independently owned. See the function comments for input checks and precision rules.

## Errors

Fallible functions return a result and an `error`. Check the error before using the result. Two sentinels identify categories:
`ErrInvalidInput` and `ErrNoValue`. Use `errors.Is(err, padic.ErrInvalidInput)` or `errors.Is(err, padic.ErrNoValue)`, including through
wrapped errors. Use `errors.As` with `var detail *padic.InvalidInputError` to read `Name` and `Reason`, or with `var detail
*padic.NoValueError` to read `Reason`.

The error texts match Rust `Display`:

- `invalid input {name}: {reason}` for `InvalidInputError`.
- `no value: {reason}` for `NoValueError`.

Arguments are checked in Rust order. Invalid primes, precision or output slices give invalid-input errors. Infinite valuations, division by
zero, unavailable roots and results outside the supported bounds give no-value errors. The error example below shows both category matching
and detail access.

## Results

Go functions follow the steps of the Rust code and retain its integer widths and range bounds. Go has no native i128/u128, so
standard-library `big.Int` carries those integers, with range checks; modular products use `math/bits` for full 128-bit multiplication.
There are no floating-point results or approximations in this API. Tests replay the same fixture rows as Rust, comparing exact fields rather
than using a tolerance. Overflow produces an error, never a wrapped answer.

## Tests

From the repository root, run `nice -n 10 tools/gate.sh`. The Go tests replay `tests/fixtures/exact.tsv` and these tables under
`tests/data/`: `mahler.tsv`, `general_hensel.tsv`, `newton.tsv`, `roots_in_zp.tsv`, `hilbert.tsv`, `quadratic_form.tsv`, `factorial.tsv`,
`unit_power.tsv`, and `nth_root.tsv`.

The Go gate steps use the commands below. Optional lint tools run when installed. The gate uses `GOTOOLCHAIN=local GOPROXY=off GOWORK=off
GOFLAGS=` and checks that no `require` or `go.sum` is present in the library. Race tests need a C compiler, but the pure Go library does not
use cgo.

```sh
(cd go && go build ./... && go vet ./...)
gofumpt -l go
goimports -l go
(cd go && staticcheck ./...)
(cd go && golangci-lint run --config .golangci.yml ./...)
(cd go && CGO_ENABLED=1 go test -race -count=1 ./...)
(cd go && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
```

The lint configuration is `go/.golangci.yml`. Without a C compiler the gate runs ordinary tests with `CGO_ENABLED=0` instead of race tests.
The s390x build checks a big-endian target. To run just the examples and document checks:

```sh
cd go && go test -race -run 'Example|Docs' -v ./...
```

## Example

`go/example_test.go` contains five executable examples using the first successful fixture row for each function in `exact.tsv`, and the
first error row for `valuation`. Integer output is printed exactly, without rounding. The two marked snippets below use the imports `fmt`,
`errors`, `math/big` and `github.com/ricemath/ricemath-padic-rust/go` (package `padic`). `TestDocsGoHoldsTheExample` checks their code and
combined output against this document; `TestDocsGoNamesEveryFunction` checks all 46 function names and the required sections.

```go
a, err := padic.NewPadic(2, -2, 153, 10)
if err != nil {
	panic(err)
}
b, err := padic.NewPadic(2, 5, 2756481364555852603, 62)
if err != nil {
	panic(err)
}
sum, err := padic.Add(&a, &b)
if err != nil {
	panic(err)
}
fmt.Printf("add: val=%d unit=%d prec=%d\n", sum.Valuation(), sum.Unit(), sum.Precision())
```

```go
_, err := padic.Valuation(2, big.NewInt(0))
fmt.Printf("no value: %t\n", errors.Is(err, padic.ErrNoValue))
var detail *padic.NoValueError
if errors.As(err, &detail) {
	fmt.Printf("reason: %s\n", detail.Reason)
}
fmt.Printf("error: %v\n", err)
```

<!-- expected output of go/example_test.go -->
```text
add: val=-2 unit=537 prec=10
no value: true
reason: the valuation of 0 is infinite
error: no value: the valuation of 0 is infinite
```

## cgo package

Import `github.com/ricemath/ricemath-padic-rust/go/cgo` (package `padiccgo`) to obtain
Rust results through the C library. Build the static library before building Go:

```sh
cargo build --release -p ricemath-padic-capi
```

This optional package requires cgo and a C compiler. It covers all 46 mathematical
functions and both constructors in the current header, using the pure Go `Padic`,
`Vertex` and `RootValuation` types. Each call owns its error detail record; errors
support `errors.As` with the pure Go error types. Slice outputs are copied on
success. Integer range checks follow the pure Go validation order, including checking
the denominator first in `RationalValuation` and `PadicAbs`. With `CGO_ENABLED=0`,
only the package documentation is built.

One run of `cd go && go test -run '^$' -bench . -benchtime 1x ./cgo/` on an
Intel(R) Xeon(R) CPU @ 2.80GHz gave the following results. Benchmarks use the first
successful fixture row, with argument parsing outside the timed loop.

| Benchmark | ns/op |
|---|---:|
| LogGo | 2774 |
| LogCgo | 16463 |
| AddGo | 1590 |
| AddCgo | 18143 |

A single iteration includes cold-call overhead and is not a stable performance
ranking. Choose pure Go by default for portability and a Go-only build. Choose
`padiccgo` when using the Rust implementation through the C ABI is required.
The agreement test checks all 4315 exact fixture rows, including 3347 successful
rows with identical result fields; the remaining rows check error kinds and names.
