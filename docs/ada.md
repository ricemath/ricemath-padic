# Ada library (`ada/`)

**Languages:** [Rust](https://github.com/ricemath/ricemath-padic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-padic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-padic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-padic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-padic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-padic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-padic/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-padic/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-padic/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-padic/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-padic/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-padic/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-padic/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-padic/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#vb)

The Ada package `Ricemath_Padic` does exact p-adic arithmetic. It is a native Ada 2022 port of the Rust crate. It needs no C library.
A p-adic number is a prime power times a unit, known up to a stated number of base-p digits. Each result keeps its stated precision.
An error is a value, not an exception. Each call returns a record with a `Kind` of `Ok`, `Invalid_Input` or `No_Value`.

## Install

The crate is not in the Alire index yet, so `alr with ricemath_padic` does not work without a local copy.
With Alire, use a copy of this repository. In your crate folder:

```sh
git clone https://github.com/ricemath/ricemath-padic /path/to/ricemath-padic
alr with ricemath_padic --use=/path/to/ricemath-padic/ada
```

Or, with the project file in `ada/` and `gprbuild`, from a clone of the repository:

```sh
git clone https://github.com/ricemath/ricemath-padic
cd ricemath-padic
gprbuild -P ada/ricemath_padic.gpr
```

Then add `with "ricemath_padic.gpr";` to your project file, and `with Ricemath_Padic;` to your unit.

The compiler must know Ada 2022: GNAT 14.3 or newer. Your own project can use any Ada version.

## Types and limits

- `Padic` is a record with `Prime`, `Valuation`, `Unit` and `Precision`.
- A nonzero value is `p^Valuation * Unit`, known modulo `p^(Valuation + Precision)`. The unit is not a multiple of p.
- A zero is `O(p^a)`. It has unit 0 and precision 0.
- The modulus `p^Precision` is at most `Max_Modulus` (2**62). The absolute value of a valuation is at most `Max_Valuation` (2**30).
- Valuations count powers of the prime p. Precision counts base-p digits. All numbers have no physical unit.
- `Error_Text` gives the text of an error. It is the same text as in the Rust crate.

## Functions

Each section names the call, its units and its errors. In the examples, `A`, `B` and `X` are valid `Padic` values, and `R` is the result.
Check `R.Kind = Ok` before you read `R.Value`.

### Add

**In plain words:** Adds two p-adic numbers. The answer is only as exact as the less exact input.

**Ada call:** in package `Ricemath_Padic.Arith`:

```ada
function Add (A, B : Padic) return Result;
```

**Inputs:** `a` and `b`: p-adic numbers with the same prime.

**Units and limits:** Absolute digits of precision (base p).

**Result:** The sum. It keeps the smaller absolute precision.

**It fails when:** The primes differ, or the result power is out of range (beyond 2^30). The call returns `Invalid_Input` or `No_Value` and sets `Name` and `Reason`.

**Example:**

```ada
R := Arith.Add (A, B);
```

### Sub

**In plain words:** Subtracts one p-adic number from another. A zero answer means only that the two agree to their precision.

**Ada call:** in package `Ricemath_Padic.Arith`:

```ada
function Sub (A, B : Padic) return Result;
```

**Inputs:** `a` and `b`: p-adic numbers with the same prime.

**Units and limits:** Absolute digits of precision (base p).

**Result:** The difference. It keeps the smaller absolute precision.

**It fails when:** The primes differ, or the result power is out of range. The call returns `Invalid_Input` or `No_Value` and sets `Name` and `Reason`.

**Example:**

```ada
R := Arith.Sub (A, B);
```

### Neg

**In plain words:** Flips the sign of a p-adic number.

**Ada call:** in package `Ricemath_Padic.Arith`:

```ada
function Neg (X : Padic) return Padic;
```

**Inputs:** `x`: a p-adic number.

**Units and limits:** Relative digits of precision (base p); it cannot fail.

**Result:** The negative of `x`, with the same precision.

**It fails when:** It never fails. The call returns `Invalid_Input` or `No_Value` and sets `Name` and `Reason`.

**Example:**

```ada
R := Arith.Neg (X);
```

### Mul

**In plain words:** Multiplies two p-adic numbers.

**Ada call:** in package `Ricemath_Padic.Arith`:

```ada
function Mul (A, B : Padic) return Result;
```

**Inputs:** `a` and `b`: p-adic numbers with the same prime.

**Units and limits:** Relative digits of precision (base p).

**Result:** The product. It keeps the smaller relative precision (number of good digits).

**It fails when:** The primes differ, or the result power is out of range. The call returns `Invalid_Input` or `No_Value` and sets `Name` and `Reason`.

**Example:**

```ada
R := Arith.Mul (A, B);
```

### Div

**In plain words:** Divides one p-adic number by another.

**Ada call:** in package `Ricemath_Padic.Arith`:

```ada
function Div (A, B : Padic) return Result;
```

**Inputs:** `a` and `b`: p-adic numbers with the same prime. `b` may not be a zero.

**Units and limits:** Relative digits of precision (base p).

**Result:** The quotient. It keeps the smaller relative precision.

**It fails when:** The primes differ, `b` is a zero, or the result power is out of range. The call returns `Invalid_Input` or `No_Value` and sets `Name` and `Reason`.

**Example:**

```ada
R := Arith.Div (A, B);
```

### Inverse

**In plain words:** Gives `1 / x`. Use it when you need to divide by `x` later.

**Ada call:** in package `Ricemath_Padic.Arith`:

```ada
function Inverse (X : Padic) return Result;
```

**Inputs:** `x`: a p-adic number that is not zero.

**Units and limits:** Relative digits of precision (base p).

**Result:** The inverse, with the same relative precision.

**It fails when:** `x` is a zero. The call returns `Invalid_Input` or `No_Value` and sets `Name` and `Reason`.

**Example:**

```ada
R := Arith.Inverse (X);
```

### Pow

**In plain words:** Raises a p-adic number to a whole power. A negative power divides.

**Ada call:** in package `Ricemath_Padic.Arith`:

```ada
function Pow (X : Padic; E : Interfaces.Integer_64) return Result;
```

**Inputs:** `x`: a p-adic number. `e`: a whole number (64 bits), positive, zero or negative.

**Units and limits:** Relative digits of precision (base p).

**Result:** `x` to the power `e`, with the same relative precision.

**It fails when:** `x` is a zero and `e` is 0 or less, or the result power is out of range. The call returns `Invalid_Input` or `No_Value` and sets `Name` and `Reason`.

**Example:**

```ada
R := Arith.Pow (X, E);
```

### From_Integer

**In plain words:** Turns a whole number into a p-adic number. Use it to enter your data.

**Ada call:** in package `Ricemath_Padic.Convert`:

```ada
function From_Integer (P : Interfaces.Unsigned_64; N : Integer_128; Prec : Interfaces.Unsigned_32) return Result;
```

**Inputs:** `p`: a prime. `n`: a whole number (128 bits). `prec`: how many base-`p` digits to keep, at least 1, and `p^prec` at most 2^62.

**Units and limits:** Prec counts relative digits (base p).

**Result:** A p-adic number. The number 0 gives a zero with the stated precision.

**It fails when:** `p` is not prime, `prec` is 0, or `p^prec` is more than 2^62. The call returns `Invalid_Input` or `No_Value` and sets `Name` and `Reason`.

**Example:**

```ada
R := Convert.From_Integer (P, N, Prec);
```

### From_Rational

**In plain words:** Turns a fraction into a p-adic number. Use it when your data is a fraction such as 3/7.

**Ada call:** in package `Ricemath_Padic.Convert`:

```ada
function From_Rational (P : Interfaces.Unsigned_64; Num, Den : Integer_128; Prec : Interfaces.Unsigned_32) return Result;
```

**Inputs:** `p`: a prime. `num` and `den`: whole numbers, the top and bottom. `den` may not be 0. `prec`: digits to keep, at least 1, `p^prec` at most 2^62.

**Units and limits:** Prec counts relative digits (base p).

**Result:** A p-adic number.

**It fails when:** `p` is not prime, `den` is 0, `prec` is 0, or `p^prec` is more than 2^62. The call returns `Invalid_Input` or `No_Value` and sets `Name` and `Reason`.

**Example:**

```ada
R := Convert.From_Rational (P, Num, Den, Prec);
```

### Digits

**In plain words:** Writes the digits of a p-adic number into your list, lowest digit first.

**Ada call:** in package `Ricemath_Padic.Expansion`:

```ada
procedure Digits_Of (X : Padic; Output : in out Digit_Array; Status : out Count_Result);
```

**Inputs:** `x`: a p-adic number. `out`: a list with room for at least `x.precision()` digits (at most 62).

**Units and limits:** Digits in base p, lowest first. Ada reserves the word digits, so the name is Digits_Of.

**Result:** The count of digits written. A zero writes none.

**It fails when:** `out` is too short. The call returns `Invalid_Input` or `No_Value` and sets `Name` and `Reason`.

**Example:**

```ada
Expansion.Digits_Of (X, Output, Status);
```

### From_Digits

**In plain words:** Builds a p-adic number from its digits, lowest digit first.

**Ada call:** in package `Ricemath_Padic.Expansion`:

```ada
function From_Digits (P : Interfaces.Unsigned_64; Val : Interfaces.Integer_32; D : Digit_Array) return Result;
```

**Inputs:** `p`: a prime. `val`: the power of `p` of the first digit, from -2^30 to 2^30. `digits`: a list of 1 or more digits, each below `p`, with `p^length` at most 2^62.

**Units and limits:** Absolute precision is Val plus the digit count.

**Result:** A p-adic number.

**It fails when:** `p` is not prime, `val` is out of range, `digits` is empty, a digit is `p` or more, or there are too many digits. It also fails when the final power is out of range. The call returns `Invalid_Input` or `No_Value` and sets `Name` and `Reason`.

**Example:**

```ada
R := Expansion.From_Digits (P, Val, D);
```

### To_Rational

**In plain words:** Finds the small fraction that a p-adic number stands for. Use it to get a readable answer back.

**Ada call:** in package `Ricemath_Padic.Expansion`:

```ada
function To_Rational (X : Padic) return Rational_Result;
```

**Inputs:** `x`: a p-adic number with enough digits to hold the fraction.

**Units and limits:** Exact fraction of two Integer_128 values.

**Result:** A pair `(top, bottom)` with the bottom above 0.

**It fails when:** No small enough fraction fits the digits, or the numbers do not fit 128 bits. The call returns `Invalid_Input` or `No_Value` and sets `Name` and `Reason`.

**Example:**

```ada
R := Expansion.To_Rational (X);
```

### Mahler_Coefficients

**In plain words:** Turns a list of sample values `f(0), f(1), ...` into the Mahler coefficients, which describe a function on whole numbers.

**Ada call:** in package `Ricemath_Padic.Expansion`:

```ada
procedure Mahler_Coefficients (Values : Padic_Array; Output : in out Padic_Array; Status : out Count_Result);
```

**Inputs:** `values`: 1 to 64 p-adic numbers with one prime. `out`: a list at least as long.

**Units and limits:** One to 64 values of one prime; absolute digits (base p).

**Result:** The count written (same as the input length).

**It fails when:** `values` is empty, longer than 64, or mixes primes; `out` is too short; or a step overflows the power range. The call returns `Invalid_Input` or `No_Value` and sets `Name` and `Reason`.

**Example:**

```ada
Expansion.Mahler_Coefficients (Values, Output, Status);
```

### Mahler_Values

**In plain words:** Does the reverse of `mahler_coefficients`: it turns the coefficients back into the sample values.

**Ada call:** in package `Ricemath_Padic.Expansion`:

```ada
procedure Mahler_Values (Coeffs : Padic_Array; Output : in out Padic_Array; Status : out Count_Result);
```

**Inputs:** `coeffs`: 1 to 64 p-adic numbers with one prime. `out`: a list at least as long.

**Units and limits:** One to 64 coefficients of one prime; absolute digits (base p).

**Result:** The count written.

**It fails when:** `coeffs` is empty, longer than 64, or mixes primes; `out` is too short; or a step overflows. The call returns `Invalid_Input` or `No_Value` and sets `Name` and `Reason`.

**Example:**

```ada
Expansion.Mahler_Values (Coeffs, Output, Status);
```

### Roots_Mod_P

**In plain words:** Finds every whole number from 0 to `p - 1` that makes the polynomial divisible by `p`. These are the starting points for exact roots.

**Ada call:** in package `Ricemath_Padic.Hensel`:

```ada
procedure Roots_Mod_P (P : Interfaces.Unsigned_64; Coeffs : Coefficient_Array; Output : in out Root_Array; Status : out Count_Result);
```

**Inputs:** `p`: a prime up to 2^20. `coeffs`: 1 to 33 whole numbers (64 bits). `out`: room for at least `coeffs.len() - 1` roots.

**Units and limits:** Residues modulo p, ascending; p at most 2**20; one to 33 coefficients, constant term first.

**Result:** The count of roots, listed once each in rising order.

**It fails when:** `p` is out of range, `coeffs` is empty or too long, `out` is too short, or every coefficient is divisible by `p`. The call returns `Invalid_Input` or `No_Value` and sets `Name` and `Reason`.

**Example:**

```ada
Hensel.Roots_Mod_P (P, Coeffs, Output, Status);
```

### Hensel_Lift

**In plain words:** Improves one known root modulo `p` to many digits. Use it when the root is simple (the polynomial is not flat there).

**Ada call:** in package `Ricemath_Padic.Hensel`:

```ada
function Hensel_Lift (P : Interfaces.Unsigned_64; Coeffs : Coefficient_Array; A0 : Interfaces.Unsigned_64; Prec : Interfaces.Unsigned_32) return Result;
```

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers. `a0`: the known root, below `p`. `prec`: digits, at least 1, `p^prec` at most 2^62.

**Units and limits:** Prec counts absolute digits (base p).

**Result:** A p-adic number with absolute precision `prec`.

**It fails when:** `p` is not prime, `coeffs` has a bad length, `a0` is `p` or more, `prec` is out of range, or `a0` is not a simple root. The call returns `Invalid_Input` or `No_Value` and sets `Name` and `Reason`.

**Example:**

```ada
R := Hensel.Hensel_Lift (P, Coeffs, A0, Prec);
```

### Hensel_Lift_General

**In plain words:** Improves a root even when the polynomial is flat at the starting point, if the start is close enough.

**Ada call:** in package `Ricemath_Padic.Hensel`:

```ada
function Hensel_Lift_General (P : Interfaces.Unsigned_64; Coeffs : Coefficient_Array; A0 : Interfaces.Unsigned_64; K : Interfaces.Unsigned_32; Prec : Interfaces.Unsigned_32) return Result;
```

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers. `a0`: a root modulo `p^k`, below `p^k`. `k`: digits of `a0`, `p^k` at most 2^62. `prec`: digits wanted, at least 1, `p^prec` at most 2^62.

**Units and limits:** `K` and `Prec` count absolute digits (base p). The lift needs v(f(a0)) > 2 v(f'(a0)).

**Result:** A p-adic number with absolute precision `prec`.

**It fails when:** `p` is not prime, `coeffs` has a bad length, `k`, `a0` or `prec` is out of range (`Invalid_Input`, with the name of the argument), or `f'(a0)` is 0, the valuation is beyond the 128-bit range, or the condition above does not hold (`No_Value`). The call sets `Name` and `Reason`.

**Example:** (from `tests/data/general_hensel.tsv`, case 1: the result has residue 1 and absolute precision 1)

```ada
R := Hensel.Hensel_Lift_General (2, [45, -41, -5, 1], 1, 1, 1);
```

### Simple_Roots

**In plain words:** Finds every simple root in the p-adic whole numbers, with many digits.

**Ada call:** in package `Ricemath_Padic.Hensel`:

```ada
procedure Simple_Roots (P : Interfaces.Unsigned_64; Coeffs : Coefficient_Array; Prec : Interfaces.Unsigned_32; Output : in out Expansion.Padic_Array; Status : out Count_Result);
```

**Inputs:** `p`: a prime up to 2^20. `coeffs`: 1 to 33 whole numbers. `prec`: digits, at least 1, `p^prec` at most 2^62. `out`: room for `coeffs.len() - 1` roots.

**Units and limits:** Prec counts absolute digits (base p).

**Result:** The count of roots, in order modulo `p`. Double roots are skipped.

**It fails when:** An input is out of range, or every coefficient is divisible by `p`. The call returns `Invalid_Input` or `No_Value` and sets `Name` and `Reason`.

**Example:**

```ada
Hensel.Simple_Roots (P, Coeffs, Prec, Output, Status);
```

### Sqrt

**In plain words:** Finds a square root of a p-adic number, if one exists.

**Ada call:** in package `Ricemath_Padic.Roots`:

```ada
function Sqrt (X : Padic) return Result;
```

**Inputs:** `x`: a p-adic number. For prime 2, it needs at least 3 good digits.

**Units and limits:** Relative digits of precision (base p).

**Result:** A root. For odd primes it keeps the precision. For prime 2 it loses one digit.

**It fails when:** `x` has an odd valuation, its unit is not a square, or (prime 2) it has fewer than 3 good digits. The call returns `Invalid_Input` or `No_Value` and sets `Name` and `Reason`.

**Example:**

```ada
R := Roots.Sqrt (X);
```

### Is_Square

**In plain words:** Tells you whether a p-adic number has a square root. Use it when you do not need the root itself.

**Ada call:** in package `Ricemath_Padic.Roots`:

```ada
function Is_Square (X : Padic) return Bool_Result;
```

**Inputs:** `x`: a p-adic number. For prime 2, it needs at least 3 good digits.

**Units and limits:** A yes or no answer.

**Result:** `true` or `false`. A zero gives `true`.

**It fails when:** Prime 2 with an even valuation and fewer than 3 good digits. The call returns `Invalid_Input` or `No_Value` and sets `Name` and `Reason`.

**Example:**

```ada
R := Roots.Is_Square (X);
```

### Teichmuller

**In plain words:** Gives the "cleanest" p-adic number that has the same last digit as `a`. Use it when you need a root of 1 that matches a residue.

**Ada call:** in package `Ricemath_Padic.Roots`:

```ada
function Teichmuller (P : Interfaces.Unsigned_64; A : Interfaces.Unsigned_64; Prec : Interfaces.Unsigned_32) return Result;
```

**Inputs:** `p`: a prime. `a`: a whole number from 0 to `p - 1`. `prec`: digits to keep, at least 1, `p^prec` at most 2^62.

**Units and limits:** Prec counts relative digits (base p).

**Result:** A p-adic number. Input 0 gives a zero.

**It fails when:** `p` is not prime, `a` is `p` or more, `prec` is 0, or `p^prec` is more than 2^62. The call returns `Invalid_Input` or `No_Value` and sets `Name` and `Reason`.

**Example:**

```ada
R := Roots.Teichmuller (P, A, Prec);
```

### Hilbert_Symbol

**In plain words:** Gives the Hilbert symbol of two numbers: `1` if `a x^2 + b y^2 = 1` can be solved, `-1` if not.

**Ada call:** in package `Ricemath_Padic.Roots`:

```ada
function Hilbert_Symbol (A, B : Padic) return Int_Result;
```

**Inputs:** `a` and `b`: nonzero p-adic numbers with the same prime. For prime 2, each needs at least 3 good digits.

**Units and limits:** The value 1 or -1.

**Result:** `1` or `-1`.

**It fails when:** The primes differ, a number is zero, or prime 2 has too few digits. The call returns `Invalid_Input` or `No_Value` and sets `Name` and `Reason`.

**Example:**

```ada
R := Roots.Hilbert_Symbol (A, B);
```

### Square_Class

**In plain words:** Sorts a number into its "square class": two numbers share a class when one is the other times a square.

**Ada call:** in package `Ricemath_Padic.Roots`:

```ada
function Square_Class (X : Padic) return Int_Result;
```

**Inputs:** `x`: a nonzero p-adic number. For prime 2, it needs at least 3 good digits.

**Units and limits:** A class number as an exact integer.

**Result:** A small whole number that stands for the class.

**It fails when:** `x` is a zero, or prime 2 has too few digits. The call returns `Invalid_Input` or `No_Value` and sets `Name` and `Reason`.

**Example:**

```ada
R := Roots.Square_Class (X);
```

### Form_Discriminant

**In plain words:** Gives the square class of the product of the numbers on the diagonal of a quadratic form.

**Ada call:** in package `Ricemath_Padic.Roots`:

```ada
function Form_Discriminant (Diag : Expansion.Padic_Array) return Int_Result;
```

**Inputs:** `diag`: 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits.

**Units and limits:** One to 8 diagonal entries; a class number.

**Result:** A small whole number (the class).

**It fails when:** `diag` is empty, too long or mixes primes; an entry is zero or has too few digits; or the product is out of range. The call returns `Invalid_Input` or `No_Value` and sets `Name` and `Reason`.

**Example:**

```ada
R := Roots.Form_Discriminant (Diag);
```

### Hasse_Invariant

**In plain words:** Gives a sign that, with the discriminant, tells quadratic forms apart.

**Ada call:** in package `Ricemath_Padic.Roots`:

```ada
function Hasse_Invariant (Diag : Expansion.Padic_Array) return Int_Result;
```

**Inputs:** `diag`: 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits.

**Units and limits:** One to 8 diagonal entries; the value 1 or -1.

**Result:** `1` or `-1`.

**It fails when:** `diag` is empty, too long or mixes primes, or an entry is zero or has too few digits. The call returns `Invalid_Input` or `No_Value` and sets `Name` and `Reason`.

**Example:**

```ada
R := Roots.Hasse_Invariant (Diag);
```

### Is_Isotropic

**In plain words:** Tells you whether a quadratic form can be zero for some input that is not all zeros.

**Ada call:** in package `Ricemath_Padic.Roots`:

```ada
function Is_Isotropic (Diag : Expansion.Padic_Array) return Bool_Result;
```

**Inputs:** `diag`: 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits.

**Units and limits:** One to 8 diagonal entries; a yes or no answer.

**Result:** `true` or `false`.

**It fails when:** `diag` is empty, too long or mixes primes, an entry is zero or has too few digits, or the determinant is out of range. The call returns `Invalid_Input` or `No_Value` and sets `Name` and `Reason`.

**Example:**

```ada
R := Roots.Is_Isotropic (Diag);
```

### Valuation

**In plain words:** Reads the power of `p` that stands in front of the digits. For a zero it gives the power of the error term.

**Ada call:** in package `Ricemath_Padic.Valuation`:

```ada
function Valuation (P : Interfaces.Unsigned_64; N : Integer_128) return Result;
```

**Inputs:** None (called on a value).

**Units and limits:** Exponent of p.

**Result:** A whole number.

**It fails when:** It never fails. The call returns `Invalid_Input` or `No_Value` and sets `Name` and `Reason`.

**Example:**

```ada
R := Valuation.Valuation (P, N);
```

### Rational_Valuation

**In plain words:** Tells you how many times your prime divides a fraction. A negative answer means the prime divides the bottom part more often.

**Ada call:** in package `Ricemath_Padic.Valuation`:

```ada
function Rational_Valuation (P : Interfaces.Unsigned_64; Num, Den : Integer_128) return Result;
```

**Inputs:** `p`: a prime. `num` and `den`: whole numbers, the top and the bottom of the fraction. Neither may be 0.

**Units and limits:** Exponent of p.

**Result:** A whole number, positive, zero or negative.

**It fails when:** `p` is not prime, `den` is 0, or `num` is 0. The call returns `Invalid_Input` or `No_Value` and sets `Name` and `Reason`.

**Example:**

```ada
R := Valuation.Rational_Valuation (P, Num, Den);
```

### Factorial_Valuation

**In plain words:** Tells you how many times your prime divides `n!` (1 x 2 x ... x n). You get the answer without building the huge product.

**Ada call:** in package `Ricemath_Padic.Valuation`:

```ada
function Factorial_Valuation (P, N : Interfaces.Unsigned_64) return Result;
```

**Inputs:** `p`: a prime. `n`: a whole number from 0 up to 2^64 - 1.

**Units and limits:** Exponent of p in n!.

**Result:** A count of factors, 0 or more.

**It fails when:** `p` is not prime. The call returns `Invalid_Input` or `No_Value` and sets `Name` and `Reason`.

**Example:**

```ada
R := Valuation.Factorial_Valuation (P, N);
```

### Binomial_Valuation

**In plain words:** Tells you how many times your prime divides "n choose k", the number of ways to pick `k` items from `n`.

**Ada call:** in package `Ricemath_Padic.Valuation`:

```ada
function Binomial_Valuation (P, N, K : Interfaces.Unsigned_64) return Result;
```

**Inputs:** `p`: a prime. `n` and `k`: whole numbers with `k` not larger than `n`.

**Units and limits:** Exponent of p in C(n,k).

**Result:** A count of factors, 0 or more.

**It fails when:** `p` is not prime, or `k` is larger than `n`. The call returns `Invalid_Input` or `No_Value` and sets `Name` and `Reason`.

**Example:**

```ada
R := Valuation.Binomial_Valuation (P, N, K);
```

### Padic_Abs

**In plain words:** Tells you how "big" a fraction is when you look at it through your prime. A number with many factors of `p` counts as small.

**Ada call:** in package `Ricemath_Padic.Valuation`:

```ada
function Padic_Abs (P : Interfaces.Unsigned_64; Num, Den : Integer_128) return Fraction_Result;
```

**Inputs:** `p`: a prime. `num` and `den`: whole numbers, the top and bottom of the fraction. `den` may not be 0.

**Units and limits:** An exact fraction of two Unsigned_128 values; no unit.

**Result:** An exact fraction `(top, bottom)`. Zero gives `(0, 1)`.

**It fails when:** `p` is not prime, `den` is 0, or the answer does not fit in 128 bits. The call returns `Invalid_Input` or `No_Value` and sets `Name` and `Reason`.

**Example:**

```ada
R := Valuation.Padic_Abs (P, Num, Den);
```

## Example

`ada/examples/padic_example.adb` adds two numbers and then asks for the valuation of 0, which has no value.
`ada/examples/example.adb` prints the lines. The test `Doc example equals docs/ada.md` checks that the code and the output below equal the files.

<!-- code of ada/examples/padic_example.adb -->
```ada
with Ada.Strings.Fixed;
with Ricemath_Padic;         use Ricemath_Padic;
with Ricemath_Padic.Arith;
with Ricemath_Padic.Convert;
with Ricemath_Padic.Valuation;

package body Padic_Example is

   use Ada.Strings.Unbounded;

   function Img (N : Long_Long_Integer) return String
   is (Ada.Strings.Fixed.Trim (N'Image, Ada.Strings.Both));

   procedure Run (Output : in out Unbounded_String) is
      A : constant Convert.Result := Convert.From_Integer (2, 153, 10);
      B : constant Convert.Result := Convert.From_Integer (2, 5, 10);
      V : constant Valuation.Result := Valuation.Valuation (2, 0);
   begin
      if A.Kind = Ok and then B.Kind = Ok then
         declare
            S : constant Arith.Result := Arith.Add (A.Value, B.Value);
         begin
            Append
              (Output,
               "add: val="
               & Img (Long_Long_Integer (S.Value.Valuation))
               & " unit="
               & Img (Long_Long_Integer (S.Value.Unit))
               & " prec="
               & Img (Long_Long_Integer (S.Value.Precision))
               & ASCII.LF);
         end;
      end if;
      if V.Kind = No_Value then
         Append (Output, "no value: " & V.Reason & ASCII.LF);
      end if;
   end Run;

end Padic_Example;
```

<!-- expected output of ada/examples/padic_example.adb -->
```text
add: val=1 unit=79 prec=9
no value: the valuation of 0 is infinite
```

### Log

**In plain words:** Gives the p-adic logarithm of a number. Use it to turn products into sums.

**Ada call:** in package `Ricemath_Padic.Logexp`:

```ada
function Log (X : Padic) return Result;
```

**Inputs:** `x`: a nonzero p-adic number.

**Units and limits:** Relative digits of precision (base p); the result keeps the precision of `x`. Only the unit counts, so `p` and `-1` give 0.

**Result:** The logarithm, with valuation 0 or more.

**It fails when:** `x` is a zero (`No_Value`), or the modulus is above 2^62 (`No_Value`). The call sets `Name` and `Reason`.

**Example:**

```ada
R := Logexp.Log ((Prime => 5, Valuation => 0, Unit => 6, Precision => 4));
```

Real output: `Ok`, valuation 1, unit 111, precision 3.

### Principal_Unit

**In plain words:** Strips the power of `p` and the root-of-1 factor from a number, and leaves the part that is close to 1.

**Ada call:** in package `Ricemath_Padic.Logexp`:

```ada
function Principal_Unit (X : Padic) return Result;
```

**Inputs:** `x`: a nonzero p-adic number.

**Units and limits:** Relative digits of precision (base p); same precision as `x`.

**Result:** The unit of `x` divided by its Teichmuller part: it is 1 mod p (1 mod 4 for p = 2).

**It fails when:** `x` is a zero (`No_Value`). The call sets `Name` and `Reason`.

**Example:**

```ada
R := Logexp.Principal_Unit ((5, 0, 7, 4));
```

Real output: `Ok`, valuation 0, unit 601, precision 4.

### Unit_Power

**In plain words:** Raises a number that is close to 1 to a p-adic power, not just a whole power.

**Ada call:** in package `Ricemath_Padic.Logexp`:

```ada
function Unit_Power (X, A : Padic) return Result;
```

**Inputs:** `x`: a principal unit; `a`: a p-adic integer with the same prime.

**Units and limits:** Relative digits of precision (base p). The result has at most the digits of `x`, and at most the absolute digits of `a` plus the valuation of `x - 1`.

**Result:** `x` to the power `a`.

**It fails when:** `x` is not a principal unit, or `a` is not integral (`No_Value`); the primes differ (`Invalid_Input`, name `a`). The call sets `Name` and `Reason`.

**Example:**

```ada
R := Logexp.Unit_Power ((5, 0, 6, 4), (5, 0, 3, 4));
```

Real output: `Ok`, valuation 0, unit 216, precision 4.

### Principal_Root

**In plain words:** Finds the n-th root of a number that is close to 1.

**Ada call:** in package `Ricemath_Padic.Logexp`:

```ada
function Principal_Root (X : Padic; N : Interfaces.Unsigned_64) return Result;
```

**Inputs:** `x`: a principal unit; `n`: a positive integer not divisible by p.

**Units and limits:** Relative digits of precision (base p); same precision as `x`.

**Result:** The one n-th root of `x` that is a principal unit.

**It fails when:** `x` is not a principal unit (`No_Value`); `n` is 0 or divisible by p (`Invalid_Input`, name `n`). The call sets `Name` and `Reason`.

**Example:**

```ada
R := Logexp.Principal_Root ((5, 0, 6, 4), 2);
```

Real output: `Ok`, valuation 0, unit 516, precision 4.

### Nth_Root_Count

**In plain words:** Counts how many n-th roots of 1 exist in the p-adic numbers.

**Ada call:** in package `Ricemath_Padic.Logexp`:

```ada
function Nth_Root_Count (P, N : Interfaces.Unsigned_64) return Count_Result;
```

**Inputs:** `p`: a prime up to 2^20; `n`: a positive integer not divisible by p.

**Units and limits:** A plain count of roots of unity.

**Result:** The number of n-th roots of unity in the p-adic integers, gcd(n, p - 1). Read it in `Value`.

**It fails when:** `p` is not a prime or is above 2^20, or `n` is 0 or divisible by p (`Invalid_Input`, names `p` and `n`). The call sets `Name` and `Reason`.

**Example:**

```ada
C := Logexp.Nth_Root_Count (7, 3);
```

Real output: `Ok`, `Value` = 3.

### Is_Nth_Power

**In plain words:** Tells you whether a number is an n-th power.

**Ada call:** in package `Ricemath_Padic.Logexp`:

```ada
function Is_Nth_Power (X : Padic; N : Interfaces.Unsigned_64) return Bool_Result;
```

**Inputs:** `x`: a nonzero p-adic number; `n`: a positive integer not divisible by p.

**Units and limits:** A yes or no answer in `Value`.

**Result:** Whether `x` is an n-th power.

**It fails when:** `x` is a zero (`No_Value`); `p` or `n` is invalid (`Invalid_Input`). The call sets `Name` and `Reason`.

**Example:**

```ada
B := Logexp.Is_Nth_Power ((5, 0, 4, 4), 2);
```

Real output: `Ok`, `Value` = TRUE.

### Nth_Root

**In plain words:** Finds an n-th root of a number, when one exists.

**Ada call:** in package `Ricemath_Padic.Logexp`:

```ada
function Nth_Root (X : Padic; N : Interfaces.Unsigned_64) return Result;
```

**Inputs:** `x`: a nonzero p-adic number; `n`: a positive integer not divisible by p.

**Units and limits:** Relative digits of precision (base p); same precision as `x`.

**Result:** The n-th root of `x` with the smallest residue.

**It fails when:** `x` is not an n-th power or is a zero (`No_Value`); `n` is invalid (`Invalid_Input`). The call sets `Name` and `Reason`.

**Example:**

```ada
R := Logexp.Nth_Root ((5, 0, 4, 4), 2);
```

Real output: `Ok`, valuation 0, unit 2, precision 4.

### Newton_Polygon

**In plain words:** Draws the "Newton polygon" of a polynomial: a lower outline that shows how big the roots are.

**Ada call:** in package `Ricemath_Padic.Hensel`:

```ada
procedure Newton_Polygon
  (P : Interfaces.Unsigned_64; Coeffs : Coefficient_Array;
   Output : in out Vertex_Array; Status : out Expansion.Count_Result);
```

**Inputs:** `p`: a prime; `coeffs`: 1 to 33 integers, constant term first, not all 0; `output`: room for every coefficient.

**Units and limits:** Each vertex is (index, valuation in powers of p), both exact integers.

**Result:** The vertices of the lower Newton polygon; `Status.Count` says how many entries of `Output` are set.

**It fails when:** `p` is not a prime, `coeffs` has no or too many entries or is all 0, or `output` is too short (`Invalid_Input`, names `p`, `coeffs`, `out`). The call sets `Name` and `Reason`.

**Example:**

```ada
Hensel.Newton_Polygon (2, [4, 0, 1], V, S);
```

Real output: `Ok`, count 2, vertices (0, 2) and (2, 0).

### Root_Valuations

**In plain words:** Tells you the sizes of the roots of a polynomial without finding them.

**Ada call:** in package `Ricemath_Padic.Hensel`:

```ada
procedure Root_Valuations
  (P : Interfaces.Unsigned_64; Coeffs : Coefficient_Array;
   Output : in out Root_Valuation_Array; Status : out Expansion.Count_Result);
```

**Inputs:** `p`: a prime; `coeffs`: 1 to 33 integers, constant term first, not all 0; `output`: room for every coefficient.

**Units and limits:** Each entry is a reduced fraction (numerator, denominator) of valuation in powers of p, and the number of roots with it.

**Result:** The distinct valuations of the nonzero roots, ascending; `Status.Count` says how many entries are set.

**It fails when:** The same inputs as `Newton_Polygon` are wrong (`Invalid_Input`). The call sets `Name` and `Reason`.

**Example:**

```ada
Hensel.Root_Valuations (2, [4, 0, 1], W, S);
```

Real output: `Ok`, count 1, entry 1/1 with 2 roots.

## Gamma functions and exp

### Factorial_Unit

**In plain words:** Gives `n!` with all factors of `p` removed. Use it when only the part that `p` does not divide matters.

**Ada call:** in package `Ricemath_Padic.Gamma`:

```ada
function Factorial_Unit
  (P, N : Interfaces.Unsigned_64; Prec : Interfaces.Unsigned_32)
   return Result;
```

**Inputs:** `P`: a prime up to 2^20. `N`: a whole number. `Prec`: digits, at least 1, with `p^Prec` at most 2^20.

**Result:** A unit (valuation 0) with relative precision `Prec`.

**It fails when:** `P` is not prime or is above 2^20 (`Invalid_Input`), or `Prec` is zero or `p^Prec` is above 2^20 (`Invalid_Input`). The call sets `Name` and `Reason`.

### Factorial_Padic

**In plain words:** Gives `n!` as a p-adic number, with both the power of `p` and the digits.

**Ada call:** in package `Ricemath_Padic.Gamma`:

```ada
function Factorial_Padic
  (P, N : Interfaces.Unsigned_64; Prec : Interfaces.Unsigned_32)
   return Result;
```

**Inputs:** The same as `Factorial_Unit`.

**Result:** `n!` with its valuation `v_p(n!)` (Legendre's formula) and relative precision `Prec`.

**It fails when:** The inputs are out of range as for `Factorial_Unit`, or `v_p(n!)` is above 2^30 (`No_Value`).

### Binomial_Padic

**In plain words:** Gives "n choose k" as a p-adic number.

**Ada call:** in package `Ricemath_Padic.Gamma`:

```ada
function Binomial_Padic
  (P, N, K : Interfaces.Unsigned_64; Prec : Interfaces.Unsigned_32)
   return Result;
```

**Inputs:** `P`, `Prec` as for `Factorial_Unit`. `N` and `K`: whole numbers.

**Result:** `C(n, k)` with relative precision `Prec`.

**It fails when:** The inputs are out of range as for `Factorial_Unit`, `K` is above `N` (`Invalid_Input`), or the valuation is above 2^30 (`No_Value`). Use `Valuation.Binomial_Valuation` when only the exponent of `p` is needed.

### Morita_Gamma

**In plain words:** Gives Morita's p-adic gamma function, a smooth stand-in for the factorial on p-adic numbers. It is not the usual gamma function.

**Ada call:** in package `Ricemath_Padic.Gamma`:

```ada
function Morita_Gamma (X : Padic) return Result;
```

**Inputs:** `X`: a p-adic number with a prime up to 2^20, a valuation of 0 or more, and an absolute precision of at least 1.

**Result:** A unit of relative precision `B`, with `B` = min(A, cap). Here `A` is the absolute precision of `X`, and the cap is the largest `b` with `p^b` at most 2^20. For `p` = 2 the cap is set differently; see the source comment in `ada/src/ricemath_padic-gamma.ads`.

**It fails when:** The prime is above 2^20 (`Invalid_Input`), or the valuation is negative or the precision is below 1 (`No_Value`).

### Roots_In_Zp

**In plain words:** Finds every root in the p-adic whole numbers, even double roots.

**Ada call:** in package `Ricemath_Padic.Hensel`:

```ada
procedure Roots_In_Zp
  (P      : Interfaces.Unsigned_64;
   Coeffs : Coefficient_Array;
   Prec   : Interfaces.Unsigned_32;
   Output : in out Expansion.Padic_Array;
   Status : out Count_Result);
```

**Inputs:** `P`: a prime up to 2^20. `Coeffs`: the polynomial coefficients, lowest degree first. `Prec`: digits, at least 1. `Output`: room for the degree many roots.

**Result:** Each distinct root in Z_p, with its lift modulo `p^Prec`, and the count in `Status`.

**It fails when:** An input is out of range, every coefficient is 0 mod `p` (`No_Value`), a repeated root cannot be resolved at the depth limit, or the valuation exceeds the arithmetic capacity (`No_Value`). `Hensel_Lift_General` is the wider form for a known start.

### Exp

**In plain words:** Gives the p-adic exponential of a number that is small enough to converge.

**Ada call:** in package `Ricemath_Padic.Logexp`:

```ada
function Exp (X : Padic) return Result;
```

**Inputs:** `X`: a p-adic number with valuation at least 1 (at least 2 when `p` is 2).

**Result:** The exponential series sum of `x^k / k!`, with the precision of `X`.

**It fails when:** `X` is outside the disc of convergence, or the modulus is above 2^62 (`No_Value`). The call sets `Name` and `Reason`. Use [log](#log) to undo it.

## Release notes

- 0.1.1: the Ada port has the arithmetic, conversion, expansion, root, Hensel and valuation functions listed above. The log, exp, gamma and polygon functions come in a later release.
- Unreleased: the Ada port adds `log`, `principal_unit`, `unit_power`, `principal_root`, `nth_root_count`, `is_nth_power`, `nth_root`, `newton_polygon` and `root_valuations`. The functions `hensel_lift_general`, `factorial_unit`, `factorial_padic`, `binomial_padic`, `morita_gamma`, `roots_in_zp` and `exp` are added too.

## Licence

MIT or Apache-2.0, at your option.

**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
