# ricemath-padic for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-padic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-padic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-padic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-padic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-padic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-padic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-padic/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-padic/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-padic/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-padic/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-padic/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-padic/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-padic/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-padic/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#vb)

The p-adic numbers are an exact kind of number: each one is a prime power times a unit, known to a stated number of digits.
This library does p-adic arithmetic, logarithms, roots, Hensel lifting, Newton polygons and quadratic forms.
For C# and .NET it is the assembly `RiceMath.Padic`. It calls a native library, so results are the same as in every other language of this project.

## Install

The assembly targets `net10.0` and uses no other package. It needs the native library file
`libricemath_padic_capi.so` (Linux), `libricemath_padic_capi.dylib` (macOS) or `ricemath_padic_capi.dll` (Windows).
The assembly looks for that file in this order:

1. The file named by the environment variable `RICEMATH_PADIC_LIB`.
2. The `runtimes/<platform>/native` folder of the package, or the folder of the assembly.
3. The system search path.

When none works, the error message names `RICEMATH_PADIC_LIB` and the file name it expected.
### Build from the source

The package is not on NuGet yet. Use these steps today, from a copy of this repository:

```sh
cargo build --release -p ricemath-padic-capi
dotnet build csharp/src/RiceMath.Padic.csproj
dotnet add <your project>.csproj reference csharp/src/RiceMath.Padic.csproj
export RICEMATH_PADIC_LIB=$PWD/target/release/libricemath_padic_capi.so
```

On macOS, the file is `libricemath_padic_capi.dylib`. On Windows, it is `ricemath_padic_capi.dll`.

### From NuGet (later)

When the package is on NuGet, this command installs it:

```text
dotnet add package RiceMath.Padic
```

The package holds the native library in `runtimes/<rid>/native/` for these platforms:

| Platform | Folder |
| --- | --- |
| Linux x64 | `runtimes/linux-x64/native/` |
| Linux arm64 | `runtimes/linux-arm64/native/` |
| macOS x64 | `runtimes/osx-x64/native/` |
| macOS arm64 | `runtimes/osx-arm64/native/` |
| Windows x64 | `runtimes/win-x64/native/` |

Windows arm64 (`win-arm64`) is not built, so the package has no native library for it. On that platform, set `RICEMATH_PADIC_LIB`.
Without the package, use a project reference or a reference to `RiceMath.Padic.dll`.

## Quick start

Save this complete program as `Program.cs` in a console project that references the assembly:

```csharp
using System;
using RiceMath.Padic;

Console.WriteLine("valuation: " + Padic.Valuation(5, 250));
PadicValue x = Padic.FromRational(5, 1, 3, 4);
Console.WriteLine("digits: [" + string.Join(", ", Padic.Digits(x, 62)) + "]");
Console.WriteLine("fraction: " + Padic.ToRational(x));
```

Output:

```text
valuation: 3
digits: [2, 3, 1, 3]
fraction: Rational { Numerator = 1, Denominator = 3 }
```

### F#

```fsharp
open System
open RiceMath.Padic

printfn "valuation: %d" (Padic.Valuation(5UL, Int128.Parse "250"))
```

Output: `valuation: 3`

### Visual Basic

```vb
Imports System
Imports RiceMath.Padic

Module Program
    Sub Main()
        Console.WriteLine("valuation: " & Padic.Valuation(5UL, Int128.Parse("250")))
    End Sub
End Module
```

Output: `valuation: 3`

## Errors

