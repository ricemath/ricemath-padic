# ricemath-padic for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-padic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-padic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-padic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-padic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-padic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-padic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-padic/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-padic/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-padic/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-padic/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-padic/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-padic/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-padic/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-padic/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-padic/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-padic/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-padic/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-padic/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-padic/blob/main/blood/README.md)

The p-adic numbers are an exact kind of number: each one is a prime power times a unit, known to a stated number of digits.
This library does p-adic arithmetic, logarithms, roots, Hensel lifting, Newton polygons and quadratic forms.
Visual Basic (VB.NET) calls the .NET assembly `RiceMath.Padic`. That assembly calls a native library, so the results are the same as in every other language of this project.

This page is for VB.NET with .NET 10 or newer. VBA in Office is not covered here; for Excel read the page [Excel](https://github.com/ricemath/ricemath-padic/blob/main/docs/excel.md).

## Install

Install with `dotnet add package RiceMath.Padic`. If the registry does not have this version, build it from the source. Use these steps from a copy of this repository:

```sh
cargo build --release -p ricemath-padic-capi
export RICEMATH_PADIC_LIB=$PWD/target/release/libricemath_padic_capi.so
```

Then add a project reference to the C# project in your `.vbproj` file:

```xml
<ItemGroup>
  <ProjectReference Include="csharp/src/RiceMath.Padic.csproj" />
</ItemGroup>
```

`RICEMATH_PADIC_LIB` names the built C library. On macOS the file is `libricemath_padic_capi.dylib`. On Windows it is `ricemath_padic_capi.dll`.
When the library is not found, the error message names `RICEMATH_PADIC_LIB`.

## Quick start

Save this complete program as `Program.vb` in a console project that has the reference:

```vb
Imports System
Imports RiceMath.Padic

Module Program
    Sub Main()
        Console.WriteLine("valuation: " & Padic.Valuation(5UL, Int128.Parse("250")))
        Dim x As PadicValue = Padic.FromRational(5UL, Int128.One, Int128.Parse("3"), 4UI)
        Console.WriteLine("digits: [" & String.Join(", ", Padic.Digits(x, 62)) & "]")
        Dim r As Rational = Padic.ToRational(x)
        Console.WriteLine("fraction: " & r.Numerator.ToString() & "/" & r.Denominator.ToString())
        Try
            Padic.Valuation(5UL, Int128.Zero)
        Catch e As PadicException
            Console.WriteLine("error: " & e.Kind.ToString() & ": " & e.Reason)
        End Try
    End Sub
End Module
```

Output:

```text
valuation: 3
digits: [2, 3, 1, 3]
fraction: 1/3
error: NoValue: the valuation of 0 is infinite
```

## Errors

Every failed call throws one exception, `PadicException`. No status number is given back.
`Kind` is an enum `PadicErrorKind`: `InvalidInput`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`.
`Field` names the input that was rejected, and `Reason` tells why. The other properties are `Code`, `Set`, `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue`.
The bits in `Set` tell which optional values are present: 1 for `Expected`, 2 for `Found`, 4 for `Index`, 8 for `ExpectedValue` and 16 for `FoundValue`.
The process does not stop. Catch the exception with `Try` and `Catch e As PadicException` and go on, as the example above does.

## Results with a standard deviation

This library has no call that gives a measured number with a standard deviation or a note. Each result is exact, and `Prec` of a `PadicValue` tells how many digits are good.

## Number types

All inputs and results are dimensionless. `prec` is a count of base-p digits.
`PadicValue(P, Unit, Val, Prec)` is `p^val * unit + O(p^(val + prec))`. A zero has `Unit = Prec = 0`, and `Val` gives its absolute precision.
Signed 128-bit inputs and results use `System.Int128`. In Visual Basic make one with `Int128.Parse("250")` or `New Int128(high, low)`. `Rational` and `UnsignedRational` hold exact fractions.
A list input is an array, for example `New Long() {-2, 0, 1}`. A function that gives a list takes a `capacity`, the most entries it may give back.
The library has no 32-bit floating point form and no callback.
Calls are safe on several threads at once. Do not change an input array while a call reads it.

## Functions

Each function is a shared function of the class `RiceMath.Padic.Padic`.

| Function | Call in Visual Basic |
| --- | --- |
| `Valuation` | `Function Valuation(p As ULong, n As Int128) As UInteger` |
| `RationalValuation` | `Function RationalValuation(p As ULong, num As Int128, den As Int128) As Integer` |
| `FactorialValuation` | `Function FactorialValuation(p As ULong, n As ULong) As ULong` |
| `BinomialValuation` | `Function BinomialValuation(p As ULong, n As ULong, k As ULong) As ULong` |
| `PadicAbs` | `Function PadicAbs(p As ULong, num As Int128, den As Int128) As UnsignedRational` |
| `FromInteger` | `Function FromInteger(p As ULong, n As Int128, prec As UInteger) As PadicValue` |
| `FromRational` | `Function FromRational(p As ULong, num As Int128, den As Int128, prec As UInteger) As PadicValue` |
| `Teichmuller` | `Function Teichmuller(p As ULong, a As ULong, prec As UInteger) As PadicValue` |
| `FromDigits` | `Function FromDigits(p As ULong, val As Integer, digits As ULong()) As PadicValue` |
| `Add` | `Function Add(a As PadicValue, b As PadicValue) As PadicValue` |
| `Sub` | `Function Sub(a As PadicValue, b As PadicValue) As PadicValue` |
| `Neg` | `Function Neg(x As PadicValue) As PadicValue` |
| `Mul` | `Function Mul(a As PadicValue, b As PadicValue) As PadicValue` |
| `Div` | `Function Div(a As PadicValue, b As PadicValue) As PadicValue` |
| `Inverse` | `Function Inverse(x As PadicValue) As PadicValue` |
| `Pow` | `Function Pow(x As PadicValue, e As Long) As PadicValue` |
| `Digits` | `Function Digits(x As PadicValue, capacity As Integer) As ULong()` |
| `ToRational` | `Function ToRational(x As PadicValue) As Rational` |
| `MahlerCoefficients` | `Function MahlerCoefficients(values As PadicValue(), capacity As Integer) As PadicValue()` |
| `MahlerValues` | `Function MahlerValues(values As PadicValue(), capacity As Integer) As PadicValue()` |
| `MoritaGamma` | `Function MoritaGamma(x As PadicValue) As PadicValue` |
| `FactorialUnit` | `Function FactorialUnit(p As ULong, n As ULong, prec As UInteger) As PadicValue` |
| `FactorialPadic` | `Function FactorialPadic(p As ULong, n As ULong, prec As UInteger) As PadicValue` |
| `BinomialPadic` | `Function BinomialPadic(p As ULong, n As ULong, k As ULong, prec As UInteger) As PadicValue` |
| `RootsModP` | `Function RootsModP(p As ULong, coeffs As Long(), capacity As Integer) As ULong()` |
| `HenselLift` | `Function HenselLift(p As ULong, coeffs As Long(), a0 As ULong, prec As UInteger) As PadicValue` |
| `HenselLiftGeneral` | `Function HenselLiftGeneral(p As ULong, coeffs As Long(), a0 As ULong, k As UInteger, prec As UInteger) As PadicValue` |
| `SimpleRoots` | `Function SimpleRoots(p As ULong, coeffs As Long(), prec As UInteger, capacity As Integer) As PadicValue()` |
| `NewtonPolygon` | `Function NewtonPolygon(p As ULong, coeffs As Long(), capacity As Integer) As Vertex()` |
| `RootValuations` | `Function RootValuations(p As ULong, coeffs As Long(), capacity As Integer) As RootValuation()` |
| `RootsInZp` | `Function RootsInZp(p As ULong, coeffs As Long(), prec As UInteger, capacity As Integer) As PadicValue()` |
| `Sqrt` | `Function Sqrt(x As PadicValue) As PadicValue` |
| `IsSquare` | `Function IsSquare(x As PadicValue) As Boolean` |
| `HilbertSymbol` | `Function HilbertSymbol(a As PadicValue, b As PadicValue) As Integer` |
| `SquareClass` | `Function SquareClass(x As PadicValue) As Int128` |
| `FormDiscriminant` | `Function FormDiscriminant(diag As PadicValue()) As Int128` |
| `HasseInvariant` | `Function HasseInvariant(diag As PadicValue()) As Integer` |
| `IsIsotropic` | `Function IsIsotropic(diag As PadicValue()) As Boolean` |
| `Log` | `Function Log(x As PadicValue) As PadicValue` |
| `Exp` | `Function Exp(x As PadicValue) As PadicValue` |
| `PrincipalUnit` | `Function PrincipalUnit(x As PadicValue) As PadicValue` |
| `UnitPower` | `Function UnitPower(x As PadicValue, a As PadicValue) As PadicValue` |
| `PrincipalRoot` | `Function PrincipalRoot(x As PadicValue, n As ULong) As PadicValue` |
| `NthRootCount` | `Function NthRootCount(p As ULong, n As ULong) As ULong` |
| `IsNthPower` | `Function IsNthPower(x As PadicValue, n As ULong) As Boolean` |
| `NthRoot` | `Function NthRoot(x As PadicValue, n As ULong) As PadicValue` |
| `Zero` | `Function Zero(p As ULong, absolutePrecision As Integer) As PadicValue` |
| `Valuation` | `Function Valuation(p As ULong, n As Int128) As UInteger` |

### Valuation


**Call:** `Function Valuation(p As ULong, n As Int128) As UInteger`

**In plain words:** Tells you how many times your prime divides a whole number. Use it when you want to know how "p-heavy" a number is.

**Inputs:** `p`: a prime number, up to 2^64. `n`: a whole number, not zero (up to 128 bits).

**Result:** A count of factors, 0 or more.

**It fails when:** `p` is not prime, or `n` is 0 (a count would never end).

**Method:** Divide `n` by `p` again and again and count the divisions.

### RationalValuation


**Call:** `Function RationalValuation(p As ULong, num As Int128, den As Int128) As Integer`

**In plain words:** Tells you how many times your prime divides a fraction. A negative answer means the prime divides the bottom part more often.

**Inputs:** `p`: a prime. `num` and `den`: whole numbers, the top and the bottom of the fraction. Neither may be 0.

**Result:** A whole number, positive, zero or negative.

**It fails when:** `p` is not prime, `den` is 0, or `num` is 0.

**Method:** Count the factors of `p` in `num` and subtract the count for `den`.

### FactorialValuation


**Call:** `Function FactorialValuation(p As ULong, n As ULong) As ULong`

**In plain words:** Tells you how many times your prime divides `n!` (1 x 2 x ... x n). You get the answer without building the huge product.

**Inputs:** `p`: a prime. `n`: a whole number from 0 up to 2^64 - 1.

**Result:** A count of factors, 0 or more.

**It fails when:** `p` is not prime.

**Method:** Add `n/p`, `n/p^2`, `n/p^3` and so on, each rounded down (Legendre's formula).

### BinomialValuation


**Call:** `Function BinomialValuation(p As ULong, n As ULong, k As ULong) As ULong`

**In plain words:** Tells you how many times your prime divides "n choose k", the number of ways to pick `k` items from `n`.

**Inputs:** `p`: a prime. `n` and `k`: whole numbers with `k` not larger than `n`.

**Result:** A count of factors, 0 or more.

**It fails when:** `p` is not prime, or `k` is larger than `n`.

**Method:** Take the count for `n!` and subtract the counts for `k!` and `(n-k)!`.

### PadicAbs


**Call:** `Function PadicAbs(p As ULong, num As Int128, den As Int128) As UnsignedRational`

**In plain words:** Tells you how "big" a fraction is when you look at it through your prime. A number with many factors of `p` counts as small.

**Inputs:** `p`: a prime. `num` and `den`: whole numbers, the top and bottom of the fraction. `den` may not be 0.

**Result:** An exact fraction `(top, bottom)`. Zero gives `(0, 1)`.

**It fails when:** `p` is not prime, `den` is 0, or the answer does not fit in 128 bits.

**Method:** Find the valuation `v` and return `p` to the power `-v` as a fraction.

### FromInteger


**Call:** `Function FromInteger(p As ULong, n As Int128, prec As UInteger) As PadicValue`

**In plain words:** Turns a whole number into a p-adic number. Use it to enter your data.

**Inputs:** `p`: a prime. `n`: a whole number (128 bits). `prec`: how many base-`p` digits to keep, at least 1, and `p^prec` at most 2^62.

**Result:** A p-adic number. The number 0 gives a zero with the stated precision.

**It fails when:** `p` is not prime, `prec` is 0, or `p^prec` is more than 2^62.

**Method:** Reduce `n` modulo `p^prec` and store the digits.

### FromRational


**Call:** `Function FromRational(p As ULong, num As Int128, den As Int128, prec As UInteger) As PadicValue`

**In plain words:** Turns a fraction into a p-adic number. Use it when your data is a fraction such as 3/7.

**Inputs:** `p`: a prime. `num` and `den`: whole numbers, the top and bottom. `den` may not be 0. `prec`: digits to keep, at least 1, `p^prec` at most 2^62.

**Result:** A p-adic number.

**It fails when:** `p` is not prime, `den` is 0, `prec` is 0, or `p^prec` is more than 2^62.

**Method:** Divide `num` by `den` using exact modular arithmetic.

### Teichmuller


**Call:** `Function Teichmuller(p As ULong, a As ULong, prec As UInteger) As PadicValue`

**In plain words:** Gives the "cleanest" p-adic number that has the same last digit as `a`. Use it when you need a root of 1 that matches a residue.

**Inputs:** `p`: a prime. `a`: a whole number from 0 to `p - 1`. `prec`: digits to keep, at least 1, `p^prec` at most 2^62.

**Result:** A p-adic number. Input 0 gives a zero.

**It fails when:** `p` is not prime, `a` is `p` or more, `prec` is 0, or `p^prec` is more than 2^62.

**Method:** Raise `a` to the power `p` again and again until the digits stop changing.

### FromDigits


**Call:** `Function FromDigits(p As ULong, val As Integer, digits As ULong()) As PadicValue`

**In plain words:** Builds a p-adic number from its digits, lowest digit first.

**Inputs:** `p`: a prime. `val`: the power of `p` of the first digit, from -2^30 to 2^30. `digits`: a list of 1 or more digits, each below `p`, with `p^length` at most 2^62.

**Result:** A p-adic number.

**It fails when:** `p` is not prime, `val` is out of range, `digits` is empty, a digit is `p` or more, or there are too many digits. It also fails when the final power is out of range.

**Method:** Sum `digit[i] x p^i`, multiply by `p^val` and store the result in normal form.

### Add


**Call:** `Function Add(a As PadicValue, b As PadicValue) As PadicValue`

**In plain words:** Adds two p-adic numbers. The answer is only as exact as the less exact input.

**Inputs:** `a` and `b`: p-adic numbers with the same prime.

**Result:** The sum. It keeps the smaller absolute precision.

**It fails when:** The primes differ, or the result power is out of range (beyond 2^30).

**Method:** Add the aligned digits and cut to the smaller precision.

### Sub


**Call:** `Function Sub(a As PadicValue, b As PadicValue) As PadicValue`

**In plain words:** Subtracts one p-adic number from another. A zero answer means only that the two agree to their precision.

**Inputs:** `a` and `b`: p-adic numbers with the same prime.

**Result:** The difference. It keeps the smaller absolute precision.

**It fails when:** The primes differ, or the result power is out of range.

**Method:** Add `a` and the negation of `b`.

### Neg


**Call:** `Function Neg(x As PadicValue) As PadicValue`

**In plain words:** Flips the sign of a p-adic number.

**Inputs:** `x`: a p-adic number.

**Result:** The negative of `x`, with the same precision.

**It fails when:** It never fails.

**Method:** Subtract the unit from `p^precision` and keep the valuation.

### Mul


**Call:** `Function Mul(a As PadicValue, b As PadicValue) As PadicValue`

**In plain words:** Multiplies two p-adic numbers.

**Inputs:** `a` and `b`: p-adic numbers with the same prime.

**Result:** The product. It keeps the smaller relative precision (number of good digits).

**It fails when:** The primes differ, or the result power is out of range.

**Method:** Multiply the units, add the valuations and cut to the smaller precision.

### Div


**Call:** `Function Div(a As PadicValue, b As PadicValue) As PadicValue`

**In plain words:** Divides one p-adic number by another.

**Inputs:** `a` and `b`: p-adic numbers with the same prime. `b` may not be a zero.

**Result:** The quotient. It keeps the smaller relative precision.

**It fails when:** The primes differ, `b` is a zero, or the result power is out of range.

**Method:** Multiply `a` by the inverse of the unit of `b`.

### Inverse


**Call:** `Function Inverse(x As PadicValue) As PadicValue`

**In plain words:** Gives `1 / x`. Use it when you need to divide by `x` later.

**Inputs:** `x`: a p-adic number that is not zero.

**Result:** The inverse, with the same relative precision.

**It fails when:** `x` is a zero.

**Method:** Invert the unit modulo `p^precision` and negate the valuation.

### Pow


**Call:** `Function Pow(x As PadicValue, e As Long) As PadicValue`

**In plain words:** Raises a p-adic number to a whole power. A negative power divides.

**Inputs:** `x`: a p-adic number. `e`: a whole number (64 bits), positive, zero or negative.

**Result:** `x` to the power `e`, with the same relative precision.

**It fails when:** `x` is a zero and `e` is 0 or less, or the result power is out of range.

**Method:** Repeated squaring modulo `p^precision`.

### Digits


**Call:** `Function Digits(x As PadicValue, capacity As Integer) As ULong()`

**In plain words:** Writes the digits of a p-adic number into your list, lowest digit first.

**Inputs:** `x`: a p-adic number. `out`: a list with room for at least `x.precision()` digits (at most 62).

**Result:** The count of digits written. A zero writes none.

**It fails when:** `out` is too short.

**Method:** Read the unit in base `p`.

### ToRational


**Call:** `Function ToRational(x As PadicValue) As Rational`

**In plain words:** Finds the small fraction that a p-adic number stands for. Use it to get a readable answer back.

**Inputs:** `x`: a p-adic number with enough digits to hold the fraction.

**Result:** A pair `(top, bottom)` with the bottom above 0.

**It fails when:** No small enough fraction fits the digits, or the numbers do not fit 128 bits.

**Method:** Rational reconstruction: find the fraction whose parts are at most the square root of half the modulus.

### MahlerCoefficients


**Call:** `Function MahlerCoefficients(values As PadicValue(), capacity As Integer) As PadicValue()`

**In plain words:** Turns a list of sample values `f(0), f(1), ...` into the Mahler coefficients, which describe a function on whole numbers.

**Inputs:** `values`: 1 to 64 p-adic numbers with one prime. `out`: a list at least as long.

**Result:** The count written (same as the input length).

**It fails when:** `values` is empty, longer than 64, or mixes primes; `out` is too short; or a step overflows the power range.

**Method:** Take repeated forward differences.

### MahlerValues


**Call:** `Function MahlerValues(values As PadicValue(), capacity As Integer) As PadicValue()`

**In plain words:** Does the reverse of `mahler_coefficients`: it turns the coefficients back into the sample values.

**Inputs:** `coeffs`: 1 to 64 p-adic numbers with one prime. `out`: a list at least as long.

**Result:** The count written.

**It fails when:** `coeffs` is empty, longer than 64, or mixes primes; `out` is too short; or a step overflows.

**Method:** Sum with binomial weights, in place.

### MoritaGamma


**Call:** `Function MoritaGamma(x As PadicValue) As PadicValue`

**In plain words:** Gives Morita's p-adic gamma function, a smooth stand-in for the factorial on p-adic numbers. It is not the usual gamma function.

**Inputs:** `x`: a p-adic number with a prime up to 2^20, a valuation of 0 or more, and an absolute precision of at least 1.

**Result:** A unit (valuation 0). Its precision is capped near 2^20 residues.

**It fails when:** The prime is above 2^20, the valuation is negative, or the absolute precision is below 1.

**Method:** Multiply the integers below `n` that `p` does not divide, with a sign, and extend by continuity.

### FactorialUnit


**Call:** `Function FactorialUnit(p As ULong, n As ULong, prec As UInteger) As PadicValue`

**In plain words:** Gives `n!` with all factors of `p` removed. Use it when only the part that `p` does not divide matters.

**Inputs:** `p`: a prime up to 2^20. `n`: a whole number up to 2^64 - 1. `prec`: digits, at least 1, with `p^prec` at most 2^20.

**Result:** A p-adic number with valuation 0 and precision `prec`.

**It fails when:** `p` is not prime or is above 2^20, or `prec` is out of range.

**Method:** Multiply complete blocks of residues modulo `p^prec` and recurse on `n/p`.

### FactorialPadic


**Call:** `Function FactorialPadic(p As ULong, n As ULong, prec As UInteger) As PadicValue`

**In plain words:** Gives `n!` as a p-adic number, with both the power of `p` and the digits.

**Inputs:** `p`: a prime up to 2^20. `n`: a whole number. `prec`: digits, at least 1, with `p^prec` at most 2^20.

**Result:** A p-adic number with precision `prec`.

**It fails when:** `p` or `prec` is out of range, or the power of `p` in `n!` is above 2^30.

**Method:** Use Legendre's formula for the power and `factorial_unit` for the digits.

### BinomialPadic


**Call:** `Function BinomialPadic(p As ULong, n As ULong, k As ULong, prec As UInteger) As PadicValue`

**In plain words:** Gives "n choose k" as a p-adic number.

**Inputs:** `p`: a prime up to 2^20. `n` and `k`: whole numbers with `k` not above `n`. `prec`: digits, at least 1, with `p^prec` at most 2^20.

**Result:** A p-adic number with precision `prec`.

**It fails when:** `p` or `prec` is out of range, `k` is above `n`, or the power of `p` is above 2^30.

**Method:** Divide the factorial units and use the binomial valuation.

### RootsModP


**Call:** `Function RootsModP(p As ULong, coeffs As Long(), capacity As Integer) As ULong()`

**In plain words:** Finds every whole number from 0 to `p - 1` that makes the polynomial divisible by `p`. These are the starting points for exact roots.

**Inputs:** `p`: a prime up to 2^20. `coeffs`: 1 to 33 whole numbers (64 bits). `out`: room for at least `coeffs.len() - 1` roots.

**Result:** The count of roots, listed once each in rising order.

**It fails when:** `p` is out of range, `coeffs` is empty or too long, `out` is too short, or every coefficient is divisible by `p`.

**Method:** Test every residue.

### HenselLift


**Call:** `Function HenselLift(p As ULong, coeffs As Long(), a0 As ULong, prec As UInteger) As PadicValue`

**In plain words:** Improves one known root modulo `p` to many digits. Use it when the root is simple (the polynomial is not flat there).

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers. `a0`: the known root, below `p`. `prec`: digits, at least 1, `p^prec` at most 2^62.

**Result:** A p-adic number with absolute precision `prec`.

**It fails when:** `p` is not prime, `coeffs` has a bad length, `a0` is `p` or more, `prec` is out of range, or `a0` is not a simple root.

**Method:** Newton's method modulo `p^prec`.

### HenselLiftGeneral


**Call:** `Function HenselLiftGeneral(p As ULong, coeffs As Long(), a0 As ULong, k As UInteger, prec As UInteger) As PadicValue`

**In plain words:** Improves a root even when the polynomial is flat at the starting point, if the start is close enough.

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers. `a0`: a start below `p^k`. `k`: the digits of `a0`, with `p^k` at most 2^62. `prec`: digits, at least 1.

**Result:** A p-adic number with absolute precision `prec`.

**It fails when:** An input is out of range, the derivative is 0, the start is not close enough to a root, or the work modulus is above 2^62.

**Method:** Newton's method after dividing out the power of `p` of the derivative.

### SimpleRoots


**Call:** `Function SimpleRoots(p As ULong, coeffs As Long(), prec As UInteger, capacity As Integer) As PadicValue()`

**In plain words:** Finds every simple root in the p-adic whole numbers, with many digits.

**Inputs:** `p`: a prime up to 2^20. `coeffs`: 1 to 33 whole numbers. `prec`: digits, at least 1, `p^prec` at most 2^62. `out`: room for `coeffs.len() - 1` roots.

**Result:** The count of roots, in order modulo `p`. Double roots are skipped.

**It fails when:** An input is out of range, or every coefficient is divisible by `p`.

**Method:** Find roots modulo `p` and lift each with Newton's method.

### NewtonPolygon


**Call:** `Function NewtonPolygon(p As ULong, coeffs As Long(), capacity As Integer) As Vertex()`

**In plain words:** Draws the "Newton polygon" of a polynomial: a lower outline that shows how big the roots are.

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers, not all 0. `out`: room for `coeffs.len()` corner points.

**Result:** The count of corner points written. Each is a pair (index, valuation).

**It fails when:** `p` is not prime, `coeffs` is empty, too long or all zero, or `out` is too short.

**Method:** Take the lower convex hull of the points (index, valuation of the coefficient).

### RootValuations


**Call:** `Function RootValuations(p As ULong, coeffs As Long(), capacity As Integer) As RootValuation()`

**In plain words:** Tells you the sizes of the roots of a polynomial without finding them.

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers, not all 0. `out`: room for `coeffs.len()` triples.

**Result:** The count of triples (top, bottom, count): a size as a fraction and how many roots have it.

**It fails when:** `p` is not prime, `coeffs` is empty, too long or all zero, or `out` is too short.

**Method:** Read the slopes of the Newton polygon.

### RootsInZp


**Call:** `Function RootsInZp(p As ULong, coeffs As Long(), prec As UInteger, capacity As Integer) As PadicValue()`

**In plain words:** Finds every root in the p-adic whole numbers, even double roots.

**Inputs:** `p`: a prime up to 2^20. `coeffs`: 1 to 33 whole numbers, degree at most 32. `prec`: digits, at least 1. `out`: room for the degree many roots.

**Result:** The count of roots found.

**It fails when:** An input is out of range, every coefficient is divisible by `p`, a repeated root cannot be resolved, or the work modulus is above 2^62.

**Method:** Search digit by digit and lift each branch.

### Sqrt


**Call:** `Function Sqrt(x As PadicValue) As PadicValue`

**In plain words:** Finds a square root of a p-adic number, if one exists.

**Inputs:** `x`: a p-adic number. For prime 2, it needs at least 3 good digits.

**Result:** A root. For odd primes it keeps the precision. For prime 2 it loses one digit.

**It fails when:** `x` has an odd valuation, its unit is not a square, or (prime 2) it has fewer than 3 good digits.

**Method:** Newton's method on the unit, then halve the valuation.

### IsSquare


**Call:** `Function IsSquare(x As PadicValue) As Boolean`

**In plain words:** Tells you whether a p-adic number has a square root. Use it when you do not need the root itself.

**Inputs:** `x`: a p-adic number. For prime 2, it needs at least 3 good digits.

**Result:** `true` or `false`. A zero gives `true`.

**It fails when:** Prime 2 with an even valuation and fewer than 3 good digits.

**Method:** Check that the valuation is even and the unit is a square.

### HilbertSymbol


**Call:** `Function HilbertSymbol(a As PadicValue, b As PadicValue) As Integer`

**In plain words:** Gives the Hilbert symbol of two numbers: `1` if `a x^2 + b y^2 = 1` can be solved, `-1` if not.

**Inputs:** `a` and `b`: nonzero p-adic numbers with the same prime. For prime 2, each needs at least 3 good digits.

**Result:** `1` or `-1`.

**It fails when:** The primes differ, a number is zero, or prime 2 has too few digits.

**Method:** Use the standard formula with Legendre symbols.

### SquareClass


**Call:** `Function SquareClass(x As PadicValue) As Int128`

**In plain words:** Sorts a number into its "square class": two numbers share a class when one is the other times a square.

**Inputs:** `x`: a nonzero p-adic number. For prime 2, it needs at least 3 good digits.

**Result:** A small whole number that stands for the class.

**It fails when:** `x` is a zero, or prime 2 has too few digits.

**Method:** Look at the valuation and the unit modulo 8 (prime 2) or the residue (odd prime).

### FormDiscriminant


**Call:** `Function FormDiscriminant(diag As PadicValue()) As Int128`

**In plain words:** Gives the square class of the product of the numbers on the diagonal of a quadratic form.

**Inputs:** `diag`: 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits.

**Result:** A small whole number (the class).

**It fails when:** `diag` is empty, too long or mixes primes; an entry is zero or has too few digits; or the product is out of range.

**Method:** Multiply the entries and take the square class.

### HasseInvariant


**Call:** `Function HasseInvariant(diag As PadicValue()) As Integer`

**In plain words:** Gives a sign that, with the discriminant, tells quadratic forms apart.

**Inputs:** `diag`: 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits.

**Result:** `1` or `-1`.

**It fails when:** `diag` is empty, too long or mixes primes, or an entry is zero or has too few digits.

**Method:** Multiply the Hilbert symbols of all pairs of entries.

### IsIsotropic


**Call:** `Function IsIsotropic(diag As PadicValue()) As Boolean`

**In plain words:** Tells you whether a quadratic form can be zero for some input that is not all zeros.

**Inputs:** `diag`: 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits.

**Result:** `true` or `false`.

**It fails when:** `diag` is empty, too long or mixes primes, an entry is zero or has too few digits, or the determinant is out of range.

**Method:** Use the size of the form, the discriminant and the Hasse invariant.

### Log


**Call:** `Function Log(x As PadicValue) As PadicValue`

**In plain words:** Gives the p-adic logarithm of a number. Use it to turn products into sums.

**Inputs:** `x`: a p-adic number that is not zero.

**Result:** A p-adic number known to the relative precision of `x`.

**It fails when:** `x` is a zero.

**Method:** Use the series on the unit part. The factors `p` and `-1` give 0.

### Exp


**Call:** `Function Exp(x As PadicValue) As PadicValue`

**In plain words:** Gives the p-adic exponential of a number that is small enough to converge.

**Inputs:** `x`: a p-adic number with valuation at least 1 (at least 2 for prime 2). A zero needs the same bound.

**Result:** A unit. Its precision is the smaller of the input precision and the most that fits in 2^62.

**It fails when:** `x` is outside the range where the series converges.

**Method:** Sum the series `x^k / k!`.

### PrincipalUnit


**Call:** `Function PrincipalUnit(x As PadicValue) As PadicValue`

**In plain words:** Strips the power of `p` and the root-of-1 factor from a number, and leaves the part that is close to 1.

**Inputs:** `x`: a p-adic number that is not zero.

**Result:** A number that is 1 modulo `p` (modulo 4 for prime 2).

**It fails when:** `x` is a zero.

**Method:** Divide by the Teichmuller factor of the unit.

### UnitPower


**Call:** `Function UnitPower(x As PadicValue, a As PadicValue) As PadicValue`

**In plain words:** Raises a number that is close to 1 to a p-adic power, not just a whole power.

**Inputs:** `x`: a unit that is 1 modulo `p` (modulo 4 for prime 2). `a`: a p-adic number with the same prime and valuation 0 or more.

**Result:** A p-adic number.

**It fails when:** `x` is not close to 1, `a` has a negative valuation, or the primes differ.

**Method:** Raise `x` to a whole power that agrees with `a` to the needed digits.

### PrincipalRoot


**Call:** `Function PrincipalRoot(x As PadicValue, n As ULong) As PadicValue`

**In plain words:** Finds the n-th root of a number that is close to 1.

**Inputs:** `x`: a unit that is 1 modulo `p` (modulo 4 for prime 2). `n`: a whole number from 1 up, not divisible by `p`.

**Result:** The one root that is also close to 1.

**It fails when:** `x` is a zero or not close to 1, or `n` is 0 or divisible by `p`.

**Method:** Raise `x` to the inverse of `n` modulo `p^precision`.

### NthRootCount


**Call:** `Function NthRootCount(p As ULong, n As ULong) As ULong`

**In plain words:** Counts how many n-th roots of 1 exist in the p-adic numbers.

**Inputs:** `p`: a prime up to 2^20. `n`: a whole number from 1 up, not divisible by `p`.

**Result:** A count. It is the greatest common divisor of `n` and `p - 1` (1 for prime 2).

**It fails when:** `p` is not prime or is above 2^20, or `n` is 0 or divisible by `p`.

**Method:** Compute the greatest common divisor.

### IsNthPower


**Call:** `Function IsNthPower(x As PadicValue, n As ULong) As Boolean`

**In plain words:** Tells you whether a number is an n-th power.

**Inputs:** `x`: a p-adic number that is not zero. The prime is at most 2^20. `n`: a whole number from 1 up, not divisible by the prime.

**Result:** `true` or `false`.

**It fails when:** `x` is a zero, the prime is above 2^20, or `n` is 0 or divisible by the prime.

**Method:** Check that `n` divides the valuation and that the residue is an n-th power.

### NthRoot


**Call:** `Function NthRoot(x As PadicValue, n As ULong) As PadicValue`

**In plain words:** Finds an n-th root of a number, when one exists.

**Inputs:** `x`: a p-adic number that is not zero, with a valuation that `n` divides. The prime is at most 2^20. `n`: a whole number from 1 up, not divisible by the prime.

**Result:** A root with the relative precision of `x`.

**It fails when:** `x` is a zero or not an n-th power, the prime is above 2^20, or `n` is 0 or divisible by the prime.

**Method:** Take the root of the residue, then lift it with Newton's method.

### Zero


**Call:** `Function Zero(p As ULong, absolutePrecision As Integer) As PadicValue`

**In plain words:** Builds a zero that is known only up to a power of `p`, written `O(p^a)`.

**Inputs:** `p`: a prime. `absolute_precision`: a whole number from -2^30 to 2^30.

**Result:** A zero with that precision.

**It fails when:** `p` is not prime, or the precision is out of range.

**Method:** Store the zero with no digits.

### Valuation


**Call:** `Function Valuation(p As ULong, n As Int128) As UInteger`

**In plain words:** Reads the power of `p` that stands in front of the digits. For a zero it gives the power of the error term.

**Inputs:** None (called on a value).

**Result:** A whole number.

**It fails when:** It never fails.

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
