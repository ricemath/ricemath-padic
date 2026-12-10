# padic

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/padic.svg)](https://pkg.go.dev/ricemath.com/padic)

The package `padic` calculates with p-adic numbers at fixed precision. It gives valuations, conversions, arithmetic, digit expansions, Hensel lifting, roots, logarithms, exponentials and the p-adic gamma function. It is a port of the Rust crate in the repository https://github.com/ricemath/ricemath-padic.

## Install

```sh
go get ricemath.com/padic@latest
```

Use Go 1.24 or later. The package needs no cgo and no other module.

## Example

```go
package main

import (
	"fmt"

	padic "ricemath.com/padic"
)

func main() {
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
	
}
```

```text
add: val=-2 unit=537 prec=10
```

## Functions

Each row names an exported function, type or constant. Valuations count powers of p. Precision counts base-p digits.

| Name | Meaning |
|---|---|
| `Valuation` | exponent of p, `uint32` |
| `RationalValuation` | exponent of p, `int32` |
| `FactorialValuation` | exponent of p in n!, `uint64` |
| `BinomialValuation` | exponent of p in C(n,k), `uint64` |
| `PadicAbs` | exact unsigned fraction, two `*big.Int` |
| `FromInteger` | `Padic`, relative precision in digits |
| `FromRational` | `Padic`, relative precision in digits |
| `Add` | sum, smaller absolute precision |
| `Sub` | difference, smaller absolute precision |
| `Neg` | negation, same precision; cannot fail |
| `Mul` | product, smaller relative precision |
| `Div` | quotient, smaller relative precision |
| `Inverse` | reciprocal, same relative precision |
| `Pow` | integer power, same relative precision |
| `Digits` | count and unit digits, lowest first |
| `FromDigits` | value with absolute precision val + digit count |
| `ToRational` | exact signed fraction, two `*big.Int` |
| `MahlerCoefficients` | count and finite-difference coefficients |
| `MahlerValues` | count and values of a Mahler expansion |
| `RootsModP` | count and ascending residues modulo p |
| `HenselLift` | simple root, absolute precision in digits |
| `HenselLiftGeneral` | root with nonunit derivative, absolute precision |
| `SimpleRoots` | count and lifted simple roots |
| `NewtonPolygon` | count and lower-hull vertices |
| `RootValuations` | count and rational exponents with multiplicities |
| `RootsInZp` | count and integral roots, including nonunit derivatives |
| `Sqrt` | square root; loses one relative digit at p = 2 |
| `IsSquare` | dimensionless bool |
| `Teichmuller` | representative at requested relative precision |
| `HilbertSymbol` | dimensionless sign, `int8` |
| `SquareClass` | dimensionless representative, `*big.Int` |
| `FormDiscriminant` | dimensionless square-class representative |
| `HasseInvariant` | dimensionless sign, `int8` |
| `IsIsotropic` | dimensionless bool |
| `Log` | Iwasawa logarithm, log(p) = 0, r absolute digits |
| `Exp` | exponential, absolute precision capped by 2^62 |
| `PrincipalUnit` | principal unit, r relative digits |
| `UnitPower` | principal-unit power, precision from both inputs |
| `PrincipalRoot` | principal root, r relative digits |
| `NthRootCount` | dimensionless count of roots of unity, `uint64` |
| `IsNthPower` | dimensionless bool |
| `NthRoot` | root, r relative digits |
| `MoritaGamma` | unit, absolute precision capped by 2^20 |
| `FactorialUnit` | unit of n!, requested relative digits |
| `FactorialPadic` | n!, requested relative digits |
| `BinomialPadic` | C(n,k), requested relative digits |
| `Padic` | private fields; pass pointers to functions |
| `NewPadic` | checked prime, valuation, unit and precision |
| `Zero` | zero with given absolute precision |
| `Padic.Prime` | prime base, `uint64` |
| `Padic.Valuation` | exponent, `int32` |
| `Padic.Unit` | residue, `uint64` |
| `Padic.Precision` | relative digits, `uint32` |
| `Padic.AbsolutePrecision` | error exponent, `int32` |
| `Padic.IsZero` | unit equals zero |
| `error` | Go error interface |
| `InvalidInputError`, `ErrInvalidInput` | argument name and reason |
| `NoValueError`, `ErrNoValue` | reason |
| `Vertex` | `Index`, `Valuation` (`uint32`) |
| `RootValuation` | `Numerator`, `Denominator`, `Count` |
| `Version` | library version string |
| no exported Go constants | bounds 2^62 and 2^30 |
| `*big.Int` | checked to the corresponding Rust range |

## Errors

A function that can fail returns a result and an `error`. Check the error before you use the result. `ErrInvalidInput` and `ErrNoValue` name the two categories. Use `errors.Is` to test a category. Use `errors.As` with `*padic.InvalidInputError` or `*padic.NoValueError` to read the detail. The error texts match the Rust `Display` texts.

## Accuracy

All results are exact. The API has no floating-point results. The tests replay the fixture rows of the Rust crate and compare exact fields. An overflow gives an error and never a wrapped answer. The bounds are p^r <= 2^62 and |v| <= 2^30.

## Versions

A release is the git tag `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/padic
- https://github.com/ricemath/ricemath-padic/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