Every failed call throws one exception, `PadicException`. No status number is given back.
`Kind` is an enum `PadicErrorKind`: `InvalidInput`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`.
The other properties are `Code`, `Set`, `Expected`, `Found`, `Index`, `ExpectedValue`, `FoundValue`, `Field` and `Reason`.
The bits in `Set` tell which optional values are present: 1 for `Expected`, 2 for `Found`, 4 for `Index`, 8 for `ExpectedValue` and 16 for `FoundValue`.
The process does not stop; catch the exception and go on.

```csharp
try
{
    Padic.Valuation(5, 0);
}
catch (PadicException error)
{
    Console.WriteLine(error.Kind + ": " + error.Reason);
}
```

Output:

```text
NoValue: the valuation of 0 is infinite
```

## Number types

All inputs and results are dimensionless. `prec` is a count of base-p digits.
`PadicValue(P, Unit, Val, Prec)` is `p^val * unit + O(p^(val + prec))`.
A zero has `Unit = Prec = 0`, and `Val` gives its absolute precision.
Signed 128-bit inputs and results use `System.Int128`. `Rational` and `UnsignedRational` hold exact fractions.
A slice is a `ReadOnlySpan<long>`, `ReadOnlySpan<ulong>` or `ReadOnlySpan<PadicValue>`; an array also works.
A function that gives a list takes a `capacity`, the most entries it may give back. The result holds only the entries written.
For polynomial roots allow at least the degree, for Newton polygons allow the coefficient count, and for Mahler operations allow the input count. `Digits` needs at most 62.
Polynomial coefficients run from the constant term upwards.
The library has no 32-bit floating point form and no callback, so there is no `float` overload and no delegate.
Calls are safe on several threads at once. Do not change an input array while a call reads it.

## Functions

Each method is a static method of `RiceMath.Padic.Padic`.

### Valuation


**Call:** `uint Valuation(ulong p, Int128 n)`

**In plain words:** Tells you how many times your prime divides a whole number. Use it when you want to know how "p-heavy" a number is.

**Inputs:** `p`: a prime number, up to 2^64. `n`: a whole number, not zero (up to 128 bits).

**Result:** A count of factors, 0 or more.

**It fails when:** `p` is not prime, or `n` is 0 (a count would never end).

**Method:** Divide `n` by `p` again and again and count the divisions.

### RationalValuation


**Call:** `int RationalValuation(ulong p, Int128 num, Int128 den)`

**In plain words:** Tells you how many times your prime divides a fraction. A negative answer means the prime divides the bottom part more often.

**Inputs:** `p`: a prime. `num` and `den`: whole numbers, the top and the bottom of the fraction. Neither may be 0.

**Result:** A whole number, positive, zero or negative.

**It fails when:** `p` is not prime, `den` is 0, or `num` is 0.

**Method:** Count the factors of `p` in `num` and subtract the count for `den`.

### FactorialValuation


**Call:** `ulong FactorialValuation(ulong p, ulong n)`

**In plain words:** Tells you how many times your prime divides `n!` (1 x 2 x ... x n). You get the answer without building the huge product.

**Inputs:** `p`: a prime. `n`: a whole number from 0 up to 2^64 - 1.

**Result:** A count of factors, 0 or more.

**It fails when:** `p` is not prime.

**Method:** Add `n/p`, `n/p^2`, `n/p^3` and so on, each rounded down (Legendre's formula).

### BinomialValuation


**Call:** `ulong BinomialValuation(ulong p, ulong n, ulong k)`

**In plain words:** Tells you how many times your prime divides "n choose k", the number of ways to pick `k` items from `n`.

**Inputs:** `p`: a prime. `n` and `k`: whole numbers with `k` not larger than `n`.

**Result:** A count of factors, 0 or more.

**It fails when:** `p` is not prime, or `k` is larger than `n`.

**Method:** Take the count for `n!` and subtract the counts for `k!` and `(n-k)!`.

### PadicAbs


**Call:** `UnsignedRational PadicAbs(ulong p, Int128 num, Int128 den)`

**In plain words:** Tells you how "big" a fraction is when you look at it through your prime. A number with many factors of `p` counts as small.

**Inputs:** `p`: a prime. `num` and `den`: whole numbers, the top and bottom of the fraction. `den` may not be 0.

**Result:** An exact fraction `(top, bottom)`. Zero gives `(0, 1)`.

**It fails when:** `p` is not prime, `den` is 0, or the answer does not fit in 128 bits.

**Method:** Find the valuation `v` and return `p` to the power `-v` as a fraction.

### FromInteger


**Call:** `PadicValue FromInteger(ulong p, Int128 n, uint prec)`

**In plain words:** Turns a whole number into a p-adic number. Use it to enter your data.

**Inputs:** `p`: a prime. `n`: a whole number (128 bits). `prec`: how many base-`p` digits to keep, at least 1, and `p^prec` at most 2^62.

**Result:** A p-adic number. The number 0 gives a zero with the stated precision.

**It fails when:** `p` is not prime, `prec` is 0, or `p^prec` is more than 2^62.

**Method:** Reduce `n` modulo `p^prec` and store the digits.

### FromRational


**Call:** `PadicValue FromRational(ulong p, Int128 num, Int128 den, uint prec)`

**In plain words:** Turns a fraction into a p-adic number. Use it when your data is a fraction such as 3/7.

**Inputs:** `p`: a prime. `num` and `den`: whole numbers, the top and bottom. `den` may not be 0. `prec`: digits to keep, at least 1, `p^prec` at most 2^62.

**Result:** A p-adic number.

**It fails when:** `p` is not prime, `den` is 0, `prec` is 0, or `p^prec` is more than 2^62.

**Method:** Divide `num` by `den` using exact modular arithmetic.

### Teichmuller


**Call:** `PadicValue Teichmuller(ulong p, ulong a, uint prec)`

**In plain words:** Gives the "cleanest" p-adic number that has the same last digit as `a`. Use it when you need a root of 1 that matches a residue.

**Inputs:** `p`: a prime. `a`: a whole number from 0 to `p - 1`. `prec`: digits to keep, at least 1, `p^prec` at most 2^62.

**Result:** A p-adic number. Input 0 gives a zero.

**It fails when:** `p` is not prime, `a` is `p` or more, `prec` is 0, or `p^prec` is more than 2^62.

**Method:** Raise `a` to the power `p` again and again until the digits stop changing.

### FromDigits


**Call:** `PadicValue FromDigits(ulong p, int val, ReadOnlySpan<ulong> digits)`

**In plain words:** Builds a p-adic number from its digits, lowest digit first.

**Inputs:** `p`: a prime. `val`: the power of `p` of the first digit, from -2^30 to 2^30. `digits`: a list of 1 or more digits, each below `p`, with `p^length` at most 2^62.

**Result:** A p-adic number.

**It fails when:** `p` is not prime, `val` is out of range, `digits` is empty, a digit is `p` or more, or there are too many digits. It also fails when the final power is out of range.

**Method:** Sum `digit[i] x p^i`, multiply by `p^val` and store the result in normal form.

### Add


**Call:** `PadicValue Add(PadicValue a, PadicValue b)`

**In plain words:** Adds two p-adic numbers. The answer is only as exact as the less exact input.

**Inputs:** `a` and `b`: p-adic numbers with the same prime.

**Result:** The sum. It keeps the smaller absolute precision.

**It fails when:** The primes differ, or the result power is out of range (beyond 2^30).

**Method:** Add the aligned digits and cut to the smaller precision.

### Sub


**Call:** `PadicValue Sub(PadicValue a, PadicValue b)`

**In plain words:** Subtracts one p-adic number from another. A zero answer means only that the two agree to their precision.

**Inputs:** `a` and `b`: p-adic numbers with the same prime.

**Result:** The difference. It keeps the smaller absolute precision.

**It fails when:** The primes differ, or the result power is out of range.

**Method:** Add `a` and the negation of `b`.

### Neg


**Call:** `PadicValue Neg(PadicValue x)`

**In plain words:** Flips the sign of a p-adic number.

**Inputs:** `x`: a p-adic number.

**Result:** The negative of `x`, with the same precision.

**It fails when:** It never fails.

**Method:** Subtract the unit from `p^precision` and keep the valuation.

### Mul


**Call:** `PadicValue Mul(PadicValue a, PadicValue b)`

**In plain words:** Multiplies two p-adic numbers.

**Inputs:** `a` and `b`: p-adic numbers with the same prime.

**Result:** The product. It keeps the smaller relative precision (number of good digits).

**It fails when:** The primes differ, or the result power is out of range.

**Method:** Multiply the units, add the valuations and cut to the smaller precision.

### Div


**Call:** `PadicValue Div(PadicValue a, PadicValue b)`

**In plain words:** Divides one p-adic number by another.

**Inputs:** `a` and `b`: p-adic numbers with the same prime. `b` may not be a zero.

**Result:** The quotient. It keeps the smaller relative precision.

**It fails when:** The primes differ, `b` is a zero, or the result power is out of range.

**Method:** Multiply `a` by the inverse of the unit of `b`.

### Inverse


**Call:** `PadicValue Inverse(PadicValue x)`

**In plain words:** Gives `1 / x`. Use it when you need to divide by `x` later.

**Inputs:** `x`: a p-adic number that is not zero.

**Result:** The inverse, with the same relative precision.

**It fails when:** `x` is a zero.

**Method:** Invert the unit modulo `p^precision` and negate the valuation.

### Pow


**Call:** `PadicValue Pow(PadicValue x, long e)`

**In plain words:** Raises a p-adic number to a whole power. A negative power divides.

**Inputs:** `x`: a p-adic number. `e`: a whole number (64 bits), positive, zero or negative.

**Result:** `x` to the power `e`, with the same relative precision.

**It fails when:** `x` is a zero and `e` is 0 or less, or the result power is out of range.

**Method:** Repeated squaring modulo `p^precision`.

### Digits


**Call:** `ulong[] Digits(PadicValue x, int capacity)`

**In plain words:** Writes the digits of a p-adic number into your list, lowest digit first.

**Inputs:** `x`: a p-adic number. `out`: a list with room for at least `x.precision()` digits (at most 62).

**Result:** The count of digits written. A zero writes none.

**It fails when:** `out` is too short.

**Method:** Read the unit in base `p`.

### ToRational


**Call:** `Rational ToRational(PadicValue x)`

**In plain words:** Finds the small fraction that a p-adic number stands for. Use it to get a readable answer back.

**Inputs:** `x`: a p-adic number with enough digits to hold the fraction.

**Result:** A pair `(top, bottom)` with the bottom above 0.

**It fails when:** No small enough fraction fits the digits, or the numbers do not fit 128 bits.

**Method:** Rational reconstruction: find the fraction whose parts are at most the square root of half the modulus.

### MahlerCoefficients


**Call:** `PadicPadicValue[] MahlerCoefficients(ReadOnlySpan<PadicValue> values, int capacity)`

**In plain words:** Turns a list of sample values `f(0), f(1), ...` into the Mahler coefficients, which describe a function on whole numbers.

**Inputs:** `values`: 1 to 64 p-adic numbers with one prime. `out`: a list at least as long.

**Result:** The count written (same as the input length).

**It fails when:** `values` is empty, longer than 64, or mixes primes; `out` is too short; or a step overflows the power range.

**Method:** Take repeated forward differences.

### MahlerValues


**Call:** `PadicPadicValue[] MahlerValues(ReadOnlySpan<PadicValue> values, int capacity)`

**In plain words:** Does the reverse of `mahler_coefficients`: it turns the coefficients back into the sample values.

**Inputs:** `coeffs`: 1 to 64 p-adic numbers with one prime. `out`: a list at least as long.

**Result:** The count written.

**It fails when:** `coeffs` is empty, longer than 64, or mixes primes; `out` is too short; or a step overflows.

**Method:** Sum with binomial weights, in place.

### MoritaGamma


**Call:** `PadicValue MoritaGamma(PadicValue x)`

**In plain words:** Gives Morita's p-adic gamma function, a smooth stand-in for the factorial on p-adic numbers. It is not the usual gamma function.

**Inputs:** `x`: a p-adic number with a prime up to 2^20, a valuation of 0 or more, and an absolute precision of at least 1.

**Result:** A unit (valuation 0). Its precision is capped near 2^20 residues.

**It fails when:** The prime is above 2^20, the valuation is negative, or the absolute precision is below 1.

**Method:** Multiply the integers below `n` that `p` does not divide, with a sign, and extend by continuity.

### FactorialUnit


**Call:** `PadicValue FactorialUnit(ulong p, ulong n, uint prec)`

**In plain words:** Gives `n!` with all factors of `p` removed. Use it when only the part that `p` does not divide matters.

**Inputs:** `p`: a prime up to 2^20. `n`: a whole number up to 2^64 - 1. `prec`: digits, at least 1, with `p^prec` at most 2^20.

**Result:** A p-adic number with valuation 0 and precision `prec`.

**It fails when:** `p` is not prime or is above 2^20, or `prec` is out of range.

**Method:** Multiply complete blocks of residues modulo `p^prec` and recurse on `n/p`.

### FactorialPadic


**Call:** `PadicValue FactorialPadic(ulong p, ulong n, uint prec)`

**In plain words:** Gives `n!` as a p-adic number, with both the power of `p` and the digits.

**Inputs:** `p`: a prime up to 2^20. `n`: a whole number. `prec`: digits, at least 1, with `p^prec` at most 2^20.

**Result:** A p-adic number with precision `prec`.

**It fails when:** `p` or `prec` is out of range, or the power of `p` in `n!` is above 2^30.

**Method:** Use Legendre's formula for the power and `factorial_unit` for the digits.

### BinomialPadic


**Call:** `PadicValue BinomialPadic(ulong p, ulong n, ulong k, uint prec)`

**In plain words:** Gives "n choose k" as a p-adic number.

**Inputs:** `p`: a prime up to 2^20. `n` and `k`: whole numbers with `k` not above `n`. `prec`: digits, at least 1, with `p^prec` at most 2^20.

**Result:** A p-adic number with precision `prec`.

**It fails when:** `p` or `prec` is out of range, `k` is above `n`, or the power of `p` is above 2^30.

**Method:** Divide the factorial units and use the binomial valuation.

### RootsModP


**Call:** `ulong[] RootsModP(ulong p, ReadOnlySpan<long> coeffs, int capacity)`

**In plain words:** Finds every whole number from 0 to `p - 1` that makes the polynomial divisible by `p`. These are the starting points for exact roots.

**Inputs:** `p`: a prime up to 2^20. `coeffs`: 1 to 33 whole numbers (64 bits). `out`: room for at least `coeffs.len() - 1` roots.

**Result:** The count of roots, listed once each in rising order.

**It fails when:** `p` is out of range, `coeffs` is empty or too long, `out` is too short, or every coefficient is divisible by `p`.

**Method:** Test every residue.

### HenselLift


**Call:** `PadicValue HenselLift(ulong p, ReadOnlySpan<long> coeffs, ulong a0, uint prec)`

**In plain words:** Improves one known root modulo `p` to many digits. Use it when the root is simple (the polynomial is not flat there).

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers. `a0`: the known root, below `p`. `prec`: digits, at least 1, `p^prec` at most 2^62.

**Result:** A p-adic number with absolute precision `prec`.

**It fails when:** `p` is not prime, `coeffs` has a bad length, `a0` is `p` or more, `prec` is out of range, or `a0` is not a simple root.

**Method:** Newton's method modulo `p^prec`.

### HenselLiftGeneral


**Call:** `PadicValue HenselLiftGeneral(ulong p, ReadOnlySpan<long> coeffs, ulong a0, uint k, uint prec)`

**In plain words:** Improves a root even when the polynomial is flat at the starting point, if the start is close enough.

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers. `a0`: a start below `p^k`. `k`: the digits of `a0`, with `p^k` at most 2^62. `prec`: digits, at least 1.

**Result:** A p-adic number with absolute precision `prec`.

**It fails when:** An input is out of range, the derivative is 0, the start is not close enough to a root, or the work modulus is above 2^62.

**Method:** Newton's method after dividing out the power of `p` of the derivative.

### SimpleRoots


**Call:** `PadicPadicValue[] SimpleRoots(ulong p, ReadOnlySpan<long> coeffs, uint prec, int capacity)`

**In plain words:** Finds every simple root in the p-adic whole numbers, with many digits.

**Inputs:** `p`: a prime up to 2^20. `coeffs`: 1 to 33 whole numbers. `prec`: digits, at least 1, `p^prec` at most 2^62. `out`: room for `coeffs.len() - 1` roots.

**Result:** The count of roots, in order modulo `p`. Double roots are skipped.

**It fails when:** An input is out of range, or every coefficient is divisible by `p`.

**Method:** Find roots modulo `p` and lift each with Newton's method.

### NewtonPolygon


**Call:** `Vertex[] NewtonPolygon(ulong p, ReadOnlySpan<long> coeffs, int capacity)`

**In plain words:** Draws the "Newton polygon" of a polynomial: a lower outline that shows how big the roots are.

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers, not all 0. `out`: room for `coeffs.len()` corner points.

**Result:** The count of corner points written. Each is a pair (index, valuation).

**It fails when:** `p` is not prime, `coeffs` is empty, too long or all zero, or `out` is too short.

**Method:** Take the lower convex hull of the points (index, valuation of the coefficient).

### RootValuations


**Call:** `RootValuation[] RootValuations(ulong p, ReadOnlySpan<long> coeffs, int capacity)`

**In plain words:** Tells you the sizes of the roots of a polynomial without finding them.

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers, not all 0. `out`: room for `coeffs.len()` triples.

**Result:** The count of triples (top, bottom, count): a size as a fraction and how many roots have it.

**It fails when:** `p` is not prime, `coeffs` is empty, too long or all zero, or `out` is too short.

**Method:** Read the slopes of the Newton polygon.

### RootsInZp


**Call:** `PadicPadicValue[] RootsInZp(ulong p, ReadOnlySpan<long> coeffs, uint prec, int capacity)`

**In plain words:** Finds every root in the p-adic whole numbers, even double roots.

**Inputs:** `p`: a prime up to 2^20. `coeffs`: 1 to 33 whole numbers, degree at most 32. `prec`: digits, at least 1. `out`: room for the degree many roots.

**Result:** The count of roots found.

**It fails when:** An input is out of range, every coefficient is divisible by `p`, a repeated root cannot be resolved, or the work modulus is above 2^62.

**Method:** Search digit by digit and lift each branch.

### Sqrt


**Call:** `PadicValue Sqrt(PadicValue x)`

**In plain words:** Finds a square root of a p-adic number, if one exists.

**Inputs:** `x`: a p-adic number. For prime 2, it needs at least 3 good digits.

**Result:** A root. For odd primes it keeps the precision. For prime 2 it loses one digit.

**It fails when:** `x` has an odd valuation, its unit is not a square, or (prime 2) it has fewer than 3 good digits.

**Method:** Newton's method on the unit, then halve the valuation.

### IsSquare


**Call:** `bool IsSquare(PadicValue x)`

**In plain words:** Tells you whether a p-adic number has a square root. Use it when you do not need the root itself.

**Inputs:** `x`: a p-adic number. For prime 2, it needs at least 3 good digits.

**Result:** `true` or `false`. A zero gives `true`.

**It fails when:** Prime 2 with an even valuation and fewer than 3 good digits.

**Method:** Check that the valuation is even and the unit is a square.

### HilbertSymbol


**Call:** `int HilbertSymbol(PadicValue a, PadicValue b)`

**In plain words:** Gives the Hilbert symbol of two numbers: `1` if `a x^2 + b y^2 = 1` can be solved, `-1` if not.

**Inputs:** `a` and `b`: nonzero p-adic numbers with the same prime. For prime 2, each needs at least 3 good digits.

**Result:** `1` or `-1`.

**It fails when:** The primes differ, a number is zero, or prime 2 has too few digits.

**Method:** Use the standard formula with Legendre symbols.

### SquareClass


**Call:** `Int128 SquareClass(PadicValue x)`

**In plain words:** Sorts a number into its "square class": two numbers share a class when one is the other times a square.

**Inputs:** `x`: a nonzero p-adic number. For prime 2, it needs at least 3 good digits.

**Result:** A small whole number that stands for the class.

**It fails when:** `x` is a zero, or prime 2 has too few digits.

**Method:** Look at the valuation and the unit modulo 8 (prime 2) or the residue (odd prime).

### FormDiscriminant


**Call:** `Int128 FormDiscriminant(ReadOnlySpan<PadicValue> diag)`

**In plain words:** Gives the square class of the product of the numbers on the diagonal of a quadratic form.

**Inputs:** `diag`: 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits.

**Result:** A small whole number (the class).

**It fails when:** `diag` is empty, too long or mixes primes; an entry is zero or has too few digits; or the product is out of range.

**Method:** Multiply the entries and take the square class.

### HasseInvariant


**Call:** `int HasseInvariant(ReadOnlySpan<PadicValue> diag)`

**In plain words:** Gives a sign that, with the discriminant, tells quadratic forms apart.

**Inputs:** `diag`: 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits.

**Result:** `1` or `-1`.

**It fails when:** `diag` is empty, too long or mixes primes, or an entry is zero or has too few digits.

**Method:** Multiply the Hilbert symbols of all pairs of entries.

### IsIsotropic


**Call:** `bool IsIsotropic(ReadOnlySpan<PadicValue> diag)`

**In plain words:** Tells you whether a quadratic form can be zero for some input that is not all zeros.

**Inputs:** `diag`: 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits.

**Result:** `true` or `false`.

**It fails when:** `diag` is empty, too long or mixes primes, an entry is zero or has too few digits, or the determinant is out of range.

**Method:** Use the size of the form, the discriminant and the Hasse invariant.

### Log


**Call:** `PadicValue Log(PadicValue x)`

**In plain words:** Gives the p-adic logarithm of a number. Use it to turn products into sums.

**Inputs:** `x`: a p-adic number that is not zero.

**Result:** A p-adic number known to the relative precision of `x`.

**It fails when:** `x` is a zero.

**Method:** Use the series on the unit part. The factors `p` and `-1` give 0.

### Exp


**Call:** `PadicValue Exp(PadicValue x)`

**In plain words:** Gives the p-adic exponential of a number that is small enough to converge.

**Inputs:** `x`: a p-adic number with valuation at least 1 (at least 2 for prime 2). A zero needs the same bound.

**Result:** A unit. Its precision is the smaller of the input precision and the most that fits in 2^62.

**It fails when:** `x` is outside the range where the series converges.

**Method:** Sum the series `x^k / k!`.

### PrincipalUnit


**Call:** `PadicValue PrincipalUnit(PadicValue x)`

**In plain words:** Strips the power of `p` and the root-of-1 factor from a number, and leaves the part that is close to 1.

**Inputs:** `x`: a p-adic number that is not zero.

**Result:** A number that is 1 modulo `p` (modulo 4 for prime 2).

**It fails when:** `x` is a zero.

**Method:** Divide by the Teichmuller factor of the unit.

### UnitPower


**Call:** `PadicValue UnitPower(PadicValue x, PadicValue a)`

**In plain words:** Raises a number that is close to 1 to a p-adic power, not just a whole power.

**Inputs:** `x`: a unit that is 1 modulo `p` (modulo 4 for prime 2). `a`: a p-adic number with the same prime and valuation 0 or more.

**Result:** A p-adic number.

**It fails when:** `x` is not close to 1, `a` has a negative valuation, or the primes differ.

**Method:** Raise `x` to a whole power that agrees with `a` to the needed digits.

### PrincipalRoot


**Call:** `PadicValue PrincipalRoot(PadicValue x, ulong n)`

**In plain words:** Finds the n-th root of a number that is close to 1.

**Inputs:** `x`: a unit that is 1 modulo `p` (modulo 4 for prime 2). `n`: a whole number from 1 up, not divisible by `p`.

**Result:** The one root that is also close to 1.

**It fails when:** `x` is a zero or not close to 1, or `n` is 0 or divisible by `p`.

**Method:** Raise `x` to the inverse of `n` modulo `p^precision`.

### NthRootCount


**Call:** `ulong NthRootCount(ulong p, ulong n)`

**In plain words:** Counts how many n-th roots of 1 exist in the p-adic numbers.

**Inputs:** `p`: a prime up to 2^20. `n`: a whole number from 1 up, not divisible by `p`.

**Result:** A count. It is the greatest common divisor of `n` and `p - 1` (1 for prime 2).

**It fails when:** `p` is not prime or is above 2^20, or `n` is 0 or divisible by `p`.

**Method:** Compute the greatest common divisor.

### IsNthPower


**Call:** `bool IsNthPower(PadicValue x, ulong n)`

**In plain words:** Tells you whether a number is an n-th power.

**Inputs:** `x`: a p-adic number that is not zero. The prime is at most 2^20. `n`: a whole number from 1 up, not divisible by the prime.

**Result:** `true` or `false`.

**It fails when:** `x` is a zero, the prime is above 2^20, or `n` is 0 or divisible by the prime.

**Method:** Check that `n` divides the valuation and that the residue is an n-th power.

### NthRoot


**Call:** `PadicValue NthRoot(PadicValue x, ulong n)`

**In plain words:** Finds an n-th root of a number, when one exists.

**Inputs:** `x`: a p-adic number that is not zero, with a valuation that `n` divides. The prime is at most 2^20. `n`: a whole number from 1 up, not divisible by the prime.

**Result:** A root with the relative precision of `x`.

**It fails when:** `x` is a zero or not an n-th power, the prime is above 2^20, or `n` is 0 or divisible by the prime.

**Method:** Take the root of the residue, then lift it with Newton's method.

### Zero


**Call:** `PadicValue Zero(ulong p, int absolutePrecision)`

**In plain words:** Builds a zero that is known only up to a power of `p`, written `O(p^a)`.

**Inputs:** `p`: a prime. `absolute_precision`: a whole number from -2^30 to 2^30.

**Result:** A zero with that precision.

**It fails when:** `p` is not prime, or the precision is out of range.

**Method:** Store the zero with no digits.

### Valuation


**Call:** `uint Valuation(ulong p, Int128 n)`

**In plain words:** Reads the power of `p` that stands in front of the digits. For a zero it gives the power of the error term.

**Inputs:** None (called on a value).

**Result:** A whole number.

**It fails when:** It never fails.

**Method:** Return the stored valuation.

### Zero


**Call:** `PadicValue Zero(ulong p, int absolutePrecision)`.
Return zero known modulo `p^absolutePrecision`. The precision is a base-p exponent.

### New

**Call:** `PadicValue New(ulong p, int val, ulong unit, uint prec)`

**In plain words:** Builds a p-adic number from its parts and checks them.

**Inputs:** `p`: a prime. `val`: the valuation. `unit`: the unit part, not divisible by `p`. `prec`: the count of good digits.

**Result:** The p-adic number `p^val * unit + O(p^(val + prec))`.

**It fails when:** `p` is not prime, the unit is divisible by `p`, or the precision is out of range.

### Zero

**Call:** `PadicValue Zero(ulong p, int absolutePrecision)`

**In plain words:** Builds a zero that is known only up to a power of the prime.

**Inputs:** `p`: a prime. `absolutePrecision`: the power, so the zero is `O(p^absolutePrecision)`.

**Result:** A zero with `Val` set to the absolute precision and `Unit` and `Prec` equal to 0.

**It fails when:** `p` is not prime or the power is out of range.

### Version

**Call:** `string Version()`

**In plain words:** Gives the version text of the native library.

**Result:** The version text.

## Functions with no method

These functions of the C library have no method, for the reason given:

- rm_padic_error_kind: a status code is never given back as a number; read `PadicException.Kind`.
- rm_padic_error_kind_name: a status code is never given back as a number; read `PadicException.Kind`.
- rm_padic_int128_from_i64: C# has `Int128`, so a plain conversion replaces it.
- rm_padic_int128_from_u64: C# has `Int128`, so a plain conversion replaces it.

## Release notes

First release of the C# binding: every function of the C library, one exception class, exact results that agree with the other languages.

More: https://github.com/ricemath/ricemath-padic/tree/main/csharp

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
