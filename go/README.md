# padic, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-padic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-padic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-padic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-padic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-padic/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-padic/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-padic/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-padic/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#vb)

`ricemath-padic` is a library for a kind of number called a p-adic number. A p-adic number is a way to look at whole numbers and fractions through one prime number `p`. Two numbers are "close" when their difference is divisible by many factors of `p`. The library keeps an exact count of the digits that you know, so the answer never claims more than the data supports. People use it in number theory and computer algebra. Example: you want a square root of 2 that works modulo 7, then modulo 49, then modulo 343. The library finds the root 3 modulo 7 and improves it to as many digits as you ask for. All results are exact.

The Go package `padic` has the same functions as the Rust crate `ricemath-padic`. It is plain Go: it needs no cgo and no other module. All results are exact.

## Install

- **Go release:** none yet. `go get ricemath.com/padic@latest` does not work today. Build from a checkout of this repository.
- **Versions:** Go 1.24 or later.
- **Platforms:** each platform that Go supports. The package needs no C compiler.
- **Import line:** `import padic "ricemath.com/padic"`

Build and test from a checkout:

```sh
git clone https://github.com/ricemath/ricemath-padic.git
cd ricemath-padic/go
go test ./...
```

To use the package in your own module, point your module at the checkout. Use your own path in place of `/path/to`:

```sh
go mod edit -require=ricemath.com/padic@v0.0.0
go mod edit -replace=ricemath.com/padic=/path/to/ricemath-padic/go
```

## Quick start

This program makes two numbers, adds them and prints the result:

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

This program shows an error. The valuation of 0 does not exist, so `Valuation` gives a `*padic.NoValueError`. The program tests it with `errors.Is` and reads the detail with `errors.As`:

```go
package main

import (
	"errors"
	"fmt"
	"math/big"

	padic "ricemath.com/padic"
)

func main() {
	_, err := padic.Valuation(2, big.NewInt(0))
	fmt.Printf("no value: %t\n", errors.Is(err, padic.ErrNoValue))
	var detail *padic.NoValueError
	if errors.As(err, &detail) {
		fmt.Printf("reason: %s\n", detail.Reason)
	}
	fmt.Printf("error: %v\n", err)
}
```

```text
no value: true
reason: the valuation of 0 is infinite
error: no value: the valuation of 0 is infinite
```

## Functions

Each name in the first column links to its section. Valuations count powers of p. Precision counts base-p digits. Each example sits inside `func main()` of a program that imports `fmt`, `math/big` and `padic "ricemath.com/padic"`. The text block after an example is the real output of that example.

Not in this language: new. The Go name for it is `NewPadic`.

