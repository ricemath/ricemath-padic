# ricemath-padic

**Languages:** [Rust](https://github.com/ricemath/ricemath-padic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-padic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-padic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-padic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-padic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-padic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-padic/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-padic/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-padic/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-padic/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-padic/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-padic/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-padic/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-padic/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library works with numbers in a different way. It asks how many times a chosen prime divides a number, not how big the number is. It always tells you how many digits are exact.

`ricemath-padic` is a library for a kind of number called a [p-adic number](https://en.wikipedia.org/wiki/P-adic_number). A <abbr title="A number written with digits in base p, with a power of p in front.">p-adic number</abbr> is a way to look at whole numbers and fractions through one <abbr title="A whole number above 1 that only 1 and itself divide.">prime number</abbr> `p`. The library keeps a <abbr title="How many digits of a number are known.">precision</abbr> for each number. Two numbers are "close" when their difference is divisible by many factors of `p`. The library keeps an exact count of the digits that you know, so the answer never claims more than the data supports. All results are exact.

### What you can do with it

- Count how often a prime divides a number (its <abbr title="How many times p divides a number.">valuation</abbr>): [valuation](#valuation) and [factorial_valuation](#factorial_valuation).
- Turn a whole number or a fraction into a p-adic number: [from_integer](#from_integer) and [from_rational](#from_rational).
- Add, multiply and divide with exact digits: [add](#add), [mul](#mul) and [div](#div).
- Find the <abbr title="A number that makes the polynomial equal to 0.">roots</abbr> of a polynomial to many digits: [roots_mod_p](#roots_mod_p) and [hensel_lift](#hensel_lift).
- Take a square root: [sqrt](#sqrt).
- Decide whether a quadratic equation can be solved: [hilbert_symbol](#hilbert_symbol).
- Compute logarithms and exponentials: [log](#log) and [exp](#exp).

### Who uses it

- Number theorists test whether an equation has a solution modulo every prime power.
- Computer algebra authors find exact roots of polynomials, with a known number of digits.
- Students of [number theory](https://en.wikipedia.org/wiki/Number_theory) check hand work on valuations and square roots.
- Programmers who need exact modular answers avoid the rounding errors of floating point numbers.

### Main topics

- [Valuations](https://en.wikipedia.org/wiki/Valuation_(algebra)): count how many times a prime divides a number.
- [Modular arithmetic](https://en.wikipedia.org/wiki/Modular_arithmetic): keep only remainders.
- [Hensel's lemma](https://en.wikipedia.org/wiki/Hensel%27s_lemma): improve a root modulo `p` into a root with many digits.
- [Quadratic forms](https://en.wikipedia.org/wiki/Quadratic_form): sums such as `a x^2 + b y^2`, and the [Hilbert symbol](https://en.wikipedia.org/wiki/Hilbert_symbol) that tests them.
- [Newton polygons](https://en.wikipedia.org/wiki/Newton_polygon): show the sizes of polynomial roots.

### Worked example

You want a square root of 2 that works <abbr title="Keep only the remainder after division by m.">modulo</abbr> 7, then modulo 49, then modulo 343. Call [roots_mod_p](#roots_mod_p) with `p` = 7 and the polynomial `x^2 - 2`. It finds 3, because 3 x 3 = 9 and 9 leaves remainder 2 modulo 7. Call [hensel_lift](#hensel_lift) to improve it. The next root is 10, because 10 x 10 = 100 and 100 leaves remainder 2 modulo 49. The next is 108, because 108 x 108 = 11664 and 11664 leaves remainder 2 modulo 343. The library improves the root to as many digits as you ask for.

## Words to know

- **[Prime number](https://en.wikipedia.org/wiki/Prime_number):** a whole number above 1 that only 1 and itself divide, for example 2, 3, 5, 7.
- **[p-adic number](https://en.wikipedia.org/wiki/P-adic_number):** a number written with digits in base `p`, with a power of `p` in front. The digits run to the left, not to the right.
- **[Valuation](https://en.wikipedia.org/wiki/Valuation_(algebra)):** how many times `p` divides a number. A number with many factors of `p` has a high valuation.
- **Unit:** the part of a number that `p` does not divide.
- **Precision:** how many digits of a number are known. Relative precision counts digits from the first digit. Absolute precision counts from the power of `p` where the error starts.
- **Zero with precision:** a number known only to be divisible by a power of `p`. It is written `O(p^a)`.
- **[Modulo](https://en.wikipedia.org/wiki/Modular_arithmetic):** "modulo `m`" means that you keep only the remainder after division by `m`.
- **Residue:** the remainder after division by `p`.
- **[Root of a polynomial](https://en.wikipedia.org/wiki/Zero_of_a_function):** a number that makes the polynomial equal to 0.
- **[Hensel lifting](https://en.wikipedia.org/wiki/Hensel%27s_lemma):** a method that improves a root modulo `p` into a root with many more digits.
- **[Newton polygon](https://en.wikipedia.org/wiki/Newton_polygon):** a picture made from the valuations of the coefficients of a polynomial. It shows the sizes of the roots.
- **Square class:** two numbers are in one class when one is the other times a square.
- **[Hilbert symbol](https://en.wikipedia.org/wiki/Hilbert_symbol):** a sign, 1 or -1, that tells whether a certain equation with two squares can be solved.
- **[Quadratic form](https://en.wikipedia.org/wiki/Quadratic_form):** a sum such as `a x^2 + b y^2`. The numbers on the diagonal are `a` and `b`.
- **[Teichmuller representative](https://en.wikipedia.org/wiki/Teichm%C3%BCller_character):** the root of 1 that has a given last digit.
- **[Mahler coefficients](https://en.wikipedia.org/wiki/Mahler%27s_theorem):** numbers that describe a function on the whole numbers, built from differences of its values.
- **[Morita gamma](https://en.wikipedia.org/wiki/P-adic_gamma_function):** a p-adic version of the factorial function.
- **[Legendre's formula](https://en.wikipedia.org/wiki/Legendre%27s_formula):** a rule that counts the factors of `p` in `n!` by adding `n/p`, `n/p^2` and so on, each rounded down.
- **[Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method):** a way to improve a guess for a root again and again, using the slope of the polynomial.
- **[Binomial coefficient](https://en.wikipedia.org/wiki/Binomial_coefficient):** "n choose k", the number of ways to pick `k` items from `n`.
- **[Legendre symbol](https://en.wikipedia.org/wiki/Legendre_symbol):** a sign, 1 or -1, that tells whether a number is a square modulo an odd prime.
- **[Discriminant](https://en.wikipedia.org/wiki/Discriminant):** a number made from the entries of a form or polynomial that tells some forms apart.
- **[Hasse invariant](https://en.wikipedia.org/wiki/Hasse_invariant_of_a_quadratic_form):** a sign that, with the discriminant, tells quadratic forms over the p-adic numbers apart.
- **[Isotropic form](https://en.wikipedia.org/wiki/Isotropic_quadratic_form):** a quadratic form that is zero for some input that is not all zeros.
- **[Modular inverse](https://en.wikipedia.org/wiki/Modular_multiplicative_inverse):** for `a` modulo `m`, the number that multiplies with `a` to leave remainder 1.
- **[Exponentiation by squaring](https://en.wikipedia.org/wiki/Exponentiation_by_squaring):** a fast way to compute a power by squaring again and again.
- **[Rational reconstruction](https://en.wikipedia.org/wiki/Rational_reconstruction_(mathematics)):** a way to recover a small fraction from its remainder modulo a large number.
- **[Finite difference](https://en.wikipedia.org/wiki/Finite_difference):** the change between neighbouring values of a list.
- **[Convex hull](https://en.wikipedia.org/wiki/Convex_hull):** the smallest outline that holds a set of points without dents.
- **[Greatest common divisor](https://en.wikipedia.org/wiki/Greatest_common_divisor):** the largest whole number that divides two numbers.
- **[Additive inverse](https://en.wikipedia.org/wiki/Additive_inverse):** the number that adds to `x` to give 0.

**New in Ada:** the Ada package now has `binomial_padic`, `exp`, `factorial_padic`, `factorial_unit`, `morita_gamma` and `roots_in_zp`. Each has a section on the [Ada page](https://github.com/ricemath/ricemath-padic/blob/main/docs/ada.md).

**New in R:** the R package now has the 20 functions of the later C library rows: `binomial_padic`, `factorial_padic`, `factorial_unit`, `form_discriminant`, `hasse_invariant`, `hensel_lift_general`, `hilbert_symbol`, `is_isotropic`, `is_nth_power`, `mahler_coefficients`, `mahler_values`, `newton_polygon`, `nth_root`, `nth_root_count`, `principal_root`, `principal_unit`, `root_valuations`, `roots_in_zp`, `square_class` and `unit_power`. In R each name starts with `padic_`. The [R page](https://github.com/ricemath/ricemath-padic/blob/main/r/README.md) gives units, errors and one example with its real output for each. R has no callbacks, so nothing is left out.

## How the parts fit together

![Flow of calls: enter data, compute, read results. Illustration, not to scale.](../images/padic-call-order.svg)

- **Valuation functions** ([valuation](#valuation), [padic_abs](#padic_abs)) stand alone. They take plain integers.
- **Making numbers** ([from_integer](#from_integer), [from_rational](#from_rational), [from_digits](#from_digits), [teichmuller](#teichmuller)) comes first. Their result is the input of every later group.
- **Arithmetic** ([add](#add), [mul](#mul), [div](#div), [pow](#pow)) takes p-adic numbers with one prime and returns one.
- **Digits and fractions** ([digits](#digits), [to_rational](#to_rational)) read a result back out.
- **Polynomial roots** start with [roots_mod_p](#roots_mod_p). Its roots feed [hensel_lift](#hensel_lift). [roots_in_zp](#roots_in_zp) is an alternative that finds every root, even double roots.
- **Square roots** ([sqrt](#sqrt)) are an alternative to a polynomial root for the polynomial `x^2 - a`.

## Size of a number (valuation)

These functions tell you how divisible a number is by your prime.

### valuation

**In plain words:** Tells you how many times your prime divides a whole number. Use it when you want to know how "p-heavy" a number is.

**More detail:** It returns the exponent of `p` in `n`, so 40 with `p` = 2 gives 3 because 40 = 8 x 5. The idea is repeated division: while `p` still divides what is left, count one more. This is the basic size measure of the library, a [p-adic valuation](https://en.wikipedia.org/wiki/P-adic_valuation). The answer is exact for any `n` that fits in 128 bits.

**How it fits:** Call it first to see how divisible your data is. Use [rational_valuation](#rational_valuation) when you have a fraction, or [padic_abs](#padic_abs) when you want a size instead of a count.

**Inputs:** `p`: a prime number, up to 2^64. `n`: a whole number, not zero (up to 128 bits).

**Result:** A count of factors, 0 or more.

**It fails when:** `p` is not prime, or `n` is 0 (a count would never end).

**Method:** Divide `n` by `p` again and again and count the divisions.

**Sources:** no outside work; the definition is in the method section. Method: `docs/methods/valuation.md#valuation`.


### rational_valuation

**In plain words:** Tells you how many times your prime divides a fraction. A negative answer means the prime divides the bottom part more often.

**More detail:** The result is the valuation of the top minus the valuation of the bottom. A fraction such as 1/8 with `p` = 2 gives -3, because the bottom holds three factors of 2. This works because dividing by a number removes its factors of `p`. The answer is exact.

**How it fits:** Use it instead of [valuation](#valuation) when the number is a fraction. Its answer feeds [padic_abs](#padic_abs).

**Inputs:** `p`: a prime. `num` and `den`: whole numbers, the top and the bottom of the fraction. Neither may be 0.

**Result:** A whole number, positive, zero or negative.

**It fails when:** `p` is not prime, `den` is 0, or `num` is 0.

**Method:** Count the factors of `p` in `num` and subtract the count for `den`.

**Sources:** no outside work; the definition is in the method section. Method: `docs/methods/valuation.md#rational_valuation`.


### factorial_valuation

**In plain words:** Tells you how many times your prime divides `n!` (1 x 2 x ... x n). You get the answer without building the huge product.

**More detail:** The result counts the multiples of `p` up to `n`, then the multiples of `p^2`, then `p^3`, and so on, because each multiple adds one more factor. This counting rule is called [Legendre's formula](https://en.wikipedia.org/wiki/Legendre%27s_formula). It never builds `n!`, so even `n` near 2^64 is fast. The answer is exact.

**How it fits:** Use it instead of [valuation](#valuation) when the number is a factorial, which would be too big to build. It is also the first step of [binomial_valuation](#binomial_valuation) and [factorial_padic](#factorial_padic).

**Inputs:** `p`: a prime. `n`: a whole number from 0 up to 2^64 - 1.

**Result:** A count of factors, 0 or more.

**It fails when:** `p` is not prime.

**Method:** Add `n/p`, `n/p^2`, `n/p^3` and so on, each rounded down (Legendre's formula).

**Sources:** no outside work; the derived is in the method section. Method: `docs/methods/valuation.md#factorial_valuation`.


### binomial_valuation

**In plain words:** Tells you how many times your prime divides "n choose k", the number of ways to pick `k` items from `n`.

**More detail:** A [binomial coefficient](https://en.wikipedia.org/wiki/Binomial_coefficient) equals `n! / (k! (n-k)!)`, so the count of `p` in it is the count in the top minus the counts in the two bottom factorials. Each of the three counts comes from [Legendre's formula](https://en.wikipedia.org/wiki/Legendre%27s_formula). The answer is exact and never builds the huge numbers.

**How it fits:** It calls [factorial_valuation](#factorial_valuation) three times. Use it before [binomial_padic](#binomial_padic) to learn how many factors of `p` that result carries.

**Inputs:** `p`: a prime. `n` and `k`: whole numbers with `k` not larger than `n`.

**Result:** A count of factors, 0 or more.

**It fails when:** `p` is not prime, or `k` is larger than `n`.

**Method:** Take the count for `n!` and subtract the counts for `k!` and `(n-k)!`.

**Sources:** no outside work; the derived is in the method section. Method: `docs/methods/valuation.md#binomial_valuation`.


### padic_abs

**In plain words:** Tells you how "big" a fraction is when you look at it through your prime. A number with many factors of `p` counts as small.

**More detail:** The [p-adic absolute value](https://en.wikipedia.org/wiki/P-adic_number) of a number with valuation `v` is `p^-v`. Many factors of `p` make `v` large and the size small. The result is an exact fraction, so nothing is rounded. It fails only when that fraction needs more than 128 bits.

**How it fits:** It builds on [rational_valuation](#rational_valuation). Use it when you want to compare sizes. Use [valuation](#valuation) when a count is enough.

**Inputs:** `p`: a prime. `num` and `den`: whole numbers, the top and bottom of the fraction. `den` may not be 0.

**Result:** An exact fraction `(top, bottom)`. Zero gives `(0, 1)`.

**It fails when:** `p` is not prime, `den` is 0, or the answer does not fit in 128 bits.

**Method:** Find the valuation `v` and return `p` to the power `-v` as a fraction.

**Sources:** no outside work; the definition is in the method section. Method: `docs/methods/valuation.md#padic_abs`.


## Making p-adic numbers

A p-adic number is a number with a fixed number of exact digits. These functions make one.

### from_integer

**In plain words:** Turns a whole number into a p-adic number. Use it to enter your data.

**More detail:** A p-adic number keeps only the last `prec` digits in base `p`, so the function takes `n` [modulo](https://en.wikipedia.org/wiki/Modular_arithmetic) `p^prec`. The high digits of a big `n` are dropped, and the factors of `p` become the valuation. The limit on the accuracy is the `prec` you give.

**How it fits:** This is an entry point: call it before any arithmetic such as [add](#add) or [mul](#mul). Use [from_rational](#from_rational) when your data is a fraction.

**Inputs:** `p`: a prime. `n`: a whole number (128 bits). `prec`: how many base-`p` digits to keep, at least 1, and `p^prec` at most 2^62.

**Result:** A p-adic number. The number 0 gives a zero with the stated precision.

**It fails when:** `p` is not prime, `prec` is 0, or `p^prec` is more than 2^62.

**Method:** Reduce `n` modulo `p^prec` and store the digits.

**Sources:** Gouvea, F. Q. 1997 (read: none); Koblitz, N. 1984 (read: none). Method: `docs/methods/convert.md#from_integer`. Open gap: no source text was read.


### from_rational

**In plain words:** Turns a fraction into a p-adic number. Use it when your data is a fraction such as 3/7.

**More detail:** A fraction `num/den` is a whole number times the inverse of another. The function reduces both parts modulo `p^prec` and uses the [modular inverse](https://en.wikipedia.org/wiki/Modular_multiplicative_inverse) of the unit of `den`. Factors of `p` in the top and the bottom set the valuation. The result is exact to `prec` digits.

**How it fits:** This is an entry point, like [from_integer](#from_integer). Read the fraction back later with [to_rational](#to_rational).

**Inputs:** `p`: a prime. `num` and `den`: whole numbers, the top and bottom. `den` may not be 0. `prec`: digits to keep, at least 1, `p^prec` at most 2^62.

**Result:** A p-adic number.

**It fails when:** `p` is not prime, `den` is 0, `prec` is 0, or `p^prec` is more than 2^62.

**Method:** Divide `num` by `den` using exact modular arithmetic.

**Sources:** Gouvea, F. Q. 1997 (read: none); Koblitz, N. 1984 (read: none). Method: `docs/methods/convert.md#from_rational`. Open gap: no source text was read.


### teichmuller

**In plain words:** Gives the "cleanest" p-adic number that has the same last digit as `a`. Use it when you need a root of 1 that matches a residue.

**More detail:** The [Teichmuller representative](https://en.wikipedia.org/wiki/Teichm%C3%BCller_character) of `a` is the one root of 1 with the same last digit as `a`. Raising a number to the power `p` keeps its last digit and, repeated, makes the other digits settle. When they stop changing, you have the representative. It is exact to the working precision.

**How it fits:** Call it to get a root of 1 from a residue. It is the same factor that [principal_unit](#principal_unit) divides out.

**Inputs:** `p`: a prime. `a`: a whole number from 0 to `p - 1`. `prec`: digits to keep, at least 1, `p^prec` at most 2^62.

**Result:** A p-adic number. Input 0 gives a zero.

**It fails when:** `p` is not prime, `a` is `p` or more, `prec` is 0, or `p^prec` is more than 2^62.

**Method:** Raise `a` to the power `p` again and again until the digits stop changing.

**Sources:** Gouvea, F. Q. 1997 (read: none); Serre, J.-P. 1973 (read: none); Koblitz, N. 1984 (read: none). Method: `docs/methods/roots.md#teichmuller`. Open gap: no source text was read.


### from_digits

**In plain words:** Builds a p-adic number from its digits, lowest digit first.

**More detail:** Digits in base `p` are the usual way to write a number, and the function sums each digit times its power of `p`. The `val` input shifts the whole number by that power of `p`. The result is stored in normal form, so the unit has no factor of `p`.

**How it fits:** This is an entry point for data that you already hold as digits. Use [digits](#digits) to read them back.

**Inputs:** `p`: a prime. `val`: the power of `p` of the first digit, from -2^30 to 2^30. `digits`: a list of 1 or more digits, each below `p`, with `p^length` at most 2^62.

**Result:** A p-adic number.

**It fails when:** `p` is not prime, `val` is out of range, `digits` is empty, a digit is `p` or more, or there are too many digits. It also fails when the final power is out of range.

**Method:** Sum `digit[i] x p^i`, multiply by `p^val` and store the result in normal form.

**Sources:** no outside work; the definition is in the method section. Method: `docs/methods/expansion.md#from_digits`.


## Doing arithmetic

These functions add, multiply and divide p-adic numbers. Both numbers must use the same prime.

### add

**In plain words:** Adds two p-adic numbers. The answer is only as exact as the less exact input.

**More detail:** Digits are added as on paper, once both numbers are written with the same power of `p`. Where one input is less exact, the sum cannot be better, so the result is cut to the smaller absolute precision. Carries move to the left, as usual.

**How it fits:** Make the inputs with [from_integer](#from_integer) or [from_rational](#from_rational) first. Use [sub](#sub) to take away instead.

**Inputs:** `a` and `b`: p-adic numbers with the same prime.

**Result:** The sum. It keeps the smaller absolute precision.

**It fails when:** The primes differ, or the result power is out of range (beyond 2^30).

**Method:** Add the aligned digits and cut to the smaller precision.

**Sources:** no outside work; the derived is in the method section. Method: `docs/methods/arith.md#add`.


### sub

**In plain words:** Subtracts one p-adic number from another. A zero answer means only that the two agree to their precision.

**More detail:** Subtraction is addition of the negative. The result keeps the smaller absolute precision, as for the sum. A zero result means only that both numbers agree as far as their digits are known.

**How it fits:** It combines [neg](#neg) and [add](#add). Use [is_zero](#is_zero) afterwards to test for equality.

**Inputs:** `a` and `b`: p-adic numbers with the same prime.

**Result:** The difference. It keeps the smaller absolute precision.

**It fails when:** The primes differ, or the result power is out of range.

**Method:** Add `a` and the negation of `b`.

**Sources:** no outside work; the derived is in the method section. Method: `docs/methods/arith.md#sub`.


### neg

**In plain words:** Flips the sign of a p-adic number.

**More detail:** The negative of a p-adic number is its unit subtracted from `p^precision`, which is the [additive inverse](https://en.wikipedia.org/wiki/Additive_inverse) modulo `p^precision`. The valuation does not change. The precision is the same as in the input.

**How it fits:** Use it instead of [sub](#sub) when you have only one number. Use [add](#add) afterwards to combine it with another.

**Inputs:** `x`: a p-adic number.

**Result:** The negative of `x`, with the same precision.

**It fails when:** It never fails.

**Method:** Subtract the unit from `p^precision` and keep the valuation.

**Sources:** no outside work; the derived is in the method section. Method: `docs/methods/arith.md#neg`.


### mul

**In plain words:** Multiplies two p-adic numbers.

**More detail:** Multiplication multiplies the units modulo `p^precision` and adds the valuations, because `p^a x p^b = p^(a+b)`. The result is only as exact as the less exact factor, so the smaller relative precision is kept. A zero input gives a zero.

**How it fits:** Make the inputs first, for example with [from_integer](#from_integer). Use [div](#div) to undo a multiplication, or [pow](#pow) for repeated multiplication.

**Inputs:** `a` and `b`: p-adic numbers with the same prime.

**Result:** The product. It keeps the smaller relative precision (number of good digits).

**It fails when:** The primes differ, or the result power is out of range.

**Method:** Multiply the units, add the valuations and cut to the smaller precision.

**Sources:** no outside work; the derived is in the method section. Method: `docs/methods/arith.md#mul`.


### div

**In plain words:** Divides one p-adic number by another.

**More detail:** Division multiplies by the [modular inverse](https://en.wikipedia.org/wiki/Modular_multiplicative_inverse) of the unit of the divisor and subtracts its valuation. This works for every divisor that is not zero, because a unit has an inverse. The smaller relative precision is kept.

**How it fits:** It is [mul](#mul) with the result of [inverse](#inverse). Call it instead of [inverse](#inverse) when you want a quotient, not a reciprocal.

**Inputs:** `a` and `b`: p-adic numbers with the same prime. `b` may not be a zero.

**Result:** The quotient. It keeps the smaller relative precision.

**It fails when:** The primes differ, `b` is a zero, or the result power is out of range.

**Method:** Multiply `a` by the inverse of the unit of `b`.

**Sources:** Gouvea, F. Q. 1997 (read: none); Koblitz, N. 1984 (read: none). Method: `docs/methods/arith.md#div`. Open gap: no source text was read.


### inverse

**In plain words:** Gives `1 / x`. Use it when you need to divide by `x` later.

**More detail:** The inverse of a unit modulo `p^precision` is the number that multiplies with it to give 1. The valuation changes sign, so a number with valuation 2 gets an inverse with valuation -2. The relative precision stays the same.

**How it fits:** Use it before [mul](#mul) to divide in two steps. Use [div](#div) when one call is enough.

**Inputs:** `x`: a p-adic number that is not zero.

**Result:** The inverse, with the same relative precision.

**It fails when:** `x` is a zero.

**Method:** Invert the unit modulo `p^precision` and negate the valuation.

**Sources:** Gouvea, F. Q. 1997 (read: none); Koblitz, N. 1984 (read: none). Method: `docs/methods/arith.md#inverse`. Open gap: no source text was read.


### pow

**In plain words:** Raises a p-adic number to a whole power. A negative power divides.

**More detail:** The function uses [exponentiation by squaring](https://en.wikipedia.org/wiki/Exponentiation_by_squaring): it squares the number and multiplies only when a bit of the power is set, which needs few steps. A negative power inverts first. The valuation is multiplied by the power and the relative precision stays the same.

**How it fits:** It repeats [mul](#mul) in a fast way. Use [unit_power](#unit_power) when the power is itself a p-adic number.

**Inputs:** `x`: a p-adic number. `e`: a whole number (64 bits), positive, zero or negative.

**Result:** `x` to the power `e`, with the same relative precision.

**It fails when:** `x` is a zero and `e` is 0 or less, or the result power is out of range.

**Method:** Repeated squaring modulo `p^precision`.

**Sources:** Gouvea, F. Q. 1997 (read: none); Koblitz, N. 1984 (read: none). Method: `docs/methods/arith.md#pow`. Open gap: no source text was read.


## Digits and fractions

These functions look inside a p-adic number or rebuild a fraction from it.

### digits

**In plain words:** Writes the digits of a p-adic number into your list, lowest digit first.

**More detail:** The unit is a whole number below `p^precision`, and the function writes it in base `p`, the lowest digit first. The valuation is not part of the digits. A zero has no digits.

**How it fits:** Call it last, to read a result of [mul](#mul), [sqrt](#sqrt) or another function. [from_digits](#from_digits) does the reverse.

**Inputs:** `x`: a p-adic number. `out`: a list with room for at least `x.precision()` digits (at most 62).

**Result:** The count of digits written. A zero writes none.

**It fails when:** `out` is too short.

**Method:** Read the unit in base `p`.

**Sources:** no outside work; the definition is in the method section. Method: `docs/methods/expansion.md#digits`.


### to_rational

**In plain words:** Finds the small fraction that a p-adic number stands for. Use it to get a readable answer back.

**More detail:** A p-adic number with `n` digits is a whole number modulo `m = p^n`. [Rational reconstruction](https://en.wikipedia.org/wiki/Rational_reconstruction_(mathematics)) looks for the one fraction whose top and bottom are both at most the square root of `m / 2` and that matches it modulo `m`. If the true fraction is small enough, you get it back. If not, the fraction you get is not the one you started with.

**How it fits:** It reverses [from_rational](#from_rational). Use [digits](#digits) when you want the raw digits.

**Inputs:** `x`: a p-adic number with enough digits to hold the fraction.

**Result:** A pair `(top, bottom)` with the bottom above 0.

**It fails when:** No small enough fraction fits the digits, or the numbers do not fit 128 bits.

**Method:** Rational reconstruction: find the fraction whose parts are at most the square root of half the modulus.

**Sources:** Wang, P. S. 1981 (read: none); Cohen, H. 1993 (read: none). Method: `docs/methods/expansion.md#to_rational`. Open gap: no source text was read.


### mahler_coefficients

**In plain words:** Turns a list of sample values `f(0), f(1), ...` into the Mahler coefficients, which describe a function on whole numbers.

**More detail:** [Mahler's theorem](https://en.wikipedia.org/wiki/Mahler%27s_theorem) says a continuous function on the p-adic whole numbers is a sum of coefficients times binomial functions. The coefficients are the [finite differences](https://en.wikipedia.org/wiki/Finite_difference) of the values at 0, 1, 2, and so on. The function takes the differences repeatedly, in place.

**How it fits:** Call [mahler_values](#mahler_values) to go back. Use [binomial_padic](#binomial_padic) for the binomial weights themselves.

**Inputs:** `values`: 1 to 64 p-adic numbers with one prime. `out`: a list at least as long.

**Result:** The count written (same as the input length).

**It fails when:** `values` is empty, longer than 64, or mixes primes; `out` is too short; or a step overflows the power range.

**Method:** Take repeated forward differences.

**Sources:** Wang, P. S. 1981 (read: none); Cohen, H. 1993 (read: none). Method: `docs/methods/expansion.md#mahler_coefficients`. Open gap: no source text was read.


### mahler_values

**In plain words:** Does the reverse of `mahler_coefficients`: it turns the coefficients back into the sample values.

**More detail:** The function applies the sum rule of Mahler's theorem: each value is the sum of the coefficients times the binomial weights. It works in place, so no extra list is needed. This undoes the differences exactly.

**How it fits:** It is the inverse of [mahler_coefficients](#mahler_coefficients).

**Inputs:** `coeffs`: 1 to 64 p-adic numbers with one prime. `out`: a list at least as long.

**Result:** The count written.

**It fails when:** `coeffs` is empty, longer than 64, or mixes primes; `out` is too short; or a step overflows.

**Method:** Sum with binomial weights, in place.

**Sources:** no outside work; the definition is in the method section. Method: `docs/methods/expansion.md#mahler_values`.


## Special functions

These functions are the p-adic versions of the factorial, the binomial and the gamma function.

### morita_gamma

**In plain words:** Gives Morita's p-adic gamma function, a smooth stand-in for the factorial on p-adic numbers. It is not the usual gamma function.

**More detail:** The [p-adic gamma function](https://en.wikipedia.org/wiki/P-adic_gamma_function) takes the product of the integers below `n` that `p` does not divide, with a sign, and this product is continuous in `n`. That lets the function accept any p-adic number, not only whole numbers. The result is a unit, and its precision is capped near 2^20 residues.

**How it fits:** Compare it with [factorial_unit](#factorial_unit), which gives the same kind of product for a whole number `n`. Use [factorial_padic](#factorial_padic) when you need the power of `p` too.

**Inputs:** `x`: a p-adic number with a prime up to 2^20, a valuation of 0 or more, and an absolute precision of at least 1.

**Result:** A unit (valuation 0). Its precision is capped near 2^20 residues.

**It fails when:** The prime is above 2^20, the valuation is negative, or the absolute precision is below 1.

**Method:** Multiply the integers below `n` that `p` does not divide, with a sign, and extend by continuity.

**Sources:** Morita, Y. 1975 (read: none); Robert, A. M. 2000 (read: none); Koblitz, N. 1984 (read: none). Method: `docs/methods/gamma.md#morita_gamma`. Open gap: no source text was read.


### factorial_unit

**In plain words:** Gives `n!` with all factors of `p` removed. Use it when only the part that `p` does not divide matters.

**More detail:** The value of `n!` after all factors of `p` are removed is a unit. Complete blocks of `p` consecutive residues multiply to the same value modulo `p^prec`, so the function counts the blocks and then handles `n/p` in the same way. The result is exact modulo `p^prec`.

**How it fits:** It supplies the digits for [factorial_padic](#factorial_padic). See [morita_gamma](#morita_gamma) for the continuous version.

**Inputs:** `p`: a prime up to 2^20. `n`: a whole number up to 2^64 - 1. `prec`: digits, at least 1, with `p^prec` at most 2^20.

**Result:** A p-adic number with valuation 0 and precision `prec`.

**It fails when:** `p` is not prime or is above 2^20, or `prec` is out of range.

**Method:** Multiply complete blocks of residues modulo `p^prec` and recurse on `n/p`.

**Sources:** Morita, Y. 1975 (read: none); Robert, A. M. 2000 (read: none); Koblitz, N. 1984 (read: none). Method: `docs/methods/gamma.md#factorial_unit`. Open gap: no source text was read.


### factorial_padic

**In plain words:** Gives `n!` as a p-adic number, with both the power of `p` and the digits.

**More detail:** The factorial is split into a power of `p` and a unit. The power comes from [Legendre's formula](https://en.wikipedia.org/wiki/Legendre%27s_formula) and the unit comes from [factorial_unit](#factorial_unit). The result has `prec` digits.

**How it fits:** Use [factorial_valuation](#factorial_valuation) when only the count matters. Use [binomial_padic](#binomial_padic) for the ratio of factorials.

**Inputs:** `p`: a prime up to 2^20. `n`: a whole number. `prec`: digits, at least 1, with `p^prec` at most 2^20.

**Result:** A p-adic number with precision `prec`.

**It fails when:** `p` or `prec` is out of range, or the power of `p` in `n!` is above 2^30.

**Method:** Use Legendre's formula for the power and `factorial_unit` for the digits.

**Sources:** Morita, Y. 1975 (read: none); Robert, A. M. 2000 (read: none); Koblitz, N. 1984 (read: none). Method: `docs/methods/gamma.md#factorial_padic`. Open gap: no source text was read.


### binomial_padic

**In plain words:** Gives "n choose k" as a p-adic number.

**More detail:** The function divides the factorial units of `n`, `k` and `n-k`, and sets the valuation with [binomial_valuation](#binomial_valuation). Division of units is safe because a unit has an inverse. The result is exact to `prec` digits.

**How it fits:** It builds on [factorial_unit](#factorial_unit). Use [binomial_valuation](#binomial_valuation) when you need only the count of `p`.

**Inputs:** `p`: a prime up to 2^20. `n` and `k`: whole numbers with `k` not above `n`. `prec`: digits, at least 1, with `p^prec` at most 2^20.

**Result:** A p-adic number with precision `prec`.

**It fails when:** `p` or `prec` is out of range, `k` is above `n`, or the power of `p` is above 2^30.

**Method:** Divide the factorial units and use the binomial valuation.

**Sources:** Morita, Y. 1975 (read: none); Robert, A. M. 2000 (read: none); Koblitz, N. 1984 (read: none). Method: `docs/methods/gamma.md#binomial_padic`. Open gap: no source text was read.


## Polynomial roots

These functions find the roots of a polynomial `c0 + c1 x + c2 x^2 + ...` in the p-adic numbers. List the coefficients with the constant term first.

### roots_mod_p

**In plain words:** Finds every whole number from 0 to `p - 1` that makes the polynomial divisible by `p`. These are the starting points for exact roots.

**More detail:** A root modulo `p` is a residue that makes the polynomial leave remainder 0 when divided by `p`. The function tries each residue from 0 to `p - 1`, so it takes about `p` steps and suits only a small prime. The list is exact and sorted.

**How it fits:** Call it first. Its roots feed [hensel_lift](#hensel_lift). Use [roots_in_zp](#roots_in_zp) or [simple_roots](#simple_roots) to skip the manual step.

**Inputs:** `p`: a prime up to 2^20. `coeffs`: 1 to 33 whole numbers (64 bits). `out`: room for at least `coeffs.len() - 1` roots.

**Result:** The count of roots, listed once each in rising order.

**It fails when:** `p` is out of range, `coeffs` is empty or too long, `out` is too short, or every coefficient is divisible by `p`.

**Method:** Test every residue.

**Sources:** no outside work; the definition is in the method section. Method: `docs/methods/hensel.md#roots_mod_p`.


### hensel_lift

**In plain words:** Improves one known root modulo `p` to many digits. Use it when the root is simple (the polynomial is not flat there).

**More detail:** [Hensel lifting](https://en.wikipedia.org/wiki/Hensel%27s_lemma) starts from a root modulo `p` and uses [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method) to double the number of correct digits at each step. It needs the slope of the polynomial at the root to be a unit, which is what simple means. The result is exact to `prec` digits.

**How it fits:** Make the start with [roots_mod_p](#roots_mod_p). Use [hensel_lift_general](#hensel_lift_general) when the slope is divisible by `p`.

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers. `a0`: the known root, below `p`. `prec`: digits, at least 1, `p^prec` at most 2^62.

**Result:** A p-adic number with absolute precision `prec`.

**It fails when:** `p` is not prime, `coeffs` has a bad length, `a0` is `p` or more, `prec` is out of range, or `a0` is not a simple root.

**Method:** Newton's method modulo `p^prec`.

**Sources:** Gouvea, F. Q. 1997 (read: none); Koblitz, N. 1984 (read: none); Cohen, H. 1993 (read: none). Method: `docs/methods/hensel.md#hensel_lift`. Open gap: no source text was read.


### hensel_lift_general

**In plain words:** Improves a root even when the polynomial is flat at the starting point, if the start is close enough.

**More detail:** This is [Hensel lifting](https://en.wikipedia.org/wiki/Hensel%27s_lemma) for a start where the slope is divisible by `p`. The function divides out that power of `p` and then uses [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method). It works only when the start is close enough to a real root.

**How it fits:** It is the wider form of [hensel_lift](#hensel_lift). Use [roots_in_zp](#roots_in_zp) when you do not know good starts.

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers. `a0`: a start below `p^k`. `k`: the digits of `a0`, with `p^k` at most 2^62. `prec`: digits, at least 1.

**Result:** A p-adic number with absolute precision `prec`.

**It fails when:** An input is out of range, the derivative is 0, the start is not close enough to a root, or the work modulus is above 2^62.

**Method:** Newton's method after dividing out the power of `p` of the derivative.

**Sources:** Gouvea, F. Q. 1997 (read: none); Koblitz, N. 1984 (read: none); Cohen, H. 1993 (read: none). Method: `docs/methods/hensel.md#hensel_lift_general`. Open gap: no source text was read.


### simple_roots

**In plain words:** Finds every simple root in the p-adic whole numbers, with many digits.

**More detail:** The function finds the roots modulo `p` and lifts each one with [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method). A root where the slope is divisible by `p` is skipped. All the roots that remain are exact to the stated precision.

**How it fits:** It joins [roots_mod_p](#roots_mod_p) and [hensel_lift](#hensel_lift) in one call. Use [roots_in_zp](#roots_in_zp) when double roots matter.

**Inputs:** `p`: a prime up to 2^20. `coeffs`: 1 to 33 whole numbers. `prec`: digits, at least 1, `p^prec` at most 2^62. `out`: room for `coeffs.len() - 1` roots.

**Result:** The count of roots, in order modulo `p`. Double roots are skipped.

**It fails when:** An input is out of range, or every coefficient is divisible by `p`.

**Method:** Find roots modulo `p` and lift each with Newton's method.

**Sources:** Gouvea, F. Q. 1997 (read: none); Koblitz, N. 1984 (read: none); Cohen, H. 1993 (read: none). Method: `docs/methods/hensel.md#simple_roots`. Open gap: no source text was read.


### newton_polygon

**In plain words:** Draws the "Newton polygon" of a polynomial: a lower outline that shows how big the roots are.

**More detail:** The polygon is the [lower convex hull](https://en.wikipedia.org/wiki/Convex_hull) of the points (index, valuation of the coefficient). Its corners show where the sizes of the roots change. Zero coefficients are left out.

**How it fits:** Use [root_valuations](#root_valuations) to read the sizes of the roots from it.

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers, not all 0. `out`: room for `coeffs.len()` corner points.

**Result:** The count of corner points written. Each is a pair (index, valuation).

**It fails when:** `p` is not prime, `coeffs` is empty, too long or all zero, or `out` is too short.

**Method:** Take the lower convex hull of the points (index, valuation of the coefficient).

**Sources:** Gouvea, F. Q. 1997 (read: none); Koblitz, N. 1984 (read: none); Cohen, H. 1993 (read: none). Method: `docs/methods/hensel.md#newton_polygon`. Open gap: no source text was read.


### root_valuations

**In plain words:** Tells you the sizes of the roots of a polynomial without finding them.

**More detail:** Each straight piece of the Newton polygon gives a size for the roots: the negative of its slope. The width of the piece is the number of roots of that size. The sizes come out as exact fractions.

**How it fits:** It is built on [newton_polygon](#newton_polygon). Use [roots_in_zp](#roots_in_zp) when you want the roots themselves.

**Inputs:** `p`: a prime. `coeffs`: 1 to 33 whole numbers, not all 0. `out`: room for `coeffs.len()` triples.

**Result:** The count of triples (top, bottom, count): a size as a fraction and how many roots have it.

**It fails when:** `p` is not prime, `coeffs` is empty, too long or all zero, or `out` is too short.

**Method:** Read the slopes of the Newton polygon.

**Sources:** Gouvea, F. Q. 1997 (read: none); Koblitz, N. 1984 (read: none); Cohen, H. 1993 (read: none). Method: `docs/methods/hensel.md#root_valuations`. Open gap: no source text was read.


### roots_in_zp

**In plain words:** Finds every root in the p-adic whole numbers, even double roots.

**More detail:** The function builds each root one digit at a time. At each step it keeps every digit that keeps the polynomial divisible by a higher power of `p`, and it lifts those branches. This also reaches double roots, which [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method) alone cannot handle.

**How it fits:** Use it instead of [simple_roots](#simple_roots) when double roots matter. Use [root_valuations](#root_valuations) to learn their sizes first.

**Inputs:** `p`: a prime up to 2^20. `coeffs`: 1 to 33 whole numbers, degree at most 32. `prec`: digits, at least 1. `out`: room for the degree many roots.

**Result:** The count of roots found.

**It fails when:** An input is out of range, every coefficient is divisible by `p`, a repeated root cannot be resolved, or the work modulus is above 2^62.

**Method:** Search digit by digit and lift each branch.

**Sources:** Gouvea, F. Q. 1997 (read: none); Koblitz, N. 1984 (read: none); Cohen, H. 1993 (read: none). Method: `docs/methods/hensel.md#roots_in_zp`. Open gap: no source text was read.


## Square roots and quadratic forms

These functions answer questions about squares and about forms such as `a x^2 + b y^2`.

### sqrt

**In plain words:** Finds a square root of a p-adic number, if one exists.

**More detail:** For an odd prime, the unit is a square exactly when its residue is a square, and [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method) then improves the root. The valuation must be even, and it is halved. Prime 2 needs a check modulo 8, and one digit of precision is lost.

**How it fits:** Call [is_square](#is_square) first when you are not sure a root exists. It is the quick form of [roots_in_zp](#roots_in_zp) for `x^2 - a`.

**Inputs:** `x`: a p-adic number. For prime 2, it needs at least 3 good digits.

**Result:** A root. For odd primes it keeps the precision. For prime 2 it loses one digit.

**It fails when:** `x` has an odd valuation, its unit is not a square, or (prime 2) it has fewer than 3 good digits.

**Method:** Newton's method on the unit, then halve the valuation.

**Sources:** Gouvea, F. Q. 1997 (read: none); Serre, J.-P. 1973 (read: none); Koblitz, N. 1984 (read: none). Method: `docs/methods/roots.md#sqrt`. Open gap: no source text was read.


### is_square

**In plain words:** Tells you whether a p-adic number has a square root. Use it when you do not need the root itself.

**More detail:** A p-adic number is a square when its valuation is even and its unit is a square. For an odd prime, the unit test looks at the residue. For prime 2, it looks at the unit modulo 8.

**How it fits:** Call it before [sqrt](#sqrt) to avoid an error. Use [is_nth_power](#is_nth_power) for other powers.

**Inputs:** `x`: a p-adic number. For prime 2, it needs at least 3 good digits.

**Result:** `true` or `false`. A zero gives `true`.

**It fails when:** Prime 2 with an even valuation and fewer than 3 good digits.

**Method:** Check that the valuation is even and the unit is a square.

**Sources:** Gouvea, F. Q. 1997 (read: none); Serre, J.-P. 1973 (read: none); Koblitz, N. 1984 (read: none). Method: `docs/methods/roots.md#is_square`. Open gap: no source text was read.


### hilbert_symbol

**In plain words:** Gives the Hilbert symbol of two numbers: `1` if `a x^2 + b y^2 = 1` can be solved, `-1` if not.

**More detail:** The [Hilbert symbol](https://en.wikipedia.org/wiki/Hilbert_symbol) tells whether `a x^2 + b y^2 = 1` has a solution in p-adic numbers. The formula uses the [Legendre symbol](https://en.wikipedia.org/wiki/Legendre_symbol) of the units and the valuations, with a special rule for prime 2. The answer is exactly 1 or -1.

**How it fits:** It is the building block of [hasse_invariant](#hasse_invariant) and [is_isotropic](#is_isotropic). See [square_class](#square_class) for a related test.

**Inputs:** `a` and `b`: nonzero p-adic numbers with the same prime. For prime 2, each needs at least 3 good digits.

**Result:** `1` or `-1`.

**It fails when:** The primes differ, a number is zero, or prime 2 has too few digits.

**Method:** Use the standard formula with Legendre symbols.

**Sources:** Gouvea, F. Q. 1997 (read: none); Serre, J.-P. 1973 (read: none); Koblitz, N. 1984 (read: none). Method: `docs/methods/roots.md#hilbert_symbol`. Open gap: no source text was read.


### square_class

**In plain words:** Sorts a number into its "square class": two numbers share a class when one is the other times a square.

**More detail:** The square class of a number depends only on its valuation (odd or even) and its unit. For an odd prime the unit matters through its residue. For prime 2 it matters modulo 8. The result is a code for the class.

**How it fits:** It is used by [form_discriminant](#form_discriminant). See [is_square](#is_square) for the yes or no test.

**Inputs:** `x`: a nonzero p-adic number. For prime 2, it needs at least 3 good digits.

**Result:** A small whole number that stands for the class.

**It fails when:** `x` is a zero, or prime 2 has too few digits.

**Method:** Look at the valuation and the unit modulo 8 (prime 2) or the residue (odd prime).

**Sources:** Gouvea, F. Q. 1997 (read: none); Serre, J.-P. 1973 (read: none); Koblitz, N. 1984 (read: none). Method: `docs/methods/roots.md#square_class`. Open gap: no source text was read.


### form_discriminant

**In plain words:** Gives the square class of the product of the numbers on the diagonal of a quadratic form.

**More detail:** The [discriminant](https://en.wikipedia.org/wiki/Discriminant) of a diagonal form is the product of its entries, taken up to squares. The function multiplies the entries and reduces the product to its square class. Two forms with different discriminants are not the same.

**How it fits:** It uses [square_class](#square_class). Combine it with [hasse_invariant](#hasse_invariant) to tell forms apart.

**Inputs:** `diag`: 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits.

**Result:** A small whole number (the class).

**It fails when:** `diag` is empty, too long or mixes primes; an entry is zero or has too few digits; or the product is out of range.

**Method:** Multiply the entries and take the square class.

**Sources:** Gouvea, F. Q. 1997 (read: none); Serre, J.-P. 1973 (read: none); Koblitz, N. 1984 (read: none). Method: `docs/methods/roots.md#form_discriminant`. Open gap: no source text was read.


### hasse_invariant

**In plain words:** Gives a sign that, with the discriminant, tells quadratic forms apart.

**More detail:** The [Hasse invariant](https://en.wikipedia.org/wiki/Hasse_invariant_of_a_quadratic_form) multiplies the Hilbert symbols of every pair of entries in order. The result is 1 or -1. Together with the discriminant, it classifies a form over the p-adic numbers.

**How it fits:** It builds on [hilbert_symbol](#hilbert_symbol). Use [is_isotropic](#is_isotropic) for the final yes or no.

**Inputs:** `diag`: 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits.

**Result:** `1` or `-1`.

**It fails when:** `diag` is empty, too long or mixes primes, or an entry is zero or has too few digits.

**Method:** Multiply the Hilbert symbols of all pairs of entries.

**Sources:** Gouvea, F. Q. 1997 (read: none); Serre, J.-P. 1973 (read: none); Koblitz, N. 1984 (read: none). Method: `docs/methods/roots.md#hasse_invariant`. Open gap: no source text was read.


### is_isotropic

**In plain words:** Tells you whether a quadratic form can be zero for some input that is not all zeros.

**More detail:** A form is [isotropic](https://en.wikipedia.org/wiki/Isotropic_quadratic_form) when some input that is not all zeros makes it zero. Over the p-adic numbers, the answer depends only on the number of entries, the discriminant and the Hasse invariant. The function applies this rule for each size of form.

**How it fits:** It uses [form_discriminant](#form_discriminant) and [hasse_invariant](#hasse_invariant). Use [hilbert_symbol](#hilbert_symbol) for two entries.

**Inputs:** `diag`: 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits.

**Result:** `true` or `false`.

**It fails when:** `diag` is empty, too long or mixes primes, an entry is zero or has too few digits, or the determinant is out of range.

**Method:** Use the size of the form, the discriminant and the Hasse invariant.

**Sources:** Gouvea, F. Q. 1997 (read: none); Serre, J.-P. 1973 (read: none); Koblitz, N. 1984 (read: none). Method: `docs/methods/roots.md#is_isotropic`. Open gap: no source text was read.


## Logarithm, exponential and roots of order n

These functions are the p-adic versions of `log`, `exp` and the n-th root.

### log

**In plain words:** Gives the p-adic logarithm of a number. Use it to turn products into sums.

**More detail:** The [p-adic logarithm](https://en.wikipedia.org/wiki/P-adic_exponential_function) is a power series in `x - 1`, which converges when `x` is close to 1. The function first splits off the power of `p` and the root of 1, which do not change the logarithm, then sums the series on the rest. The result keeps the relative precision of `x`.

**How it fits:** Use [principal_unit](#principal_unit) to see the part that matters. [exp](#exp) undoes it.

**Inputs:** `x`: a p-adic number that is not zero.

**Result:** A p-adic number known to the relative precision of `x`.

**It fails when:** `x` is a zero.

**Method:** Use the series on the unit part. The factors `p` and `-1` give 0.

**Sources:** Gouvea, F. Q. 1997 (read: none); Koblitz, N. 1984 (read: none); Robert, A. M. 2000 (read: none). Method: `docs/methods/logexp.md#log`. Open gap: no source text was read.


### exp

**In plain words:** Gives the p-adic exponential of a number that is small enough to converge.

**More detail:** The [exponential series](https://en.wikipedia.org/wiki/Exponential_function) `x^0/0! + x^1/1! + ...` converges in the p-adic numbers only when `x` is small enough, divisible by `p` (by 4 for prime 2). The function sums terms until they vanish at the working precision. The precision is capped at 2^62.

**How it fits:** It reverses [log](#log).

**Inputs:** `x`: a p-adic number with valuation at least 1 (at least 2 for prime 2). A zero needs the same bound.

**Result:** A unit. Its precision is the smaller of the input precision and the most that fits in 2^62.

**It fails when:** `x` is outside the range where the series converges.

**Method:** Sum the series `x^k / k!`.

**Sources:** Gouvea, F. Q. 1997 (read: none); Koblitz, N. 1984 (read: none); Robert, A. M. 2000 (read: none). Method: `docs/methods/logexp.md#exp`. Open gap: no source text was read.


### principal_unit

**In plain words:** Strips the power of `p` and the root-of-1 factor from a number, and leaves the part that is close to 1.

**More detail:** Every unit is a root of 1 times a number close to 1. The function divides the unit by its [teichmuller](#teichmuller) factor, which leaves the close-to-1 part. This part is what the series of [log](#log) needs.

**How it fits:** Call it before [log](#log) or [principal_root](#principal_root). It divides by the output of [teichmuller](#teichmuller).

**Inputs:** `x`: a p-adic number that is not zero.

**Result:** A number that is 1 modulo `p` (modulo 4 for prime 2).

**It fails when:** `x` is a zero.

**Method:** Divide by the Teichmuller factor of the unit.

**Sources:** Gouvea, F. Q. 1997 (read: none); Koblitz, N. 1984 (read: none); Robert, A. M. 2000 (read: none). Method: `docs/methods/logexp.md#principal_unit`. Open gap: no source text was read.


### unit_power

**In plain words:** Raises a number that is close to 1 to a p-adic power, not just a whole power.

**More detail:** For a number `x` close to 1, `x^a` makes sense for a p-adic `a`, because `x^k` varies smoothly with `k`. The function replaces `a` by a whole number that agrees with it to the needed digits, then uses fast powering. The result is exact to the stated precision.

**How it fits:** Use [pow](#pow) for a whole power. Make `x` with [principal_unit](#principal_unit).

**Inputs:** `x`: a unit that is 1 modulo `p` (modulo 4 for prime 2). `a`: a p-adic number with the same prime and valuation 0 or more.

**Result:** A p-adic number.

**It fails when:** `x` is not close to 1, `a` has a negative valuation, or the primes differ.

**Method:** Raise `x` to a whole power that agrees with `a` to the needed digits.

**Sources:** Gouvea, F. Q. 1997 (read: none); Koblitz, N. 1984 (read: none); Robert, A. M. 2000 (read: none). Method: `docs/methods/logexp.md#unit_power`. Open gap: no source text was read.


### principal_root

**In plain words:** Finds the n-th root of a number that is close to 1.

**More detail:** Taking the n-th root of a number `x` close to 1 is the same as raising it to `1/n`. The function finds the inverse of `n` modulo `p^precision` and raises `x` to it. This needs `n` to be a unit.

**How it fits:** Make `x` with [principal_unit](#principal_unit). Use [nth_root](#nth_root) for any number.

**Inputs:** `x`: a unit that is 1 modulo `p` (modulo 4 for prime 2). `n`: a whole number from 1 up, not divisible by `p`.

**Result:** The one root that is also close to 1.

**It fails when:** `x` is a zero or not close to 1, or `n` is 0 or divisible by `p`.

**Method:** Raise `x` to the inverse of `n` modulo `p^precision`.

**Sources:** Gouvea, F. Q. 1997 (read: none); Koblitz, N. 1984 (read: none); Robert, A. M. 2000 (read: none). Method: `docs/methods/logexp.md#principal_root`. Open gap: no source text was read.


### nth_root_count

**In plain words:** Counts how many n-th roots of 1 exist in the p-adic numbers.

**More detail:** The n-th roots of 1 form a cyclic group inside the p-adic numbers, and its size is the [greatest common divisor](https://en.wikipedia.org/wiki/Greatest_common_divisor) of `n` and `p - 1`. For prime 2, the count is 1. The answer is exact.

**How it fits:** It tells how many answers [nth_root](#nth_root) could choose from. [teichmuller](#teichmuller) gives one of these roots of 1.

**Inputs:** `p`: a prime up to 2^20. `n`: a whole number from 1 up, not divisible by `p`.

**Result:** A count. It is the greatest common divisor of `n` and `p - 1` (1 for prime 2).

**It fails when:** `p` is not prime or is above 2^20, or `n` is 0 or divisible by `p`.

**Method:** Compute the greatest common divisor.

**Sources:** Gouvea, F. Q. 1997 (read: none); Koblitz, N. 1984 (read: none); Robert, A. M. 2000 (read: none). Method: `docs/methods/logexp.md#nth_root_count`. Open gap: no source text was read.


### is_nth_power

**In plain words:** Tells you whether a number is an n-th power.

**More detail:** A number is an n-th power when `n` divides its valuation and the residue of its unit is an n-th power modulo `p`. The test is exact. It does not build the root.

**How it fits:** Call it before [nth_root](#nth_root). It is the general form of [is_square](#is_square).

**Inputs:** `x`: a p-adic number that is not zero. The prime is at most 2^20. `n`: a whole number from 1 up, not divisible by the prime.

**Result:** `true` or `false`.

**It fails when:** `x` is a zero, the prime is above 2^20, or `n` is 0 or divisible by the prime.

**Method:** Check that `n` divides the valuation and that the residue is an n-th power.

**Sources:** Gouvea, F. Q. 1997 (read: none); Koblitz, N. 1984 (read: none); Robert, A. M. 2000 (read: none). Method: `docs/methods/logexp.md#is_nth_power`. Open gap: no source text was read.


### nth_root

**In plain words:** Finds an n-th root of a number, when one exists.

**More detail:** The function takes the n-th root of the residue modulo `p` and lifts it with [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method). The valuation is divided by `n`. The result keeps the relative precision of `x`.

**How it fits:** Use [is_nth_power](#is_nth_power) first. Use [principal_root](#principal_root) when `x` is close to 1, or [sqrt](#sqrt) when `n` is 2.

**Inputs:** `x`: a p-adic number that is not zero, with a valuation that `n` divides. The prime is at most 2^20. `n`: a whole number from 1 up, not divisible by the prime.

**Result:** A root with the relative precision of `x`.

**It fails when:** `x` is a zero or not an n-th power, the prime is above 2^20, or `n` is 0 or divisible by the prime.

**Method:** Take the root of the residue, then lift it with Newton's method.

**Sources:** Gouvea, F. Q. 1997 (read: none); Koblitz, N. 1984 (read: none); Robert, A. M. 2000 (read: none). Method: `docs/methods/logexp.md#nth_root`. Open gap: no source text was read.


## Methods of the `Padic` type

A `Padic` value holds a prime, a valuation, a unit and a precision. These methods read or build one.

### new

**In plain words:** Builds a p-adic number when you already know its valuation, its unit and its precision.

**More detail:** The function checks that the unit has no factor of `p` and is below `p^precision`, then stores the three parts. It does no arithmetic.

**How it fits:** Use it when you already have the parts. Use [from_integer](#from_integer) for plain data.

**Inputs:** `p`: a prime. `val`: the power of `p`, from -2^30 to 2^30. `unit`: a whole number below `p^prec` that `p` does not divide (or 0 for a zero). `prec`: the digit count, `p^prec` at most 2^62.

**Result:** A p-adic number.

**It fails when:** `p` is not prime, `val` is out of range, `prec` does not fit `unit`, or `unit` is not below `p^prec` or is divisible by `p`.

**Method:** Check the inputs and store them.

**Sources:** no outside work; the definition is in the method section. Method: `docs/methods/padic.md#Padic::new`.


### zero

**In plain words:** Builds a zero that is known only up to a power of `p`, written `O(p^a)`.

**More detail:** A zero with precision is a number known only to be divisible by a power of `p`. Nothing else about it is known. The function stores it with no digits.

**How it fits:** Test for it with [is_zero](#is_zero). Use [from_integer](#from_integer) for an exact start.

**Inputs:** `p`: a prime. `absolute_precision`: a whole number from -2^30 to 2^30.

**Result:** A zero with that precision.

**It fails when:** `p` is not prime, or the precision is out of range.

**Method:** Store the zero with no digits.

**Sources:** no outside work; the definition is in the method section. Method: `docs/methods/padic.md#Padic::zero`.


### prime

**In plain words:** Reads the prime of a p-adic number.

**More detail:** The prime is part of the type, so every number carries it. All arithmetic needs both inputs to have the same prime. The function only reads it.

**How it fits:** Check it before [add](#add) or [mul](#mul) on numbers from different sources.

**Inputs:** None (called on a value).

**Result:** The prime `p`.

**It fails when:** It never fails.

**Method:** Return the stored prime.

**Sources:** no outside work; the definition is in the method section. Method: `docs/methods/padic.md#Padic accessors`.


### valuation

**In plain words:** Reads the power of `p` that stands in front of the digits. For a zero it gives the power of the error term.

**More detail:** The valuation is stored in normal form, so the unit has no factor of `p`. For a zero it is the power of the error term. The function only reads it.

**How it fits:** Use the function [valuation](#valuation) when you have a plain whole number. Use [unit](#unit) for the other part.

**Inputs:** None (called on a value).

**Result:** A whole number.

**It fails when:** It never fails.

**Method:** Return the stored valuation.

**Sources:** no outside work; the definition is in the method section. Method: `docs/methods/padic.md#Padic accessors`.


### unit

**In plain words:** Reads the digits of the number as one whole number, with no factor of `p`.

**More detail:** A p-adic number is stored as `p^valuation` times a unit. This method returns the unit. The function only reads it.

**How it fits:** Use [precision](#precision) and [absolute_precision](#absolute_precision) for the sizes. [digits](#digits) writes the unit in base `p`.

**Inputs:** None (called on a value).

**Result:** A whole number, or 0 for a zero.

**It fails when:** It never fails.

**Method:** Return the stored unit.

**Sources:** no outside work; the definition is in the method section. Method: `docs/methods/padic.md#Padic accessors`.


### precision

**In plain words:** Tells you how many digits are known. It is 0 for a zero.

**More detail:** The precision is the number of base-`p` digits of the unit that are known. It is also called the relative precision. A zero has none.

**How it fits:** Use [absolute_precision](#absolute_precision) for the position where the error starts. [mul](#mul) keeps the smaller one of two.

**Inputs:** None (called on a value).

**Result:** A count of digits.

**It fails when:** It never fails.

**Method:** Return the stored digit count.

**Sources:** no outside work; the definition is in the method section. Method: `docs/methods/padic.md#Padic accessors`.


### absolute_precision

**In plain words:** Tells you the power of `p` at which the number stops being known.

**More detail:** The number is known up to an error of `p^(valuation + precision)`, and this method gives that exponent. It is the value that [add](#add) compares. The function only adds two stored numbers.

**How it fits:** It is the sum of the stored valuation and [precision](#precision). [add](#add) keeps the smaller one.

**Inputs:** None (called on a value).

**Result:** A whole number: the valuation plus the precision.

**It fails when:** It never fails.

**Method:** Add the valuation and the digit count.

**Sources:** no outside work; the definition is in the method section. Method: `docs/methods/padic.md#Padic::absolute_precision`.


### is_zero

**In plain words:** Tells you whether the number is a zero (only known to be small).

**More detail:** The unit of a zero is stored as 0. The function checks that. A true answer does not mean the number is exactly 0, only that it is not known to be larger than its error.

**How it fits:** Use it after [sub](#sub) to test two numbers for equality. [zero](#zero) makes such a number.

**Inputs:** None (called on a value).

**Result:** `true` or `false`.

**It fails when:** It never fails.

**Method:** Check whether the unit is 0.

**Sources:** no outside work; the definition is in the method section. Method: `docs/methods/padic.md#Padic accessors`.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