| Name | Meaning |
|---|---|
| [`Valuation`](#valuation) | exponent of p, `uint32` |
| [`RationalValuation`](#rationalvaluation) | exponent of p, `int32` |
| [`FactorialValuation`](#factorialvaluation) | exponent of p in n!, `uint64` |
| [`BinomialValuation`](#binomialvaluation) | exponent of p in C(n,k), `uint64` |
| [`PadicAbs`](#padicabs) | exact unsigned fraction, two `*big.Int` |
| [`FromInteger`](#frominteger) | `Padic`, relative precision in digits |
| [`FromRational`](#fromrational) | `Padic`, relative precision in digits |
| [`Add`](#add) | sum, smaller absolute precision |
| [`Sub`](#sub) | difference, smaller absolute precision |
| [`Neg`](#neg) | negation, same precision; cannot fail |
| [`Mul`](#mul) | product, smaller relative precision |
| [`Div`](#div) | quotient, smaller relative precision |
| [`Inverse`](#inverse) | reciprocal, same relative precision |
| [`Pow`](#pow) | integer power, same relative precision |
| [`Digits`](#digits) | count and unit digits, lowest first |
| [`FromDigits`](#fromdigits) | value with absolute precision val + digit count |
| [`ToRational`](#torational) | exact signed fraction, two `*big.Int` |
| [`MahlerCoefficients`](#mahlercoefficients) | count and finite-difference coefficients |
| [`MahlerValues`](#mahlervalues) | count and values of a Mahler expansion |
| [`RootsModP`](#rootsmodp) | count and ascending residues modulo p |
| [`HenselLift`](#hensellift) | simple root, absolute precision in digits |
| [`HenselLiftGeneral`](#henselliftgeneral) | root with nonunit derivative, absolute precision |
| [`SimpleRoots`](#simpleroots) | count and lifted simple roots |
| [`NewtonPolygon`](#newtonpolygon) | count and lower-hull vertices |
| [`RootValuations`](#rootvaluations) | count and rational exponents with multiplicities |
| [`RootsInZp`](#rootsinzp) | count and integral roots, including nonunit derivatives |
| [`Sqrt`](#sqrt) | square root; loses one relative digit at p = 2 |
| [`IsSquare`](#issquare) | dimensionless bool |
| [`Teichmuller`](#teichmuller) | representative at requested relative precision |
| [`HilbertSymbol`](#hilbertsymbol) | dimensionless sign, `int8` |
| [`SquareClass`](#squareclass) | dimensionless representative, `*big.Int` |
| [`FormDiscriminant`](#formdiscriminant) | dimensionless square-class representative |
| [`HasseInvariant`](#hasseinvariant) | dimensionless sign, `int8` |
| [`IsIsotropic`](#isisotropic) | dimensionless bool |
| [`Log`](#log) | Iwasawa logarithm, log(p) = 0, r absolute digits |
| [`Exp`](#exp) | exponential, absolute precision capped by 2^62 |
| [`PrincipalUnit`](#principalunit) | principal unit, r relative digits |
| [`UnitPower`](#unitpower) | principal-unit power, precision from both inputs |
| [`PrincipalRoot`](#principalroot) | principal root, r relative digits |
| [`NthRootCount`](#nthrootcount) | dimensionless count of roots of unity, `uint64` |
| [`IsNthPower`](#isnthpower) | dimensionless bool |
| [`NthRoot`](#nthroot) | root, r relative digits |
| [`MoritaGamma`](#moritagamma) | unit, absolute precision capped by 2^20 |
| [`FactorialUnit`](#factorialunit) | unit of n!, requested relative digits |
| [`FactorialPadic`](#factorialpadic) | n!, requested relative digits |
| [`BinomialPadic`](#binomialpadic) | C(n,k), requested relative digits |
| `Padic` | private fields; pass pointers to functions |
| [`NewPadic`](#newpadic) | checked prime, valuation, unit and precision |
| [`Zero`](#zero) | zero with given absolute precision |
| [`Padic.Prime`](#prime) | prime base, `uint64` |
| [`Padic.Valuation`](#padicvaluation) | exponent, `int32` |
| [`Padic.Unit`](#unit) | residue, `uint64` |
| [`Padic.Precision`](#precision) | relative digits, `uint32` |
| [`Padic.AbsolutePrecision`](#absoluteprecision) | error exponent, `int32` |
| [`Padic.IsZero`](#iszero) | unit equals zero |
| `error` | Go error interface |
| `Vertex` | `Index`, `Valuation` (`uint32`) |
| `RootValuation` | `Numerator`, `Denominator`, `Count` |
| `Version` | library version string |
| `*big.Int` | checked to the corresponding Rust range |

### `Valuation`

- **In plain words:** Tells you how many times your prime divides a whole number. Use it when you want to know how "p-heavy" a number is.
- **Call:** `func Valuation(p uint64, n *big.Int) (uint32, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | p | `uint64` | none | the prime base | prime, up to 2^64 |
  | n | `*big.Int` | none | the whole number | not zero; fits 128 bits |
- **Result:** `uint32`, a count of factors of p, in powers of p. It is 0 or more.
- **Errors:**
  - Cause: `p` is not prime, or `n` is 0 (a count would never end).
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
v, err := padic.Valuation(2, big.NewInt(40))
if err != nil {
	panic(err)
}
fmt.Println(v)
```

```text
3
```

- **Method:** Divide `n` by `p` again and again and count the divisions.

### `RationalValuation`

- **In plain words:** Tells you how many times your prime divides a fraction. A negative answer means the prime divides the bottom part more often.
- **Call:** `func RationalValuation(p uint64, num, den *big.Int) (int32, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | p | `uint64` | none | the prime base | prime, up to 2^64 |
  | num | `*big.Int` | none | top of the fraction | not zero; fits 128 bits |
  | den | `*big.Int` | none | bottom of the fraction | not zero; fits 128 bits |
- **Result:** `int32`, an exponent of p, in powers of p. It can be negative.
- **Errors:**
  - Cause: `p` is not prime, `den` is 0, or `num` is 0.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
v, err := padic.RationalValuation(3, big.NewInt(18), big.NewInt(5))
if err != nil {
	panic(err)
}
fmt.Println(v)
```

```text
2
```

- **Method:** Count the factors of `p` in `num` and subtract the count for `den`.

### `FactorialValuation`

- **In plain words:** Tells you how many times your prime divides `n!` (1 x 2 x ... x n). You get the answer without building the huge product.
- **Call:** `func FactorialValuation(p, n uint64) (uint64, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | p | `uint64` | none | the prime base | prime, up to 2^64 |
  | n | `uint64` | none | the number whose factorial you use | 0 up to 2^64 - 1 |
- **Result:** `uint64`, the exponent of p in n!, in powers of p.
- **Errors:**
  - Cause: `p` is not prime.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
v, err := padic.FactorialValuation(5, 100)
if err != nil {
	panic(err)
}
fmt.Println(v)
```

```text
24
```

- **Method:** Add `n/p`, `n/p^2`, `n/p^3` and so on, each rounded down (Legendre's formula).

### `BinomialValuation`

- **In plain words:** Tells you how many times your prime divides "n choose k", the number of ways to pick `k` items from `n`.
- **Call:** `func BinomialValuation(p, n, k uint64) (uint64, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | p | `uint64` | none | the prime base | prime, up to 2^64 |
  | n | `uint64` | none | top of the binomial | 0 up to 2^64 - 1 |
  | k | `uint64` | none | bottom of the binomial | not larger than n |
- **Result:** `uint64`, the exponent of p in C(n, k), in powers of p.
- **Errors:**
  - Cause: `p` is not prime, or `k` is larger than `n`.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
v, err := padic.BinomialValuation(2, 10, 3)
if err != nil {
	panic(err)
}
fmt.Println(v)
```

```text
3
```

- **Method:** Take the count for `n!` and subtract the counts for `k!` and `(n-k)!`.

### `PadicAbs`

- **In plain words:** Tells you how "big" a fraction is when you look at it through your prime. A number with many factors of `p` counts as small.
- **Call:** `var PadicAbs = padicAbs  // func(p uint64, num, den *big.Int) (absNum, absDen *big.Int, err error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | p | `uint64` | none | the prime base | prime, up to 2^64 |
  | num | `*big.Int` | none | top of the fraction | fits 128 bits |
  | den | `*big.Int` | none | bottom of the fraction | not zero; fits 128 bits |
- **Result:** two `*big.Int` values: the top and the bottom of the exact fraction, no unit. Zero gives 0 and 1.
- **Errors:**
  - Cause: `p` is not prime, `den` is 0, or the answer does not fit in 128 bits.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
top, bottom, err := padic.PadicAbs(2, big.NewInt(40), big.NewInt(3))
if err != nil {
	panic(err)
}
fmt.Println(top, bottom)
```

```text
1 8
```

- **Method:** Find the valuation `v` and return `p` to the power `-v` as a fraction.

### `FromInteger`

- **In plain words:** Turns a whole number into a p-adic number. Use it to enter your data.
- **Call:** `func FromInteger(p uint64, n *big.Int, prec uint32) (Padic, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | p | `uint64` | none | the prime base | prime, up to 2^64 |
  | n | `*big.Int` | none | the whole number | fits 128 bits |
  | prec | `uint32` | digits | digits to keep | at least 1; p^prec at most 2^62 |
- **Result:** `Padic` with `prec` digits of relative precision. Zero gives a zero with the stated precision.
- **Errors:**
  - Cause: `p` is not prime, `prec` is 0, or `p^prec` is more than 2^62.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
x, err := padic.FromInteger(7, big.NewInt(100), 4)
if err != nil {
	panic(err)
}
fmt.Println(x.Valuation(), x.Unit(), x.Precision())
```

```text
0 100 4
```

- **Method:** Reduce `n` modulo `p^prec` and store the digits.

### `FromRational`

- **In plain words:** Turns a fraction into a p-adic number. Use it when your data is a fraction such as 3/7.
- **Call:** `func FromRational(p uint64, num, den *big.Int, prec uint32) (Padic, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | p | `uint64` | none | the prime base | prime, up to 2^64 |
  | num | `*big.Int` | none | top of the fraction | fits 128 bits |
  | den | `*big.Int` | none | bottom of the fraction | not zero; fits 128 bits |
  | prec | `uint32` | digits | digits to keep | at least 1; p^prec at most 2^62 |
- **Result:** `Padic` with `prec` digits of relative precision.
- **Errors:**
  - Cause: `p` is not prime, `den` is 0, `prec` is 0, or `p^prec` is more than 2^62.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
x, err := padic.FromRational(5, big.NewInt(1), big.NewInt(3), 4)
if err != nil {
	panic(err)
}
fmt.Println(x.Valuation(), x.Unit(), x.Precision())
```

```text
0 417 4
```

- **Method:** Divide `num` by `den` using exact modular arithmetic.

### `Teichmuller`

- **In plain words:** Gives the "cleanest" p-adic number that has the same last digit as `a`. Use it when you need a root of 1 that matches a residue.
- **Call:** `func Teichmuller(p, a uint64, prec uint32) (Padic, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | p | `uint64` | none | the prime base | prime, up to 2^64 |
  | a | `uint64` | none | the last digit | 0 up to p - 1 |
  | prec | `uint32` | digits | digits to keep | at least 1; p^prec at most 2^62 |
- **Result:** `Padic` with `prec` relative digits. The input 0 gives a zero.
- **Errors:**
  - Cause: `p` is not prime, `a` is `p` or more, `prec` is 0, or `p^prec` is more than 2^62.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
x, err := padic.Teichmuller(7, 2, 5)
if err != nil {
	panic(err)
}
fmt.Println(x.Valuation(), x.Unit(), x.Precision())
```

```text
0 1353 5
```

- **Method:** Raise `a` to the power `p` again and again until the digits stop changing.

### `FromDigits`

- **In plain words:** Builds a p-adic number from its digits, lowest digit first.
- **Call:** `func FromDigits(p uint64, val int32, digits []uint64) (Padic, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | p | `uint64` | none | the prime base | prime, up to 2^64 |
  | val | `int32` | powers of p | power of p of the first digit | -2^30 to 2^30 |
  | digits | `[]uint64` | none | digits in base p, lowest first | 1 or more; each below p; p^length at most 2^62 |
- **Result:** `Padic` with absolute precision val plus the number of digits.
- **Errors:**
  - Cause: `p` is not prime, `val` is out of range, `digits` is empty, a digit is `p` or more, or there are too many digits. It also fails when the final power is out of range.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
x, err := padic.FromDigits(5, 0, []uint64{1, 2, 3})
if err != nil {
	panic(err)
}
fmt.Println(x.Valuation(), x.Unit(), x.Precision())
```

```text
0 86 3
```

- **Method:** Sum `digit[i] x p^i`, multiply by `p^val` and store the result in normal form.

### `Add`

- **In plain words:** Adds two p-adic numbers. The answer is only as exact as the less exact input.
- **Call:** `func Add(a, b *Padic) (Padic, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | a, b | `*Padic` | none | the two p-adic numbers | same prime |
- **Result:** `Padic`, the sum, with the smaller absolute precision of the two inputs.
- **Errors:**
  - Cause: The primes differ, or the result power is out of range (beyond 2^30).
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
a, err := padic.NewPadic(5, 0, 7, 3)
if err != nil {
	panic(err)
}
b, err := padic.NewPadic(5, 0, 12, 3)
if err != nil {
	panic(err)
}
s, err := padic.Add(&a, &b)
if err != nil {
	panic(err)
}
fmt.Println(s.Valuation(), s.Unit(), s.Precision())
```

```text
0 19 3
```

- **Method:** Add the aligned digits and cut to the smaller precision.

### `Sub`

- **In plain words:** Subtracts one p-adic number from another. A zero answer means only that the two agree to their precision.
- **Call:** `func Sub(a, b *Padic) (Padic, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | a, b | `*Padic` | none | the two p-adic numbers | same prime |
- **Result:** `Padic`, the difference, with the smaller absolute precision of the two inputs.
- **Errors:**
  - Cause: The primes differ, or the result power is out of range.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
a, err := padic.NewPadic(5, 0, 7, 3)
if err != nil {
	panic(err)
}
b, err := padic.NewPadic(5, 0, 12, 3)
if err != nil {
	panic(err)
}
d, err := padic.Sub(&a, &b)
if err != nil {
	panic(err)
}
fmt.Println(d.Valuation(), d.Unit(), d.Precision())
```

```text
1 24 2
```

- **Method:** Add `a` and the negation of `b`.

### `Neg`

- **In plain words:** Flips the sign of a p-adic number.
- **Call:** `func Neg(x *Padic) Padic`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | x | `*Padic` | none | a p-adic number | a valid value from `NewPadic` or `Zero` |
- **Result:** `Padic`, the negative of `x`, with the same precision.
- **Errors:** none. This call returns no error.
- **Example:**

```go
a, err := padic.NewPadic(5, 0, 7, 3)
if err != nil {
	panic(err)
}
n := padic.Neg(&a)
fmt.Println(n.Valuation(), n.Unit(), n.Precision())
```

```text
0 118 3
```

- **Method:** Subtract the unit from `p^precision` and keep the valuation.

### `Mul`

- **In plain words:** Multiplies two p-adic numbers.
- **Call:** `func Mul(a, b *Padic) (Padic, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | a, b | `*Padic` | none | the two p-adic numbers | same prime |
- **Result:** `Padic`, the product, with the smaller relative precision of the two inputs.
- **Errors:**
  - Cause: The primes differ, or the result power is out of range.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
a, err := padic.NewPadic(5, 0, 7, 3)
if err != nil {
	panic(err)
}
b, err := padic.NewPadic(5, 0, 12, 3)
if err != nil {
	panic(err)
}
m, err := padic.Mul(&a, &b)
if err != nil {
	panic(err)
}
fmt.Println(m.Valuation(), m.Unit(), m.Precision())
```

```text
0 84 3
```

- **Method:** Multiply the units, add the valuations and cut to the smaller precision.

### `Div`

- **In plain words:** Divides one p-adic number by another.
- **Call:** `func Div(a, b *Padic) (Padic, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | a, b | `*Padic` | none | the two p-adic numbers | same prime |
- **Result:** `Padic`, the quotient, with the smaller relative precision of the two inputs.
- **Errors:**
  - Cause: The primes differ, `b` is a zero, or the result power is out of range.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
a, err := padic.NewPadic(5, 0, 7, 3)
if err != nil {
	panic(err)
}
b, err := padic.NewPadic(5, 0, 12, 3)
if err != nil {
	panic(err)
}
q, err := padic.Div(&a, &b)
if err != nil {
	panic(err)
}
fmt.Println(q.Valuation(), q.Unit(), q.Precision())
```

```text
0 11 3
```

- **Method:** Multiply `a` by the inverse of the unit of `b`.

### `Inverse`

- **In plain words:** Gives `1 / x`. Use it when you need to divide by `x` later.
- **Call:** `func Inverse(x *Padic) (Padic, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | x | `*Padic` | none | a p-adic number | a valid value from `NewPadic` or `Zero` |
- **Result:** `Padic`, the inverse of `x`, with the same relative precision.
- **Errors:**
  - Cause: `x` is a zero.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
a, err := padic.NewPadic(5, 0, 7, 3)
if err != nil {
	panic(err)
}
r, err := padic.Inverse(&a)
if err != nil {
	panic(err)
}
fmt.Println(r.Valuation(), r.Unit(), r.Precision())
```

```text
0 18 3
```

- **Method:** Invert the unit modulo `p^precision` and negate the valuation.

### `Pow`

- **In plain words:** Raises a p-adic number to a whole power. A negative power divides.
- **Call:** `func Pow(x *Padic, e int64) (Padic, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | x | `*Padic` | none | a p-adic number | a valid value from `NewPadic` or `Zero` |
  | e | `int64` | none | the exponent | any whole number; the result power must stay within 2^30 |
- **Result:** `Padic`, `x` to the power `e`, with the same relative precision.
- **Errors:**
  - Cause: `x` is a zero and `e` is 0 or less, or the result power is out of range.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
a, err := padic.NewPadic(5, 0, 7, 3)
if err != nil {
	panic(err)
}
r, err := padic.Pow(&a, 3)
if err != nil {
	panic(err)
}
fmt.Println(r.Valuation(), r.Unit(), r.Precision())
```

```text
0 93 3
```

- **Method:** Repeated squaring modulo `p^precision`.

### `Digits`

- **In plain words:** Writes the digits of a p-adic number into your list, lowest digit first.
- **Call:** `func Digits(x *Padic, out []uint64) (int, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | x | `*Padic` | none | a p-adic number | a valid value from `NewPadic` or `Zero` |
  | out | `[]uint64` | none | the list that receives the digits | room for `x.Precision()` digits (at most 62) |
- **Result:** `int`, the count of digits written, lowest first. A zero writes none.
- **Errors:**
  - Cause: `out` is too short.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
a, err := padic.NewPadic(5, 0, 38, 3)
if err != nil {
	panic(err)
}
out := make([]uint64, 62)
n, err := padic.Digits(&a, out)
if err != nil {
	panic(err)
}
fmt.Println(n, out[:n])
```

```text
3 [3 2 1]
```

- **Method:** Read the unit in base `p`.

### `ToRational`

- **In plain words:** Finds the small fraction that a p-adic number stands for. Use it to get a readable answer back.
- **Call:** `func ToRational(x *Padic) (num, den *big.Int, err error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | x | `*Padic` | none | a p-adic number | a valid value from `NewPadic` or `Zero` |
- **Result:** two `*big.Int` values: the top and the bottom of the fraction. The bottom is above 0. No unit.
- **Errors:**
  - Cause: No small enough fraction fits the digits, or the numbers do not fit 128 bits.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
x, err := padic.FromRational(7, big.NewInt(3), big.NewInt(4), 10)
if err != nil {
	panic(err)
}
top, bottom, err := padic.ToRational(&x)
if err != nil {
	panic(err)
}
fmt.Println(top, bottom)
```

```text
3 4
```

- **Method:** Rational reconstruction: find the fraction whose parts are at most the square root of half the modulus.

### `MahlerCoefficients`

- **In plain words:** Turns a list of sample values `f(0), f(1), ...` into the Mahler coefficients, which describe a function on whole numbers.
- **Call:** `func MahlerCoefficients(values, out []Padic) (int, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | values | `[]Padic` | none | the values of a function at 0, 1, 2, ... | 1 to 64 numbers with one prime |
  | out | `[]Padic` | none | the list that receives the coefficients | at least as long as `values` |
- **Result:** `int`, the count written. It equals `len(values)`.
- **Errors:**
  - Cause: `values` is empty, longer than 64, or mixes primes; `out` is too short; or a step overflows the power range.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
vals := make([]padic.Padic, 3)
for i, u := range []uint64{1, 2, 4} {
	v, err := padic.NewPadic(3, 0, u, 2)
	if err != nil {
		panic(err)
	}
	vals[i] = v
}
out := make([]padic.Padic, 3)
n, err := padic.MahlerCoefficients(vals, out)
if err != nil {
	panic(err)
}
for _, c := range out[:n] {
	fmt.Println(c.Valuation(), c.Unit(), c.Precision())
}
```

```text
0 1 2
0 1 2
0 1 2
```

- **Method:** Take repeated forward differences.

### `MahlerValues`

- **In plain words:** Does the reverse of `mahler_coefficients`: it turns the coefficients back into the sample values.
- **Call:** `func MahlerValues(coeffs, out []Padic) (int, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | coeffs | `[]Padic` | none | the Mahler coefficients | 1 to 64 numbers with one prime |
  | out | `[]Padic` | none | the list that receives the values | at least as long as `coeffs` |
- **Result:** `int`, the count written. It equals `len(coeffs)`.
- **Errors:**
  - Cause: `coeffs` is empty, longer than 64, or mixes primes; `out` is too short; or a step overflows.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
coeffs := make([]padic.Padic, 3)
for i, u := range []uint64{1, 1, 2} {
	c, err := padic.NewPadic(3, 0, u, 2)
	if err != nil {
		panic(err)
	}
	coeffs[i] = c
}
out := make([]padic.Padic, 3)
n, err := padic.MahlerValues(coeffs, out)
if err != nil {
	panic(err)
}
for _, v := range out[:n] {
	fmt.Println(v.Valuation(), v.Unit(), v.Precision())
}
```

```text
0 1 2
0 2 2
0 5 2
```

- **Method:** Sum with binomial weights, in place.

### `MoritaGamma`

- **In plain words:** Gives Morita's p-adic gamma function, a smooth stand-in for the factorial on p-adic numbers. It is not the usual gamma function.
- **Call:** `func MoritaGamma(x *Padic) (Padic, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | x | `*Padic` | none | a p-adic number | prime up to 2^20; valuation 0 or more; absolute precision at least 1 |
- **Result:** `Padic`, a unit (valuation 0). Its precision is capped near 2^20 residues.
- **Errors:**
  - Cause: The prime is above 2^20, the valuation is negative, or the absolute precision is below 1.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
x, err := padic.NewPadic(5, 0, 3, 4)
if err != nil {
	panic(err)
}
g, err := padic.MoritaGamma(&x)
if err != nil {
	panic(err)
}
fmt.Println(g.Valuation(), g.Unit(), g.Precision())
```

```text
0 623 4
```

- **Method:** Multiply the integers below `n` that `p` does not divide, with a sign, and extend by continuity.

### `FactorialUnit`

- **In plain words:** Gives `n!` with all factors of `p` removed. Use it when only the part that `p` does not divide matters.
- **Call:** `func FactorialUnit(p, n uint64, prec uint32) (Padic, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | p | `uint64` | none | the prime base | prime, up to 2^20 |
  | n | `uint64` | none | the number whose factorial you use | 0 up to 2^64 - 1 |
  | prec | `uint32` | digits | digits to keep | at least 1; p^prec at most 2^20 |
- **Result:** `Padic` with valuation 0 and `prec` digits.
- **Errors:**
  - Cause: `p` is not prime or is above 2^20, or `prec` is out of range.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
x, err := padic.FactorialUnit(5, 10, 3)
if err != nil {
	panic(err)
}
fmt.Println(x.Valuation(), x.Unit(), x.Precision())
```

```text
0 27 3
```

- **Method:** Multiply complete blocks of residues modulo `p^prec` and recurse on `n/p`.

### `FactorialPadic`

- **In plain words:** Gives `n!` as a p-adic number, with both the power of `p` and the digits.
- **Call:** `func FactorialPadic(p, n uint64, prec uint32) (Padic, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | p | `uint64` | none | the prime base | prime, up to 2^20 |
  | n | `uint64` | none | the number whose factorial you use | any `uint64` |
  | prec | `uint32` | digits | digits to keep | at least 1; p^prec at most 2^20 |
- **Result:** `Padic`, n!, with `prec` digits.
- **Errors:**
  - Cause: `p` or `prec` is out of range, or the power of `p` in `n!` is above 2^30.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
x, err := padic.FactorialPadic(5, 10, 3)
if err != nil {
	panic(err)
}
fmt.Println(x.Valuation(), x.Unit(), x.Precision())
```

```text
2 27 3
```

- **Method:** Use Legendre's formula for the power and `factorial_unit` for the digits.

### `BinomialPadic`

- **In plain words:** Gives "n choose k" as a p-adic number.
- **Call:** `func BinomialPadic(p, n, k uint64, prec uint32) (Padic, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | p | `uint64` | none | the prime base | prime, up to 2^20 |
  | n | `uint64` | none | top of the binomial | any `uint64` |
  | k | `uint64` | none | bottom of the binomial | not above n |
  | prec | `uint32` | digits | digits to keep | at least 1; p^prec at most 2^20 |
- **Result:** `Padic`, C(n, k), with `prec` digits.
- **Errors:**
  - Cause: `p` or `prec` is out of range, `k` is above `n`, or the power of `p` is above 2^30.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
x, err := padic.BinomialPadic(5, 10, 3, 3)
if err != nil {
	panic(err)
}
fmt.Println(x.Valuation(), x.Unit(), x.Precision())
```

```text
1 24 3
```

- **Method:** Divide the factorial units and use the binomial valuation.

### `RootsModP`

- **In plain words:** Finds every whole number from 0 to `p - 1` that makes the polynomial divisible by `p`. These are the starting points for exact roots.
- **Call:** `func RootsModP(p uint64, coeffs []int64, out []uint64) (int, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | p | `uint64` | none | the prime base | prime, up to 2^20 |
  | coeffs | `[]int64` | none | polynomial coefficients, lowest power first | 1 to 33 values |
  | out | `[]uint64` | none | the list that receives the roots | room for `len(coeffs) - 1` roots |
- **Result:** `int`, the count of roots. Each root is written once, in rising order, as a residue modulo p.
- **Errors:**
  - Cause: `p` is out of range, `coeffs` is empty or too long, `out` is too short, or every coefficient is divisible by `p`.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
roots := make([]uint64, 2)
n, err := padic.RootsModP(7, []int64{-2, 0, 1}, roots)
if err != nil {
	panic(err)
}
fmt.Println(n, roots[:n])
```

```text
2 [3 4]
```

- **Method:** Test every residue.

### `HenselLift`

- **In plain words:** Improves one known root modulo `p` to many digits. Use it when the root is simple (the polynomial is not flat there).
- **Call:** `func HenselLift(p uint64, coeffs []int64, a0 uint64, prec uint32) (Padic, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | p | `uint64` | none | the prime base | prime, up to 2^64 |
  | coeffs | `[]int64` | none | polynomial coefficients, lowest power first | 1 to 33 values |
  | a0 | `uint64` | none | the known root modulo p | below p; a simple root |
  | prec | `uint32` | digits | digits to keep | at least 1; p^prec at most 2^62 |
- **Result:** `Padic` with absolute precision `prec` digits.
- **Errors:**
  - Cause: `p` is not prime, `coeffs` has a bad length, `a0` is `p` or more, `prec` is out of range, or `a0` is not a simple root.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
x, err := padic.HenselLift(7, []int64{-2, 0, 1}, 3, 5)
if err != nil {
	panic(err)
}
fmt.Println(x.Valuation(), x.Unit(), x.Precision())
```

```text
0 4567 5
```

- **Method:** Newton's method modulo `p^prec`.

### `HenselLiftGeneral`

- **In plain words:** Improves a root even when the polynomial is flat at the starting point, if the start is close enough.
- **Call:** `func HenselLiftGeneral(p uint64, coeffs []int64, a0 uint64, k, prec uint32) (Padic, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | p | `uint64` | none | the prime base | prime, up to 2^64 |
  | coeffs | `[]int64` | none | polynomial coefficients, lowest power first | 1 to 33 values |
  | a0 | `uint64` | none | the start value | below p^k |
  | k | `uint32` | digits | the digits of a0 | p^k at most 2^62 |
  | prec | `uint32` | digits | digits to reach | at least 1 |
- **Result:** `Padic` with absolute precision `prec` digits.
- **Errors:**
  - Cause: An input is out of range, the derivative is 0, the start is not close enough to a root, or the work modulus is above 2^62.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
x, err := padic.HenselLiftGeneral(2, []int64{-17, 0, 1}, 1, 3, 10)
if err != nil {
	panic(err)
}
fmt.Println(x.Valuation(), x.Unit(), x.Precision())
```

```text
0 745 10
```

- **Method:** Newton's method after dividing out the power of `p` of the derivative.

### `SimpleRoots`

- **In plain words:** Finds every simple root in the p-adic whole numbers, with many digits.
- **Call:** `func SimpleRoots(p uint64, coeffs []int64, prec uint32, out []Padic) (int, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | p | `uint64` | none | the prime base | prime, up to 2^20 |
  | coeffs | `[]int64` | none | polynomial coefficients, lowest power first | 1 to 33 values |
  | prec | `uint32` | digits | digits to keep | at least 1; p^prec at most 2^62 |
  | out | `[]Padic` | none | the list that receives the roots | room for `len(coeffs) - 1` roots |
- **Result:** `int`, the count of roots written, in order modulo p. Double roots are skipped.
- **Errors:**
  - Cause: An input is out of range, or every coefficient is divisible by `p`.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
roots := make([]padic.Padic, 2)
n, err := padic.SimpleRoots(7, []int64{-2, 0, 1}, 4, roots)
if err != nil {
	panic(err)
}
for _, r := range roots[:n] {
	fmt.Println(r.Valuation(), r.Unit(), r.Precision())
}
```

```text
0 2166 4
0 235 4
```

- **Method:** Find roots modulo `p` and lift each with Newton's method.

### `NewtonPolygon`

- **In plain words:** Draws the "Newton polygon" of a polynomial: a lower outline that shows how big the roots are.
- **Call:** `func NewtonPolygon(p uint64, coeffs []int64, out []Vertex) (int, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | p | `uint64` | none | the prime base | prime, up to 2^64 |
  | coeffs | `[]int64` | none | polynomial coefficients, lowest power first | 1 to 33 values, not all 0 |
  | out | `[]Vertex` | none | the list that receives the corner points | room for `len(coeffs)` points |
- **Result:** `int`, the count of corner points written. Each `Vertex` has `Index` and `Valuation` (both `uint32`).
- **Errors:**
  - Cause: `p` is not prime, `coeffs` is empty, too long or all zero, or `out` is too short.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
pts := make([]padic.Vertex, 3)
n, err := padic.NewtonPolygon(2, []int64{4, 2, 1}, pts)
if err != nil {
	panic(err)
}
fmt.Println(n, pts[:n])
```

```text
2 [{0 2} {2 0}]
```

- **Method:** Take the lower convex hull of the points (index, valuation of the coefficient).

### `RootValuations`

- **In plain words:** Tells you the sizes of the roots of a polynomial without finding them.
- **Call:** `func RootValuations(p uint64, coeffs []int64, out []RootValuation) (int, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | p | `uint64` | none | the prime base | prime, up to 2^64 |
  | coeffs | `[]int64` | none | polynomial coefficients, lowest power first | 1 to 33 values, not all 0 |
  | out | `[]RootValuation` | none | the list that receives the triples | room for `len(coeffs)` triples |
- **Result:** `int`, the count of triples written. Each `RootValuation` has `Numerator` (`int64`), `Denominator` (`uint64`) and `Count` (`uint32`): the size of the roots as a fraction, in powers of p, and how many roots have it.
- **Errors:**
  - Cause: `p` is not prime, `coeffs` is empty, too long or all zero, or `out` is too short.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
vs := make([]padic.RootValuation, 3)
n, err := padic.RootValuations(2, []int64{4, 2, 1}, vs)
if err != nil {
	panic(err)
}
fmt.Println(n, vs[:n])
```

```text
1 [{1 1 2}]
```

- **Method:** Read the slopes of the Newton polygon.

### `RootsInZp`

- **In plain words:** Finds every root in the p-adic whole numbers, even double roots.
- **Call:** `func RootsInZp(p uint64, coeffs []int64, prec uint32, out []Padic) (int, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | p | `uint64` | none | the prime base | prime, up to 2^20 |
  | coeffs | `[]int64` | none | polynomial coefficients, lowest power first | 1 to 33 values; degree at most 32 |
  | prec | `uint32` | digits | digits to keep | at least 1 |
  | out | `[]Padic` | none | the list that receives the roots | room for the degree many roots |
- **Result:** `int`, the count of roots written.
- **Errors:**
  - Cause: An input is out of range, every coefficient is divisible by `p`, a repeated root cannot be resolved, or the work modulus is above 2^62.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
roots := make([]padic.Padic, 2)
n, err := padic.RootsInZp(7, []int64{-2, 0, 1}, 4, roots)
if err != nil {
	panic(err)
}
for _, r := range roots[:n] {
	fmt.Println(r.Valuation(), r.Unit(), r.Precision())
}
```

```text
0 2166 4
0 235 4
```

- **Method:** Search digit by digit and lift each branch.

### `Sqrt`

- **In plain words:** Finds a square root of a p-adic number, if one exists.
- **Call:** `func Sqrt(x *Padic) (Padic, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | x | `*Padic` | none | a p-adic number | a valid value from `NewPadic` or `Zero` |
- **Result:** `Padic`, a square root. For odd p it keeps the relative precision. For p = 2 it loses one digit.
- **Errors:**
  - Cause: `x` has an odd valuation, its unit is not a square, or (prime 2) it has fewer than 3 good digits.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
x, err := padic.NewPadic(7, 0, 2, 4)
if err != nil {
	panic(err)
}
r, err := padic.Sqrt(&x)
if err != nil {
	panic(err)
}
fmt.Println(r.Valuation(), r.Unit(), r.Precision())
```

```text
0 2166 4
```

- **Method:** Newton's method on the unit, then halve the valuation.

### `IsSquare`

- **In plain words:** Tells you whether a p-adic number has a square root. Use it when you do not need the root itself.
- **Call:** `func IsSquare(x *Padic) (bool, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | x | `*Padic` | none | a p-adic number | a valid value from `NewPadic` or `Zero` |
- **Result:** `bool`. A zero gives `true`.
- **Errors:**
  - Cause: Prime 2 with an even valuation and fewer than 3 good digits.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
x, err := padic.NewPadic(7, 0, 3, 4)
if err != nil {
	panic(err)
}
ok, err := padic.IsSquare(&x)
if err != nil {
	panic(err)
}
fmt.Println(ok)
```

```text
false
```

- **Method:** Check that the valuation is even and the unit is a square.

### `HilbertSymbol`

- **In plain words:** Gives the Hilbert symbol of two numbers: `1` if `a x^2 + b y^2 = 1` can be solved, `-1` if not.
- **Call:** `func HilbertSymbol(a, b *Padic) (int8, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | a | `*Padic` | none | the first number | not zero; for p = 2, at least 3 good digits |
  | b | `*Padic` | none | the second number | not zero; same prime as `a`; for p = 2, at least 3 good digits |
- **Result:** `int8`, the sign 1 or -1.
- **Errors:**
  - Cause: The primes differ, a number is zero, or prime 2 has too few digits.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
a, err := padic.NewPadic(7, 0, 3, 2)
if err != nil {
	panic(err)
}
b, err := padic.NewPadic(7, 1, 1, 2)
if err != nil {
	panic(err)
}
s, err := padic.HilbertSymbol(&a, &b)
if err != nil {
	panic(err)
}
fmt.Println(s)
```

```text
-1
```

- **Method:** Use the standard formula with Legendre symbols.

### `SquareClass`

- **In plain words:** Sorts a number into its "square class": two numbers share a class when one is the other times a square.
- **Call:** `func SquareClass(x *Padic) (*big.Int, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | x | `*Padic` | none | a p-adic number | not zero; for p = 2, at least 3 good digits |
- **Result:** `*big.Int`, a small whole number that stands for the class. No unit.
- **Errors:**
  - Cause: `x` is a zero, or prime 2 has too few digits.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
x, err := padic.NewPadic(7, 1, 3, 2)
if err != nil {
	panic(err)
}
c, err := padic.SquareClass(&x)
if err != nil {
	panic(err)
}
fmt.Println(c)
```

```text
21
```

- **Method:** Look at the valuation and the unit modulo 8 (prime 2) or the residue (odd prime).

### `FormDiscriminant`

- **In plain words:** Gives the square class of the product of the numbers on the diagonal of a quadratic form.
- **Call:** `func FormDiscriminant(diag []Padic) (*big.Int, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | diag | `[]Padic` | none | the diagonal numbers of a quadratic form | 1 to 8 nonzero numbers, same prime; for p = 2, 3 good digits each |
- **Result:** `*big.Int`, a small whole number that stands for the class of the product. No unit.
- **Errors:**
  - Cause: `diag` is empty, too long or mixes primes; an entry is zero or has too few digits; or the product is out of range.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
a, err := padic.NewPadic(7, 0, 1, 2)
if err != nil {
	panic(err)
}
b, err := padic.NewPadic(7, 1, 3, 2)
if err != nil {
	panic(err)
}
d, err := padic.FormDiscriminant([]padic.Padic{a, b})
if err != nil {
	panic(err)
}
fmt.Println(d)
```

```text
21
```

- **Method:** Multiply the entries and take the square class.

### `HasseInvariant`

- **In plain words:** Gives a sign that, with the discriminant, tells quadratic forms apart.
- **Call:** `func HasseInvariant(diag []Padic) (int8, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | diag | `[]Padic` | none | the diagonal numbers of a quadratic form | 1 to 8 nonzero numbers, same prime; for p = 2, 3 good digits each |
- **Result:** `int8`, the sign 1 or -1.
- **Errors:**
  - Cause: `diag` is empty, too long or mixes primes, or an entry is zero or has too few digits.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
a, err := padic.NewPadic(7, 0, 1, 2)
if err != nil {
	panic(err)
}
b, err := padic.NewPadic(7, 1, 3, 2)
if err != nil {
	panic(err)
}
h, err := padic.HasseInvariant([]padic.Padic{a, b})
if err != nil {
	panic(err)
}
fmt.Println(h)
```

```text
1
```

- **Method:** Multiply the Hilbert symbols of all pairs of entries.

### `IsIsotropic`

- **In plain words:** Tells you whether a quadratic form can be zero for some input that is not all zeros.
- **Call:** `func IsIsotropic(diag []Padic) (bool, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | diag | `[]Padic` | none | the diagonal numbers of a quadratic form | 1 to 8 nonzero numbers, same prime; for p = 2, 3 good digits each |
- **Result:** `bool`.
- **Errors:**
  - Cause: `diag` is empty, too long or mixes primes, an entry is zero or has too few digits, or the determinant is out of range.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
a, err := padic.NewPadic(7, 0, 1, 2)
if err != nil {
	panic(err)
}
b, err := padic.NewPadic(7, 1, 3, 2)
if err != nil {
	panic(err)
}
ok, err := padic.IsIsotropic([]padic.Padic{a, b})
if err != nil {
	panic(err)
}
fmt.Println(ok)
```

```text
false
```

- **Method:** Use the size of the form, the discriminant and the Hasse invariant.

### `Log`

- **In plain words:** Gives the p-adic logarithm of a number. Use it to turn products into sums.
- **Call:** `func Log(x *Padic) (Padic, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | x | `*Padic` | none | a p-adic number | not zero |
- **Result:** `Padic`, the Iwasawa logarithm, known to the relative precision of `x`.
- **Errors:**
  - Cause: `x` is a zero.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
x, err := padic.NewPadic(5, 0, 6, 4)
if err != nil {
	panic(err)
}
l, err := padic.Log(&x)
if err != nil {
	panic(err)
}
fmt.Println(l.Valuation(), l.Unit(), l.Precision())
```

```text
1 111 3
```

- **Method:** Use the series on the unit part. The factors `p` and `-1` give 0.

### `Exp`

- **In plain words:** Gives the p-adic exponential of a number that is small enough to converge.
- **Call:** `func Exp(x *Padic) (Padic, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | x | `*Padic` | none | a p-adic number | valuation at least 1 (at least 2 for p = 2); a zero needs the same bound |
- **Result:** `Padic`, a unit. Its precision is the smaller of the input precision and the most that fits in 2^62.
- **Errors:**
  - Cause: `x` is outside the range where the series converges.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
x, err := padic.NewPadic(5, 1, 2, 3)
if err != nil {
	panic(err)
}
e, err := padic.Exp(&x)
if err != nil {
	panic(err)
}
fmt.Println(e.Valuation(), e.Unit(), e.Precision())
```

```text
0 436 4
```

- **Method:** Sum the series `x^k / k!`.

### `PrincipalUnit`

- **In plain words:** Strips the power of `p` and the root-of-1 factor from a number, and leaves the part that is close to 1.
- **Call:** `func PrincipalUnit(x *Padic) (Padic, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | x | `*Padic` | none | a p-adic number | not zero |
- **Result:** `Padic`, a number that is 1 modulo p (modulo 4 for p = 2).
- **Errors:**
  - Cause: `x` is a zero.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
x, err := padic.NewPadic(5, 0, 7, 3)
if err != nil {
	panic(err)
}
u, err := padic.PrincipalUnit(&x)
if err != nil {
	panic(err)
}
fmt.Println(u.Valuation(), u.Unit(), u.Precision())
```

```text
0 101 3
```

- **Method:** Divide by the Teichmuller factor of the unit.

### `UnitPower`

- **In plain words:** Raises a number that is close to 1 to a p-adic power, not just a whole power.
- **Call:** `func UnitPower(x, a *Padic) (Padic, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | x | `*Padic` | none | the base | a unit that is 1 modulo p (modulo 4 for p = 2) |
  | a | `*Padic` | none | the exponent, a p-adic number | same prime as `x`; valuation 0 or more |
- **Result:** `Padic`, x to the power a.
- **Errors:**
  - Cause: `x` is not close to 1, `a` has a negative valuation, or the primes differ.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
x, err := padic.NewPadic(5, 0, 6, 3)
if err != nil {
	panic(err)
}
a, err := padic.NewPadic(5, 0, 2, 3)
if err != nil {
	panic(err)
}
r, err := padic.UnitPower(&x, &a)
if err != nil {
	panic(err)
}
fmt.Println(r.Valuation(), r.Unit(), r.Precision())
```

```text
0 36 3
```

- **Method:** Raise `x` to a whole power that agrees with `a` to the needed digits.

### `PrincipalRoot`

- **In plain words:** Finds the n-th root of a number that is close to 1.
- **Call:** `func PrincipalRoot(x *Padic, n uint64) (Padic, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | x | `*Padic` | none | the number | a unit that is 1 modulo p (modulo 4 for p = 2) |
  | n | `uint64` | none | the order of the root | 1 or more; not divisible by p |
- **Result:** `Padic`, the one n-th root that is also close to 1.
- **Errors:**
  - Cause: `x` is a zero or not close to 1, or `n` is 0 or divisible by `p`.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
x, err := padic.NewPadic(5, 0, 6, 3)
if err != nil {
	panic(err)
}
r, err := padic.PrincipalRoot(&x, 3)
if err != nil {
	panic(err)
}
fmt.Println(r.Valuation(), r.Unit(), r.Precision())
```

```text
0 111 3
```

- **Method:** Raise `x` to the inverse of `n` modulo `p^precision`.

### `NthRootCount`

- **In plain words:** Counts how many n-th roots of 1 exist in the p-adic numbers.
- **Call:** `func NthRootCount(p, n uint64) (uint64, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | p | `uint64` | none | the prime base | prime, up to 2^20 |
  | n | `uint64` | none | the order of the root | 1 or more; not divisible by p |
- **Result:** `uint64`, a count with no unit. It is the greatest common divisor of n and p - 1 (1 for p = 2).
- **Errors:**
  - Cause: `p` is not prime or is above 2^20, or `n` is 0 or divisible by `p`.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
c, err := padic.NthRootCount(7, 3)
if err != nil {
	panic(err)
}
fmt.Println(c)
```

```text
3
```

- **Method:** Compute the greatest common divisor.

### `IsNthPower`

- **In plain words:** Tells you whether a number is an n-th power.
- **Call:** `func IsNthPower(x *Padic, n uint64) (bool, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | x | `*Padic` | none | a p-adic number | not zero; prime at most 2^20 |
  | n | `uint64` | none | the order of the root | 1 or more; not divisible by the prime |
- **Result:** `bool`.
- **Errors:**
  - Cause: `x` is a zero, the prime is above 2^20, or `n` is 0 or divisible by the prime.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
x, err := padic.NewPadic(7, 0, 8, 3)
if err != nil {
	panic(err)
}
ok, err := padic.IsNthPower(&x, 3)
if err != nil {
	panic(err)
}
fmt.Println(ok)
```

```text
true
```

- **Method:** Check that `n` divides the valuation and that the residue is an n-th power.

### `NthRoot`

- **In plain words:** Finds an n-th root of a number, when one exists.
- **Call:** `func NthRoot(x *Padic, n uint64) (Padic, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | x | `*Padic` | none | a p-adic number | not zero; prime at most 2^20; its valuation is divisible by n |
  | n | `uint64` | none | the order of the root | 1 or more; not divisible by the prime |
- **Result:** `Padic`, a root with the relative precision of `x`.
- **Errors:**
  - Cause: `x` is a zero or not an n-th power, the prime is above 2^20, or `n` is 0 or divisible by the prime.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
x, err := padic.NewPadic(7, 0, 8, 3)
if err != nil {
	panic(err)
}
r, err := padic.NthRoot(&x, 3)
if err != nil {
	panic(err)
}
fmt.Println(r.Valuation(), r.Unit(), r.Precision())
```

```text
0 36 3
```

- **Method:** Take the root of the residue, then lift it with Newton's method.

### `NewPadic`

- **In plain words:** Builds a p-adic number when you already know its valuation, its unit and its precision.
- **Call:** `func NewPadic(p uint64, val int32, unit uint64, prec uint32) (Padic, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | p | `uint64` | none | the prime base | prime, up to 2^64 |
  | val | `int32` | powers of p | power of p in front | -2^30 to 2^30 |
  | unit | `uint64` | none | the part that p does not divide | below p^prec; not divisible by p (0 for a zero) |
  | prec | `uint32` | digits | digits of the unit | p^prec at most 2^62 |
- **Result:** `Padic`.
- **Errors:**
  - Cause: `p` is not prime, `val` is out of range, `prec` does not fit `unit`, or `unit` is not below `p^prec` or is divisible by `p`.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
x, err := padic.NewPadic(5, 2, 7, 3)
if err != nil {
	panic(err)
}
fmt.Println(x.Prime(), x.Valuation(), x.Unit(), x.Precision())
```

```text
5 2 7 3
```

- **Method:** Check the inputs and store them.

### `Zero`

- **In plain words:** Builds a zero that is known only up to a power of `p`, written `O(p^a)`.
- **Call:** `func Zero(p uint64, absolutePrecision int32) (Padic, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | p | `uint64` | none | the prime base | prime, up to 2^64 |
  | absolutePrecision | `int32` | powers of p | where the error starts | -2^30 to 2^30 |
- **Result:** `Padic`, a zero O(p^a) with that precision.
- **Errors:**
  - Cause: `p` is not prime, or the precision is out of range.
  - Type: `*padic.InvalidInputError` when an argument is outside a limit of the Inputs table (test it with `errors.Is(err, padic.ErrInvalidInput)`). `*padic.NoValueError` when the inputs are valid but no result exists or it does not fit (test it with `errors.Is(err, padic.ErrNoValue)`).
  - Fix: change the argument that the error names (the `Name` field, or the `Reason` field of `NoValueError`) so that it meets the limits above.
- **Example:**

```go
z, err := padic.Zero(5, 4)
if err != nil {
	panic(err)
}
fmt.Println(z.IsZero(), z.AbsolutePrecision())
```

```text
true 4
```

- **Method:** Store the zero with no digits.

### `Prime`

- **In plain words:** Reads the prime of a p-adic number.
- **Call:** `func (x Padic) Prime() uint64`
- **Inputs:** none. Call the method on a `Padic` value.
- **Result:** `uint64`, the prime p.
- **Errors:** none. This call returns no error.
- **Example:**

```go
x, err := padic.NewPadic(5, 2, 7, 3)
if err != nil {
	panic(err)
}
fmt.Println(x.Prime())
```

```text
5
```

- **Method:** Return the stored prime.

### `Padic.Valuation`

- **In plain words:** Reads the power of `p` that stands in front of the digits. For a zero it gives the power of the error term.
- **Call:** `func (x Padic) Valuation() int32`
- **Inputs:** none. Call the method on a `Padic` value.
- **Result:** `int32`, the power of p, in powers of p.
- **Errors:** none. This call returns no error.
- **Example:**

```go
x, err := padic.NewPadic(5, 2, 7, 3)
if err != nil {
	panic(err)
}
fmt.Println(x.Valuation())
```

```text
2
```

- **Method:** Return the stored valuation.

### `Unit`

- **In plain words:** Reads the digits of the number as one whole number, with no factor of `p`.
- **Call:** `func (x Padic) Unit() uint64`
- **Inputs:** none. Call the method on a `Padic` value.
- **Result:** `uint64`, the unit, or 0 for a zero.
- **Errors:** none. This call returns no error.
- **Example:**

```go
x, err := padic.NewPadic(5, 2, 7, 3)
if err != nil {
	panic(err)
}
fmt.Println(x.Unit())
```

```text
7
```

- **Method:** Return the stored unit.

### `Precision`

- **In plain words:** Tells you how many digits are known. It is 0 for a zero.
- **Call:** `func (x Padic) Precision() uint32`
- **Inputs:** none. Call the method on a `Padic` value.
- **Result:** `uint32`, a count of digits.
- **Errors:** none. This call returns no error.
- **Example:**

```go
x, err := padic.NewPadic(5, 2, 7, 3)
if err != nil {
	panic(err)
}
fmt.Println(x.Precision())
```

```text
3
```

- **Method:** Return the stored digit count.

### `AbsolutePrecision`

- **In plain words:** Tells you the power of `p` at which the number stops being known.
- **Call:** `func (x Padic) AbsolutePrecision() int32`
- **Inputs:** none. Call the method on a `Padic` value.
- **Result:** `int32`, the valuation plus the precision, in powers of p.
- **Errors:** none. This call returns no error.
- **Example:**

```go
x, err := padic.NewPadic(5, 2, 7, 3)
if err != nil {
	panic(err)
}
fmt.Println(x.AbsolutePrecision())
```

```text
5
```

- **Method:** Add the valuation and the digit count.

### `IsZero`

- **In plain words:** Tells you whether the number is a zero (only known to be small).
- **Call:** `func (x Padic) IsZero() bool`
- **Inputs:** none. Call the method on a `Padic` value.
- **Result:** `bool`.
- **Errors:** none. This call returns no error.
- **Example:**

```go
x, err := padic.NewPadic(5, 2, 7, 3)
if err != nil {
	panic(err)
}
fmt.Println(x.IsZero())
```

```text
false
```

- **Method:** Check whether the unit is 0.

## Errors

A function that can fail returns a result and an `error`. Check the error before you use the result. If the error is not `nil`, the result is not valid. The error texts match the Rust `Display` texts.

| Value or type | Meaning | How to test it |
|---|---|---|
| `padic.ErrInvalidInput` | An argument is outside its limits. | `errors.Is(err, padic.ErrInvalidInput)` |
| `*padic.InvalidInputError` | The same error, with the field `Name` (the argument) and `Reason`. | `errors.As(err, &detail)` with `var detail *padic.InvalidInputError` |
| `padic.ErrNoValue` | The inputs are valid, but the result does not exist or does not fit. | `errors.Is(err, padic.ErrNoValue)` |
| `*padic.NoValueError` | The same error, with the field `Reason`. | `errors.As(err, &detail)` with `var detail *padic.NoValueError` |

An overflow gives an error. It never gives a wrapped answer. The Quick start shows both tests.

## Number types

- **`Padic`:** a p-adic number. A nonzero value is `p^v * u + O(p^(v+r))`. `v` is the valuation, `u` the unit and `r` the precision in digits. A zero is `O(p^a)`. Its fields are private. Make a value with `NewPadic`, `Zero` or a conversion function, and pass a pointer to the functions. The Go zero value of `Padic` is not a valid number.
- **Prime `p`:** `uint64`. Some functions accept a prime only up to 2^20.
- **Valuations and powers:** `int32` or `uint32`, in powers of p. The limit is 2^30 in size.
- **Precision:** `uint32`, in base-p digits. The limit is p^r at most 2^62.
- **Whole numbers and fractions:** `*big.Int`. The value must fit 128 bits (signed). `PadicAbs` can return a value up to 128 bits (unsigned).
- **Polynomial coefficients:** `[]int64`, lowest power first, 1 to 33 values.
- **`Vertex`:** a corner point of a Newton polygon, with `Index` and `Valuation` (`uint32`).
- **`RootValuation`:** a root size, with `Numerator` (`int64`), `Denominator` (`uint64`) and `Count` (`uint32`).
- **`Version`:** the constant that holds the library version, `"0.1.2"`. It is the version of the Rust crate.
- **Output lists:** a function that fills a list takes a slice that you made, and returns the count it wrote. An output slice that is too short gives an error.

## Accuracy

All results are exact. The API has no floating-point results, so the largest error is zero. The tests compare each function with stored results of the Rust crate, field by field, and with identities such as sqrt(x)^2 = x. A result that does not match fails the test. The limits are p^r at most 2^62 and valuation at most 2^30 in size.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-padic/blob/main/CHANGELOG.md).

### Unreleased

- No change that a Go user can see after 0.1.1 yet.

### 0.1.1 (2026-12-08)

- The Go package has every function of the Rust crate `ricemath-padic` 0.1.1: valuations, conversions, arithmetic, digit expansions, Mahler expansions, Hensel lifting, roots, quadratic forms, logarithms, exponentials and the p-adic gamma function.
- The Go package is in this repository. It is in no module registry today. Build it from a checkout.

### 0.1.0 (2026-12-08)

- First release of the Rust crate `ricemath-padic`. The Go package was written after it and follows its functions.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-padic/issues).

## Technical notes

- The package is a port of the Rust crate. A release is the git tag `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise.
- The package uses only the standard library. The optional package `ricemath.com/padic/cgo` (package `padiccgo`) calls the Rust results through the C library. It needs cgo, a C compiler and the static library from `cargo build --release -p ricemath-padic-capi`. With `CGO_ENABLED=0` only its documentation is built.
- The tests replay stored rows of the Rust crate and compare exact fields. They also run each example of this page and compare the output with the text block after it (`go/readme_examples_test.go`).
- More detail: [docs/go.md](https://github.com/ricemath/ricemath-padic/blob/main/docs/go.md) and [go/INSTALL.md](https://github.com/ricemath/ricemath-padic/blob/main/go/INSTALL.md).
- Licence files: [LICENSE-MIT](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-MIT) and [LICENSE-APACHE](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-APACHE).

**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
