# @ricemath/padic, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-padic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-padic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-padic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-padic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-padic/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-padic/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-padic/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-padic/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#vb)

`ricemath-padic` is a library for a kind of number called a p-adic number. A p-adic number is a way to look at whole numbers and fractions through one prime number `p`. Two numbers are "close" when their difference is divisible by many factors of `p`. The library keeps an exact count of the digits that you know, so the answer never claims more than the data supports. People use it in number theory and computer algebra. Example: you want a square root of 2 that works modulo 7, then modulo 49, then modulo 343. The library finds the root 3 modulo 7 and improves it to as many digits as you ask for. All results are exact.

This package is the JavaScript and TypeScript form of the library. It has types for TypeScript. Every number comes from a packaged WebAssembly file named `padic.wasm`. The JavaScript wrapper (`padic.js`) calculates nothing.

## Install

```sh
npm install @ricemath/padic
```

- Version 0.1.1 is on npm (released 2026-12-11).
- Use Node 22 or later, or a browser that runs WebAssembly. The package has no dependencies.
- The package is an ES module only. Use `import`, not `require`.
- The file `padic.d.ts` holds the types for TypeScript.

```js
import { load, PadicError, STATUS } from '@ricemath/padic';
```

## Quick start

A complete program for Node. It gets a result, then it shows an error.

```js
import { load, PadicError } from '@ricemath/padic';

const { f64 } = await load(); // no argument: loads the packaged padic.wasm
const show = value => JSON.stringify(value, (_, v) => typeof v === 'bigint' ? v.toString() : v);
const x = f64.fromRational(7n, 1n, 3n, 5);
console.log(show(x)); // {"p":"7","unit":"11205","val":0,"prec":5}
console.log(show(f64.digits(x))); // ["5","4","4","4","4"]
console.log(f64.valuation(7n, 16807n)); // 5
try {
  f64.fromInteger(4n, 1n, 4); // 4 is not a prime
} catch (e) {
  if (!(e instanceof PadicError)) throw e;
  console.log(e.status, e.code, e.reason); // 257 invalid_input must be a prime
}
```

The same call in a browser. `load()` with no argument looks for `padic.wasm` next to `padic.js` and fetches it.
A bundler can move the file. In that case, fetch the file yourself and pass the bytes, or pass a compiled `WebAssembly.Module`.

```js
import { load } from '@ricemath/padic';

const bytes = await (await fetch(new URL('./padic.wasm', import.meta.url))).arrayBuffer();
const { f64 } = await load(bytes); // or: await load(await WebAssembly.compile(bytes))
console.log(f64.valuation(7n, 98n)); // 2
```

## Functions

Call each function on the `f64` object that `load()` returns.
Each example below assumes these two lines at the top of the program:

```js
const { f64 } = await load();
const show = value => JSON.stringify(value, (_, v) => typeof v === 'bigint' ? v.toString() : v);
```

Each example block has the printed result in the block after it.
The words "prime", "valuation", "unit" and "precision" are explained in the plain description above and in the sections below.
This binding has one number format: exact integers. It has no single precision.

| Function | What it does |
|---|---|
| [`valuation`](#valuation) | Tells you how many times your prime divides a whole number. |
| [`rationalValuation`](#rationalvaluation) | Tells you how many times your prime divides a fraction. |
| [`factorialValuation`](#factorialvaluation) | Tells you how many times your prime divides `n!` (1 x 2 x ... x n). |
| [`binomialValuation`](#binomialvaluation) | Tells you how many times your prime divides "n choose k", the number of ways to pick `k` items from `n`. |
| [`padicAbs`](#padicabs) | Tells you how "big" a fraction is when you look at it through your prime. |
| [`fromInteger`](#frominteger) | Turns a whole number into a p-adic number. |
| [`fromRational`](#fromrational) | Turns a fraction into a p-adic number. |
| [`teichmuller`](#teichmuller) | Gives the "cleanest" p-adic number that has the same last digit as `a`. |
| [`fromDigits`](#fromdigits) | Builds a p-adic number from its digits, lowest digit first. |
| [`add`](#add) | Adds two p-adic numbers. |
| [`sub`](#sub) | Subtracts one p-adic number from another. |
| [`neg`](#neg) | Flips the sign of a p-adic number. |
| [`mul`](#mul) | Multiplies two p-adic numbers. |
| [`div`](#div) | Divides one p-adic number by another. |
| [`inverse`](#inverse) | Gives `1 / x`. |
| [`pow`](#pow) | Raises a p-adic number to a whole power. |
| [`digits`](#digits) | Writes the digits of a p-adic number into your list, lowest digit first. |
| [`toRational`](#torational) | Finds the small fraction that a p-adic number stands for. |
| [`mahlerCoefficients`](#mahlercoefficients) | Turns a list of sample values `f(0), f(1), ...` into the Mahler coefficients, which describe a function on whole numbers. |
| [`mahlerValues`](#mahlervalues) | Does the reverse of `mahler_coefficients`: it turns the coefficients back into the sample values. |
| [`moritaGamma`](#moritagamma) | Gives Morita's p-adic gamma function, a smooth stand-in for the factorial on p-adic numbers. |
| [`factorialUnit`](#factorialunit) | Gives `n!` with all factors of `p` removed. |
| [`factorialPadic`](#factorialpadic) | Gives `n!` as a p-adic number, with both the power of `p` and the digits. |
| [`binomialPadic`](#binomialpadic) | Gives "n choose k" as a p-adic number. |
| [`rootsModP`](#rootsmodp) | Finds every whole number from 0 to `p - 1` that makes the polynomial divisible by `p`. |
| [`henselLift`](#hensellift) | Improves one known root modulo `p` to many digits. |
| [`henselLiftGeneral`](#henselliftgeneral) | Improves a root even when the polynomial is flat at the starting point, if the start is close enough. |
| [`simpleRoots`](#simpleroots) | Finds every simple root in the p-adic whole numbers, with many digits. |
| [`newtonPolygon`](#newtonpolygon) | Draws the "Newton polygon" of a polynomial: a lower outline that shows how big the roots are. |
| [`rootValuations`](#rootvaluations) | Tells you the sizes of the roots of a polynomial without finding them. |
| [`rootsInZp`](#rootsinzp) | Finds every root in the p-adic whole numbers, even double roots. |
| [`sqrt`](#sqrt) | Finds a square root of a p-adic number, if one exists. |
| [`isSquare`](#issquare) | Tells you whether a p-adic number has a square root. |
| [`hilbertSymbol`](#hilbertsymbol) | Gives the Hilbert symbol of two numbers: `1` if `a x^2 + b y^2 = 1` can be solved, `-1` if not. |
| [`squareClass`](#squareclass) | Sorts a number into its "square class": two numbers share a class when one is the other times a square. |
| [`formDiscriminant`](#formdiscriminant) | Gives the square class of the product of the numbers on the diagonal of a quadratic form. |
| [`hasseInvariant`](#hasseinvariant) | Gives a sign that, with the discriminant, tells quadratic forms apart. |
| [`isIsotropic`](#isisotropic) | Tells you whether a quadratic form can be zero for some input that is not all zeros. |
| [`log`](#log) | Gives the p-adic logarithm of a number. |
| [`exp`](#exp) | Gives the p-adic exponential of a number that is small enough to converge. |
| [`principalUnit`](#principalunit) | Strips the power of `p` and the root-of-1 factor from a number, and leaves the part that is close to 1. |
| [`unitPower`](#unitpower) | Raises a number that is close to 1 to a p-adic power, not just a whole power. |
| [`principalRoot`](#principalroot) | Finds the n-th root of a number that is close to 1. |
| [`nthRootCount`](#nthrootcount) | Counts how many n-th roots of 1 exist in the p-adic numbers. |
| [`isNthPower`](#isnthpower) | Tells you whether a number is an n-th power. |
| [`nthRoot`](#nthroot) | Finds an n-th root of a number, when one exists. |
| [`new`](#new), [`zero`](#zero) | Reserved. They throw `bad_call`. |
| [`call(name, args)`](#call) | Call a module function by its snake_case name. See the section below. |

#### Size of a number

### `valuation`

- **In plain words:** Tells you how many times your prime divides a whole number. Use it when you want to know how "p-heavy" a number is.
- **Call:** `f64.valuation(p, n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `bigint` | none | the prime | a prime number, up to 2^64. |
  | `n` | `bigint` | none | the whole number | a whole number, not zero (up to 128 bits). |

- **Result:** `number`; unit: count of factors of p. A count of factors, 0 or more.
- **Errors:** throws `PadicError` when `p` is not prime, or `n` is 0 (a count would never end). Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  console.log(show(f64.valuation(7n, 98n)));
  ```

  ```text
  2
  ```

- **Method:** Divide `n` by `p` again and again and count the divisions.
- **Valuation of a p-adic number:** Reads the power of `p` that stands in front of the digits. For a zero it gives the power of the error term. In JavaScript, read the `val` field of the number.

### `rationalValuation`

- **In plain words:** Tells you how many times your prime divides a fraction. A negative answer means the prime divides the bottom part more often.
- **Call:** `f64.rationalValuation(p, num, den)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `bigint` | none | the prime | a prime. |
  | `num` | `bigint` | none | top of the fraction | whole numbers, the top and the bottom of the fraction. Neither may be 0. |
  | `den` | `bigint` | none | bottom of the fraction | whole numbers, the top and the bottom of the fraction. Neither may be 0. |

- **Result:** `number`; unit: power of p. A whole number, positive, zero or negative.
- **Errors:** throws `PadicError` when `p` is not prime, `den` is 0, or `num` is 0. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  console.log(show(f64.rationalValuation(7n, 5n, 49n)));
  ```

  ```text
  -2
  ```

- **Method:** Count the factors of `p` in `num` and subtract the count for `den`.

### `factorialValuation`

- **In plain words:** Tells you how many times your prime divides `n!` (1 x 2 x ... x n). You get the answer without building the huge product.
- **Call:** `f64.factorialValuation(p, n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `bigint` | none | the prime | a prime. |
  | `n` | `bigint` | none | the whole number | a whole number from 0 up to 2^64 - 1. |

- **Result:** `bigint`; unit: count of factors of p. A count of factors, 0 or more.
- **Errors:** throws `PadicError` when `p` is not prime. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  console.log(show(f64.factorialValuation(7n, 100n)));
  ```

  ```text
  "16"
  ```

- **Method:** Add `n/p`, `n/p^2`, `n/p^3` and so on, each rounded down (Legendre's formula).

### `binomialValuation`

- **In plain words:** Tells you how many times your prime divides "n choose k", the number of ways to pick `k` items from `n`.
- **Call:** `f64.binomialValuation(p, n, k)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `bigint` | none | the prime | a prime. |
  | `n` | `bigint` | none | the whole number | whole numbers with `k` not larger than `n`. |
  | `k` | `bigint` | none | the lower number of the pair | whole numbers with `k` not larger than `n`. |

- **Result:** `bigint`; unit: count of factors of p. A count of factors, 0 or more.
- **Errors:** throws `PadicError` when `p` is not prime, or `k` is larger than `n`. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  console.log(show(f64.binomialValuation(7n, 100n, 50n)));
  ```

  ```text
  "0"
  ```

- **Method:** Take the count for `n!` and subtract the counts for `k!` and `(n-k)!`.

### `padicAbs`

- **In plain words:** Tells you how "big" a fraction is when you look at it through your prime. A number with many factors of `p` counts as small.
- **Call:** `f64.padicAbs(p, num, den)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `bigint` | none | the prime | a prime. |
  | `num` | `bigint` | none | top of the fraction | whole numbers, the top and bottom of the fraction. `den` may not be 0. |
  | `den` | `bigint` | none | bottom of the fraction | whole numbers, the top and bottom of the fraction. `den` may not be 0. |

- **Result:** `[bigint, bigint]` pair (top, bottom); unit: none (exact fraction). An exact fraction `(top, bottom)`. Zero gives `(0, 1)`.
- **Errors:** throws `PadicError` when `p` is not prime, `den` is 0, or the answer does not fit in 128 bits. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  console.log(show(f64.padicAbs(7n, 49n, 3n)));
  ```

  ```text
  ["1","49"]
  ```

- **Method:** Find the valuation `v` and return `p` to the power `-v` as a fraction.

#### Making p-adic numbers

### `fromInteger`

- **In plain words:** Turns a whole number into a p-adic number. Use it to enter your data.
- **Call:** `f64.fromInteger(p, n, prec)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `bigint` | none | the prime | a prime. |
  | `n` | `bigint` | none | the whole number | a whole number (128 bits). |
  | `prec` | `number` | base-p digits | how many base-p digits to keep | how many base-`p` digits to keep, at least 1, and `p^prec` at most 2^62. |

- **Result:** Padic object `{ p, unit, val, prec }`; unit: none. A p-adic number. The number 0 gives a zero with the stated precision. Fields: `p` (the prime, `bigint`), `unit` (the unit part, `bigint`), `val` (power of p, `number`), `prec` (digits known, `number`).
- **Errors:** throws `PadicError` when `p` is not prime, `prec` is 0, or `p^prec` is more than 2^62. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  console.log(show(f64.fromInteger(7n, 100n, 4)));
  ```

  ```text
  {"p":"7","unit":"100","val":0,"prec":4}
  ```

- **Method:** Reduce `n` modulo `p^prec` and store the digits.

### `fromRational`

- **In plain words:** Turns a fraction into a p-adic number. Use it when your data is a fraction such as 3/7.
- **Call:** `f64.fromRational(p, num, den, prec)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `bigint` | none | the prime | a prime. |
  | `num` | `bigint` | none | top of the fraction | whole numbers, the top and bottom. `den` may not be 0. |
  | `den` | `bigint` | none | bottom of the fraction | whole numbers, the top and bottom. `den` may not be 0. |
  | `prec` | `number` | base-p digits | how many base-p digits to keep | digits to keep, at least 1, `p^prec` at most 2^62. |

- **Result:** Padic object `{ p, unit, val, prec }`; unit: none. A p-adic number. Fields: `p` (the prime, `bigint`), `unit` (the unit part, `bigint`), `val` (power of p, `number`), `prec` (digits known, `number`).
- **Errors:** throws `PadicError` when `p` is not prime, `den` is 0, `prec` is 0, or `p^prec` is more than 2^62. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  console.log(show(f64.fromRational(7n, 1n, 3n, 5)));
  ```

  ```text
  {"p":"7","unit":"11205","val":0,"prec":5}
  ```

- **Method:** Divide `num` by `den` using exact modular arithmetic.

### `teichmuller`

- **In plain words:** Gives the "cleanest" p-adic number that has the same last digit as `a`. Use it when you need a root of 1 that matches a residue.
- **Call:** `f64.teichmuller(p, a, prec)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `bigint` | none | the prime | a prime. |
  | `a` | `bigint` | none | the first p-adic number or whole number | a whole number from 0 to `p - 1`. |
  | `prec` | `number` | base-p digits | how many base-p digits to keep | digits to keep, at least 1, `p^prec` at most 2^62. |

- **Result:** Padic object `{ p, unit, val, prec }`; unit: none. A p-adic number. Input 0 gives a zero. Fields: `p` (the prime, `bigint`), `unit` (the unit part, `bigint`), `val` (power of p, `number`), `prec` (digits known, `number`).
- **Errors:** throws `PadicError` when `p` is not prime, `a` is `p` or more, `prec` is 0, or `p^prec` is more than 2^62. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  console.log(show(f64.teichmuller(7n, 3n, 4)));
  ```

  ```text
  {"p":"7","unit":"1354","val":0,"prec":4}
  ```

- **Method:** Raise `a` to the power `p` again and again until the digits stop changing.

### `fromDigits`

- **In plain words:** Builds a p-adic number from its digits, lowest digit first.
- **Call:** `f64.fromDigits(p, val, digits)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `bigint` | none | the prime | a prime. |
  | `val` | `number` | power of p | power of p in front of the digits | the power of `p` of the first digit, from -2^30 to 2^30. |
  | `digits` | `readonly bigint[]` | base-p digits | the digits, lowest first | a list of 1 or more digits, each below `p`, with `p^length` at most 2^62. |

- **Result:** Padic object `{ p, unit, val, prec }`; unit: none. A p-adic number. Fields: `p` (the prime, `bigint`), `unit` (the unit part, `bigint`), `val` (power of p, `number`), `prec` (digits known, `number`).
- **Errors:** throws `PadicError` when `p` is not prime, `val` is out of range, `digits` is empty, a digit is `p` or more, or there are too many digits. It also fails when the final power is out of range. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  console.log(show(f64.fromDigits(7n, 0, [3n, 2n, 1n])));
  ```

  ```text
  {"p":"7","unit":"66","val":0,"prec":3}
  ```

- **Method:** Sum `digit[i] x p^i`, multiply by `p^val` and store the result in normal form.

#### Arithmetic

### `add`

- **In plain words:** Adds two p-adic numbers. The answer is only as exact as the less exact input.
- **Call:** `f64.add(a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `Padic` | none | the first p-adic number or whole number | p-adic numbers with the same prime. |
  | `b` | `Padic` | none | the second p-adic number | p-adic numbers with the same prime. |

- **Result:** Padic object `{ p, unit, val, prec }`; unit: none. The sum. It keeps the smaller absolute precision. Fields: `p` (the prime, `bigint`), `unit` (the unit part, `bigint`), `val` (power of p, `number`), `prec` (digits known, `number`).
- **Errors:** throws `PadicError` when The primes differ, or the result power is out of range (beyond 2^30). Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  const x = f64.fromRational(7n, 1n, 3n, 5);
  const y = f64.fromInteger(7n, 10n, 5);
  console.log(show(f64.add(x, y)));
  ```

  ```text
  {"p":"7","unit":"11215","val":0,"prec":5}
  ```

- **Method:** Add the aligned digits and cut to the smaller precision.

### `sub`

- **In plain words:** Subtracts one p-adic number from another. A zero answer means only that the two agree to their precision.
- **Call:** `f64.sub(a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `Padic` | none | the first p-adic number or whole number | p-adic numbers with the same prime. |
  | `b` | `Padic` | none | the second p-adic number | p-adic numbers with the same prime. |

- **Result:** Padic object `{ p, unit, val, prec }`; unit: none. The difference. It keeps the smaller absolute precision. Fields: `p` (the prime, `bigint`), `unit` (the unit part, `bigint`), `val` (power of p, `number`), `prec` (digits known, `number`).
- **Errors:** throws `PadicError` when The primes differ, or the result power is out of range. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  const x = f64.fromRational(7n, 1n, 3n, 5);
  const y = f64.fromInteger(7n, 10n, 5);
  console.log(show(f64.sub(x, y)));
  ```

  ```text
  {"p":"7","unit":"11195","val":0,"prec":5}
  ```

- **Method:** Add `a` and the negation of `b`.

### `neg`

- **In plain words:** Flips the sign of a p-adic number.
- **Call:** `f64.neg(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Padic` | none | the p-adic number | a p-adic number. |

- **Result:** Padic object `{ p, unit, val, prec }`; unit: none. The negative of `x`, with the same precision. Fields: `p` (the prime, `bigint`), `unit` (the unit part, `bigint`), `val` (power of p, `number`), `prec` (digits known, `number`).
- **Errors:** none. This function never throws `PadicError` for a valid argument.
- **Example:**

  ```js
  const x = f64.fromRational(7n, 1n, 3n, 5);
  console.log(show(f64.neg(x)));
  ```

  ```text
  {"p":"7","unit":"5602","val":0,"prec":5}
  ```

- **Method:** Subtract the unit from `p^precision` and keep the valuation.

### `mul`

- **In plain words:** Multiplies two p-adic numbers.
- **Call:** `f64.mul(a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `Padic` | none | the first p-adic number or whole number | p-adic numbers with the same prime. |
  | `b` | `Padic` | none | the second p-adic number | p-adic numbers with the same prime. |

- **Result:** Padic object `{ p, unit, val, prec }`; unit: none. The product. It keeps the smaller relative precision (number of good digits). Fields: `p` (the prime, `bigint`), `unit` (the unit part, `bigint`), `val` (power of p, `number`), `prec` (digits known, `number`).
- **Errors:** throws `PadicError` when The primes differ, or the result power is out of range. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  const x = f64.fromRational(7n, 1n, 3n, 5);
  const y = f64.fromInteger(7n, 10n, 5);
  console.log(show(f64.mul(x, y)));
  ```

  ```text
  {"p":"7","unit":"11208","val":0,"prec":5}
  ```

- **Method:** Multiply the units, add the valuations and cut to the smaller precision.

### `div`

- **In plain words:** Divides one p-adic number by another.
- **Call:** `f64.div(a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `Padic` | none | the first p-adic number or whole number | p-adic numbers with the same prime. `b` may not be a zero. |
  | `b` | `Padic` | none | the second p-adic number | p-adic numbers with the same prime. `b` may not be a zero. |

- **Result:** Padic object `{ p, unit, val, prec }`; unit: none. The quotient. It keeps the smaller relative precision. Fields: `p` (the prime, `bigint`), `unit` (the unit part, `bigint`), `val` (power of p, `number`), `prec` (digits known, `number`).
- **Errors:** throws `PadicError` when The primes differ, `b` is a zero, or the result power is out of range. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  const x = f64.fromRational(7n, 1n, 3n, 5);
  const y = f64.fromInteger(7n, 10n, 5);
  console.log(show(f64.div(x, y)));
  ```

  ```text
  {"p":"7","unit":"9524","val":0,"prec":5}
  ```

- **Method:** Multiply `a` by the inverse of the unit of `b`.

### `inverse`

- **In plain words:** Gives `1 / x`. Use it when you need to divide by `x` later.
- **Call:** `f64.inverse(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Padic` | none | the p-adic number | a p-adic number that is not zero. |

- **Result:** Padic object `{ p, unit, val, prec }`; unit: none. The inverse, with the same relative precision. Fields: `p` (the prime, `bigint`), `unit` (the unit part, `bigint`), `val` (power of p, `number`), `prec` (digits known, `number`).
- **Errors:** throws `PadicError` when `x` is a zero. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  const x = f64.fromRational(7n, 1n, 3n, 5);
  console.log(show(f64.inverse(x)));
  ```

  ```text
  {"p":"7","unit":"3","val":0,"prec":5}
  ```

- **Method:** Invert the unit modulo `p^precision` and negate the valuation.

### `pow`

- **In plain words:** Raises a p-adic number to a whole power. A negative power divides.
- **Call:** `f64.pow(x, e)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Padic` | none | the p-adic number | a p-adic number. |
  | `e` | `bigint` | none | the exponent | a whole number (64 bits), positive, zero or negative. |

- **Result:** Padic object `{ p, unit, val, prec }`; unit: none. `x` to the power `e`, with the same relative precision. Fields: `p` (the prime, `bigint`), `unit` (the unit part, `bigint`), `val` (power of p, `number`), `prec` (digits known, `number`).
- **Errors:** throws `PadicError` when `x` is a zero and `e` is 0 or less, or the result power is out of range. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  const x = f64.fromRational(7n, 1n, 3n, 5);
  console.log(show(f64.pow(x, 3n)));
  ```

  ```text
  {"p":"7","unit":"1245","val":0,"prec":5}
  ```

- **Method:** Repeated squaring modulo `p^precision`.

#### Digits and fractions

### `digits`

- **In plain words:** Writes the digits of a p-adic number into your list, lowest digit first.
- **Call:** `f64.digits(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Padic` | none | the p-adic number | a p-adic number. |

- **Result:** array of `bigint`; unit: base-p digits. The count of digits written. A zero writes none.
- **Errors:** throws `PadicError` when `out` is too short. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  const x = f64.fromRational(7n, 1n, 3n, 5);
  console.log(show(f64.digits(x)));
  ```

  ```text
  ["5","4","4","4","4"]
  ```

- **Method:** Read the unit in base `p`.

### `toRational`

- **In plain words:** Finds the small fraction that a p-adic number stands for. Use it to get a readable answer back.
- **Call:** `f64.toRational(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Padic` | none | the p-adic number | a p-adic number with enough digits to hold the fraction. |

- **Result:** `[bigint, bigint]` pair (top, bottom); unit: none. A pair `(top, bottom)` with the bottom above 0.
- **Errors:** throws `PadicError` when No small enough fraction fits the digits, or the numbers do not fit 128 bits. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  const x = f64.fromRational(7n, 1n, 3n, 5);
  console.log(show(f64.toRational(x)));
  ```

  ```text
  ["1","3"]
  ```

- **Method:** Rational reconstruction: find the fraction whose parts are at most the square root of half the modulus.

### `mahlerCoefficients`

- **In plain words:** Turns a list of sample values `f(0), f(1), ...` into the Mahler coefficients, which describe a function on whole numbers.
- **Call:** `f64.mahlerCoefficients(values)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `values` | `readonly Padic[]` | none | the p-adic numbers | 1 to 64 p-adic numbers with one prime. |

- **Result:** array of Padic objects; unit: none. The count written (same as the input length). Fields: `p` (the prime, `bigint`), `unit` (the unit part, `bigint`), `val` (power of p, `number`), `prec` (digits known, `number`).
- **Errors:** throws `PadicError` when `values` is empty, longer than 64, or mixes primes; `out` is too short; or a step overflows the power range. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  const v = [0n, 1n, 4n].map(n => f64.fromInteger(5n, n, 4));
  console.log(show(f64.mahlerCoefficients(v)));
  ```

  ```text
  [{"p":"5","unit":"0","val":4,"prec":0},{"p":"5","unit":"1","val":0,"prec":4},{"p":"5","unit":"2","val":0,"prec":4}]
  ```

- **Method:** Take repeated forward differences.

### `mahlerValues`

- **In plain words:** Does the reverse of `mahler_coefficients`: it turns the coefficients back into the sample values.
- **Call:** `f64.mahlerValues(coeffs)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coeffs` | `readonly Padic[]` | none | polynomial coefficients, constant term first | 1 to 64 p-adic numbers with one prime. |

- **Result:** array of Padic objects; unit: none. The count written. Fields: `p` (the prime, `bigint`), `unit` (the unit part, `bigint`), `val` (power of p, `number`), `prec` (digits known, `number`).
- **Errors:** throws `PadicError` when `coeffs` is empty, longer than 64, or mixes primes; `out` is too short; or a step overflows. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  const v = [0n, 1n, 4n].map(n => f64.fromInteger(5n, n, 4));
  console.log(show(f64.mahlerValues(f64.mahlerCoefficients(v))));
  ```

  ```text
  [{"p":"5","unit":"0","val":4,"prec":0},{"p":"5","unit":"1","val":0,"prec":4},{"p":"5","unit":"4","val":0,"prec":4}]
  ```

- **Method:** Sum with binomial weights, in place.

#### Special functions

### `moritaGamma`

- **In plain words:** Gives Morita's p-adic gamma function, a smooth stand-in for the factorial on p-adic numbers. It is not the usual gamma function.
- **Call:** `f64.moritaGamma(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Padic` | none | the p-adic number | a p-adic number with a prime up to 2^20, a valuation of 0 or more, and an absolute precision of at least 1. |

- **Result:** Padic object `{ p, unit, val, prec }`; unit: none. A unit (valuation 0). Its precision is capped near 2^20 residues. Fields: `p` (the prime, `bigint`), `unit` (the unit part, `bigint`), `val` (power of p, `number`), `prec` (digits known, `number`).
- **Errors:** throws `PadicError` when The prime is above 2^20, the valuation is negative, or the absolute precision is below 1. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  const x = f64.fromInteger(7n, 5n, 4);
  console.log(show(f64.moritaGamma(x)));
  ```

  ```text
  {"p":"7","unit":"2377","val":0,"prec":4}
  ```

- **Method:** Multiply the integers below `n` that `p` does not divide, with a sign, and extend by continuity.

### `factorialUnit`

- **In plain words:** Gives `n!` with all factors of `p` removed. Use it when only the part that `p` does not divide matters.
- **Call:** `f64.factorialUnit(p, n, prec)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `bigint` | none | the prime | a prime up to 2^20. |
  | `n` | `bigint` | none | the whole number | a whole number up to 2^64 - 1. |
  | `prec` | `number` | base-p digits | how many base-p digits to keep | digits, at least 1, with `p^prec` at most 2^20. |

- **Result:** Padic object `{ p, unit, val, prec }`; unit: none. A p-adic number with valuation 0 and precision `prec`. Fields: `p` (the prime, `bigint`), `unit` (the unit part, `bigint`), `val` (power of p, `number`), `prec` (digits known, `number`).
- **Errors:** throws `PadicError` when `p` is not prime or is above 2^20, or `prec` is out of range. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  console.log(show(f64.factorialUnit(7n, 10n, 3)));
  ```

  ```text
  {"p":"7","unit":"127","val":0,"prec":3}
  ```

- **Method:** Multiply complete blocks of residues modulo `p^prec` and recurse on `n/p`.

### `factorialPadic`

- **In plain words:** Gives `n!` as a p-adic number, with both the power of `p` and the digits.
- **Call:** `f64.factorialPadic(p, n, prec)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `bigint` | none | the prime | a prime up to 2^20. |
  | `n` | `bigint` | none | the whole number | a whole number. |
  | `prec` | `number` | base-p digits | how many base-p digits to keep | digits, at least 1, with `p^prec` at most 2^20. |

- **Result:** Padic object `{ p, unit, val, prec }`; unit: none. A p-adic number with precision `prec`. Fields: `p` (the prime, `bigint`), `unit` (the unit part, `bigint`), `val` (power of p, `number`), `prec` (digits known, `number`).
- **Errors:** throws `PadicError` when `p` or `prec` is out of range, or the power of `p` in `n!` is above 2^30. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  console.log(show(f64.factorialPadic(7n, 10n, 3)));
  ```

  ```text
  {"p":"7","unit":"127","val":1,"prec":3}
  ```

- **Method:** Use Legendre's formula for the power and `factorial_unit` for the digits.

### `binomialPadic`

- **In plain words:** Gives "n choose k" as a p-adic number.
- **Call:** `f64.binomialPadic(p, n, k, prec)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `bigint` | none | the prime | a prime up to 2^20. |
  | `n` | `bigint` | none | the whole number | whole numbers with `k` not above `n`. |
  | `k` | `bigint` | none | the lower number of the pair | whole numbers with `k` not above `n`. |
  | `prec` | `number` | base-p digits | how many base-p digits to keep | digits, at least 1, with `p^prec` at most 2^20. |

- **Result:** Padic object `{ p, unit, val, prec }`; unit: none. A p-adic number with precision `prec`. Fields: `p` (the prime, `bigint`), `unit` (the unit part, `bigint`), `val` (power of p, `number`), `prec` (digits known, `number`).
- **Errors:** throws `PadicError` when `p` or `prec` is out of range, `k` is above `n`, or the power of `p` is above 2^30. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  console.log(show(f64.binomialPadic(7n, 10n, 3n, 3)));
  ```

  ```text
  {"p":"7","unit":"120","val":0,"prec":3}
  ```

- **Method:** Divide the factorial units and use the binomial valuation.

#### Polynomial roots

### `rootsModP`

- **In plain words:** Finds every whole number from 0 to `p - 1` that makes the polynomial divisible by `p`. These are the starting points for exact roots.
- **Call:** `f64.rootsModP(p, coeffs)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `bigint` | none | the prime | a prime up to 2^20. |
  | `coeffs` | `readonly bigint[]` | none | polynomial coefficients, constant term first | 1 to 33 whole numbers (64 bits). |

- **Result:** array of `bigint`; unit: residues modulo p. The count of roots, listed once each in rising order.
- **Errors:** throws `PadicError` when `p` is out of range, `coeffs` is empty or too long, `out` is too short, or every coefficient is divisible by `p`. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  console.log(show(f64.rootsModP(7n, [-2n, 0n, 1n])));
  ```

  ```text
  ["3","4"]
  ```

- **Method:** Test every residue.

### `henselLift`

- **In plain words:** Improves one known root modulo `p` to many digits. Use it when the root is simple (the polynomial is not flat there).
- **Call:** `f64.henselLift(p, a0, prec, coeffs)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `bigint` | none | the prime | a prime. |
  | `a0` | `bigint` | none | the known start value | the known root, below `p`. |
  | `prec` | `number` | base-p digits | how many base-p digits to keep | digits, at least 1, `p^prec` at most 2^62. |
  | `coeffs` | `readonly bigint[]` | none | polynomial coefficients, constant term first | 1 to 33 whole numbers. |

- **Result:** Padic object `{ p, unit, val, prec }`; unit: none. A p-adic number with absolute precision `prec`. Fields: `p` (the prime, `bigint`), `unit` (the unit part, `bigint`), `val` (power of p, `number`), `prec` (digits known, `number`).
- **Errors:** throws `PadicError` when `p` is not prime, `coeffs` has a bad length, `a0` is `p` or more, `prec` is out of range, or `a0` is not a simple root. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  console.log(show(f64.henselLift(7n, 3n, 4, [-2n, 0n, 1n])));
  ```

  ```text
  {"p":"7","unit":"2166","val":0,"prec":4}
  ```

- **Method:** Newton's method modulo `p^prec`.

### `henselLiftGeneral`

- **In plain words:** Improves a root even when the polynomial is flat at the starting point, if the start is close enough.
- **Call:** `f64.henselLiftGeneral(p, a0, k, prec, coeffs)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `bigint` | none | the prime | a prime. |
  | `a0` | `bigint` | none | the known start value | a start below `p^k`. |
  | `k` | `number` | none | the lower number of the pair | the digits of `a0`, with `p^k` at most 2^62. |
  | `prec` | `number` | base-p digits | how many base-p digits to keep | digits, at least 1. |
  | `coeffs` | `readonly bigint[]` | none | polynomial coefficients, constant term first | 1 to 33 whole numbers. |

- **Result:** Padic object `{ p, unit, val, prec }`; unit: none. A p-adic number with absolute precision `prec`. Fields: `p` (the prime, `bigint`), `unit` (the unit part, `bigint`), `val` (power of p, `number`), `prec` (digits known, `number`).
- **Errors:** throws `PadicError` when An input is out of range, the derivative is 0, the start is not close enough to a root, or the work modulus is above 2^62. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  console.log(show(f64.henselLiftGeneral(7n, 3n, 1, 4, [-2n, 0n, 1n])));
  ```

  ```text
  {"p":"7","unit":"2166","val":0,"prec":4}
  ```

- **Method:** Newton's method after dividing out the power of `p` of the derivative.

### `simpleRoots`

- **In plain words:** Finds every simple root in the p-adic whole numbers, with many digits.
- **Call:** `f64.simpleRoots(p, prec, coeffs)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `bigint` | none | the prime | a prime up to 2^20. |
  | `prec` | `number` | base-p digits | how many base-p digits to keep | digits, at least 1, `p^prec` at most 2^62. |
  | `coeffs` | `readonly bigint[]` | none | polynomial coefficients, constant term first | 1 to 33 whole numbers. |

- **Result:** array of Padic objects; unit: none. The count of roots, in order modulo `p`. Double roots are skipped. Fields: `p` (the prime, `bigint`), `unit` (the unit part, `bigint`), `val` (power of p, `number`), `prec` (digits known, `number`).
- **Errors:** throws `PadicError` when An input is out of range, or every coefficient is divisible by `p`. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  console.log(show(f64.simpleRoots(7n, 4, [-2n, 0n, 1n])));
  ```

  ```text
  [{"p":"7","unit":"2166","val":0,"prec":4},{"p":"7","unit":"235","val":0,"prec":4}]
  ```

- **Method:** Find roots modulo `p` and lift each with Newton's method.

### `newtonPolygon`

- **In plain words:** Draws the "Newton polygon" of a polynomial: a lower outline that shows how big the roots are.
- **Call:** `f64.newtonPolygon(p, coeffs)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `bigint` | none | the prime | a prime. |
  | `coeffs` | `readonly bigint[]` | none | polynomial coefficients, constant term first | 1 to 33 whole numbers, not all 0. |

- **Result:** array of `{ degree, valuation }` objects; unit: none. The count of corner points written. Each is a pair (index, valuation). Fields: `degree` (`number`, the index of the corner) and `valuation` (`number`, power of p).
- **Errors:** throws `PadicError` when `p` is not prime, `coeffs` is empty, too long or all zero, or `out` is too short. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  console.log(show(f64.newtonPolygon(3n, [9n, 3n, 1n])));
  ```

  ```text
  [{"degree":0,"valuation":2},{"degree":2,"valuation":0}]
  ```

- **Method:** Take the lower convex hull of the points (index, valuation of the coefficient).

### `rootValuations`

- **In plain words:** Tells you the sizes of the roots of a polynomial without finding them.
- **Call:** `f64.rootValuations(p, coeffs)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `bigint` | none | the prime | a prime. |
  | `coeffs` | `readonly bigint[]` | none | polynomial coefficients, constant term first | 1 to 33 whole numbers, not all 0. |

- **Result:** array of `{ numerator, denominator, multiplicity }` objects; unit: none. The count of triples (top, bottom, count): a size as a fraction and how many roots have it. Fields: `numerator` and `denominator` (`bigint`, the size of the roots as a fraction) and `multiplicity` (`number`, how many roots have this size).
- **Errors:** throws `PadicError` when `p` is not prime, `coeffs` is empty, too long or all zero, or `out` is too short. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  console.log(show(f64.rootValuations(3n, [9n, 3n, 1n])));
  ```

  ```text
  [{"numerator":"1","denominator":"1","multiplicity":2}]
  ```

- **Method:** Read the slopes of the Newton polygon.

### `rootsInZp`

- **In plain words:** Finds every root in the p-adic whole numbers, even double roots.
- **Call:** `f64.rootsInZp(p, prec, coeffs)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `bigint` | none | the prime | a prime up to 2^20. |
  | `prec` | `number` | base-p digits | how many base-p digits to keep | digits, at least 1. |
  | `coeffs` | `readonly bigint[]` | none | polynomial coefficients, constant term first | 1 to 33 whole numbers, degree at most 32. |

- **Result:** array of Padic objects; unit: none. The count of roots found. Fields: `p` (the prime, `bigint`), `unit` (the unit part, `bigint`), `val` (power of p, `number`), `prec` (digits known, `number`).
- **Errors:** throws `PadicError` when An input is out of range, every coefficient is divisible by `p`, a repeated root cannot be resolved, or the work modulus is above 2^62. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  console.log(show(f64.rootsInZp(7n, 4, [-2n, 0n, 1n])));
  ```

  ```text
  [{"p":"7","unit":"2166","val":0,"prec":4},{"p":"7","unit":"235","val":0,"prec":4}]
  ```

- **Method:** Search digit by digit and lift each branch.

#### Square roots and quadratic forms

### `sqrt`

- **In plain words:** Finds a square root of a p-adic number, if one exists.
- **Call:** `f64.sqrt(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Padic` | none | the p-adic number | a p-adic number. For prime 2, it needs at least 3 good digits. |

- **Result:** Padic object `{ p, unit, val, prec }`; unit: none. A root. For odd primes it keeps the precision. For prime 2 it loses one digit. Fields: `p` (the prime, `bigint`), `unit` (the unit part, `bigint`), `val` (power of p, `number`), `prec` (digits known, `number`).
- **Errors:** throws `PadicError` when `x` has an odd valuation, its unit is not a square, or (prime 2) it has fewer than 3 good digits. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  const x = f64.fromInteger(7n, 2n, 5);
  console.log(show(f64.sqrt(x)));
  ```

  ```text
  {"p":"7","unit":"4567","val":0,"prec":5}
  ```

- **Method:** Newton's method on the unit, then halve the valuation.

### `isSquare`

- **In plain words:** Tells you whether a p-adic number has a square root. Use it when you do not need the root itself.
- **Call:** `f64.isSquare(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Padic` | none | the p-adic number | a p-adic number. For prime 2, it needs at least 3 good digits. |

- **Result:** `boolean`; unit: none. `true` or `false`. A zero gives `true`.
- **Errors:** throws `PadicError` when Prime 2 with an even valuation and fewer than 3 good digits. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  const z = f64.fromInteger(7n, 2n, 5);
  console.log(show(f64.isSquare(z)));
  ```

  ```text
  true
  ```

- **Method:** Check that the valuation is even and the unit is a square.

### `hilbertSymbol`

- **In plain words:** Gives the Hilbert symbol of two numbers: `1` if `a x^2 + b y^2 = 1` can be solved, `-1` if not.
- **Call:** `f64.hilbertSymbol(a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `Padic` | none | the first p-adic number or whole number | nonzero p-adic numbers with the same prime. For prime 2, each needs at least 3 good digits. |
  | `b` | `Padic` | none | the second p-adic number | nonzero p-adic numbers with the same prime. For prime 2, each needs at least 3 good digits. |

- **Result:** `number`; unit: none (1 or -1). `1` or `-1`.
- **Errors:** throws `PadicError` when The primes differ, a number is zero, or prime 2 has too few digits. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  const a = f64.fromInteger(7n, 3n, 4);
  const b = f64.fromInteger(7n, 7n, 4);
  console.log(show(f64.hilbertSymbol(a, b)));
  ```

  ```text
  -1
  ```

- **Method:** Use the standard formula with Legendre symbols.

### `squareClass`

- **In plain words:** Sorts a number into its "square class": two numbers share a class when one is the other times a square.
- **Call:** `f64.squareClass(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Padic` | none | the p-adic number | a nonzero p-adic number. For prime 2, it needs at least 3 good digits. |

- **Result:** `bigint`; unit: class number. A small whole number that stands for the class.
- **Errors:** throws `PadicError` when `x` is a zero, or prime 2 has too few digits. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  const x = f64.fromInteger(7n, 3n, 4);
  console.log(show(f64.squareClass(x)));
  ```

  ```text
  "3"
  ```

- **Method:** Look at the valuation and the unit modulo 8 (prime 2) or the residue (odd prime).

### `formDiscriminant`

- **In plain words:** Gives the square class of the product of the numbers on the diagonal of a quadratic form.
- **Call:** `f64.formDiscriminant(diag)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diag` | `readonly Padic[]` | none | the diagonal entries of the form | 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits. |

- **Result:** `bigint`; unit: class number. A small whole number (the class).
- **Errors:** throws `PadicError` when `diag` is empty, too long or mixes primes; an entry is zero or has too few digits; or the product is out of range. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  const d = [3n, 5n].map(n => f64.fromInteger(7n, n, 4));
  console.log(show(f64.formDiscriminant(d)));
  ```

  ```text
  "1"
  ```

- **Method:** Multiply the entries and take the square class.

### `hasseInvariant`

- **In plain words:** Gives a sign that, with the discriminant, tells quadratic forms apart.
- **Call:** `f64.hasseInvariant(diag)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diag` | `readonly Padic[]` | none | the diagonal entries of the form | 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits. |

- **Result:** `number`; unit: none (1 or -1). `1` or `-1`.
- **Errors:** throws `PadicError` when `diag` is empty, too long or mixes primes, or an entry is zero or has too few digits. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  const d = [3n, 5n].map(n => f64.fromInteger(7n, n, 4));
  console.log(show(f64.hasseInvariant(d)));
  ```

  ```text
  1
  ```

- **Method:** Multiply the Hilbert symbols of all pairs of entries.

### `isIsotropic`

- **In plain words:** Tells you whether a quadratic form can be zero for some input that is not all zeros.
- **Call:** `f64.isIsotropic(diag)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `diag` | `readonly Padic[]` | none | the diagonal entries of the form | 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits. |

- **Result:** `boolean`; unit: none. `true` or `false`.
- **Errors:** throws `PadicError` when `diag` is empty, too long or mixes primes, an entry is zero or has too few digits, or the determinant is out of range. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  const d = [1n, 1n, 1n].map(n => f64.fromInteger(7n, n, 4));
  console.log(show(f64.isIsotropic(d)));
  ```

  ```text
  true
  ```

- **Method:** Use the size of the form, the discriminant and the Hasse invariant.

#### Logarithm, exponential and roots of order n

### `log`

- **In plain words:** Gives the p-adic logarithm of a number. Use it to turn products into sums.
- **Call:** `f64.log(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Padic` | none | the p-adic number | a p-adic number that is not zero. |

- **Result:** Padic object `{ p, unit, val, prec }`; unit: none. A p-adic number known to the relative precision of `x`. Fields: `p` (the prime, `bigint`), `unit` (the unit part, `bigint`), `val` (power of p, `number`), `prec` (digits known, `number`).
- **Errors:** throws `PadicError` when `x` is a zero. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  const x = f64.fromInteger(7n, 8n, 5);
  console.log(show(f64.log(x)));
  ```

  ```text
  {"p":"7","unit":"2129","val":1,"prec":4}
  ```

- **Method:** Use the series on the unit part. The factors `p` and `-1` give 0.

### `exp`

- **In plain words:** Gives the p-adic exponential of a number that is small enough to converge.
- **Call:** `f64.exp(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Padic` | none | the p-adic number | a p-adic number with valuation at least 1 (at least 2 for prime 2). A zero needs the same bound. |

- **Result:** Padic object `{ p, unit, val, prec }`; unit: none. A unit. Its precision is the smaller of the input precision and the most that fits in 2^62. Fields: `p` (the prime, `bigint`), `unit` (the unit part, `bigint`), `val` (power of p, `number`), `prec` (digits known, `number`).
- **Errors:** throws `PadicError` when `x` is outside the range where the series converges. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  const x = f64.fromInteger(7n, 7n, 5);
  console.log(show(f64.exp(x)));
  ```

  ```text
  {"p":"7","unit":"51311","val":0,"prec":6}
  ```

- **Method:** Sum the series `x^k / k!`.

### `principalUnit`

- **In plain words:** Strips the power of `p` and the root-of-1 factor from a number, and leaves the part that is close to 1.
- **Call:** `f64.principalUnit(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Padic` | none | the p-adic number | a p-adic number that is not zero. |

- **Result:** Padic object `{ p, unit, val, prec }`; unit: none. A number that is 1 modulo `p` (modulo 4 for prime 2). Fields: `p` (the prime, `bigint`), `unit` (the unit part, `bigint`), `val` (power of p, `number`), `prec` (digits known, `number`).
- **Errors:** throws `PadicError` when `x` is a zero. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  const x = f64.fromInteger(7n, 3n, 4);
  console.log(show(f64.principalUnit(x)));
  ```

  ```text
  {"p":"7","unit":"743","val":0,"prec":4}
  ```

- **Method:** Divide by the Teichmuller factor of the unit.

### `unitPower`

- **In plain words:** Raises a number that is close to 1 to a p-adic power, not just a whole power.
- **Call:** `f64.unitPower(x, a)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Padic` | none | the p-adic number | a unit that is 1 modulo `p` (modulo 4 for prime 2). |
  | `a` | `Padic` | none | the first p-adic number or whole number | a p-adic number with the same prime and valuation 0 or more. |

- **Result:** Padic object `{ p, unit, val, prec }`; unit: none. A p-adic number. Fields: `p` (the prime, `bigint`), `unit` (the unit part, `bigint`), `val` (power of p, `number`), `prec` (digits known, `number`).
- **Errors:** throws `PadicError` when `x` is not close to 1, `a` has a negative valuation, or the primes differ. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  const x = f64.fromInteger(7n, 8n, 4);
  const a = f64.fromInteger(7n, 3n, 4);
  console.log(show(f64.unitPower(x, a)));
  ```

  ```text
  {"p":"7","unit":"512","val":0,"prec":4}
  ```

- **Method:** Raise `x` to a whole power that agrees with `a` to the needed digits.

### `principalRoot`

- **In plain words:** Finds the n-th root of a number that is close to 1.
- **Call:** `f64.principalRoot(x, n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Padic` | none | the p-adic number | a unit that is 1 modulo `p` (modulo 4 for prime 2). |
  | `n` | `bigint` | none | the whole number | a whole number from 1 up, not divisible by `p`. |

- **Result:** Padic object `{ p, unit, val, prec }`; unit: none. The one root that is also close to 1. Fields: `p` (the prime, `bigint`), `unit` (the unit part, `bigint`), `val` (power of p, `number`), `prec` (digits known, `number`).
- **Errors:** throws `PadicError` when `x` is a zero or not close to 1, or `n` is 0 or divisible by `p`. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  const x = f64.fromInteger(7n, 8n, 4);
  console.log(show(f64.principalRoot(x, 3n)));
  ```

  ```text
  {"p":"7","unit":"2094","val":0,"prec":4}
  ```

- **Method:** Raise `x` to the inverse of `n` modulo `p^precision`.

### `nthRootCount`

- **In plain words:** Counts how many n-th roots of 1 exist in the p-adic numbers.
- **Call:** `f64.nthRootCount(p, n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `bigint` | none | the prime | a prime up to 2^20. |
  | `n` | `bigint` | none | the whole number | a whole number from 1 up, not divisible by `p`. |

- **Result:** `bigint`; unit: count of roots. A count. It is the greatest common divisor of `n` and `p - 1` (1 for prime 2).
- **Errors:** throws `PadicError` when `p` is not prime or is above 2^20, or `n` is 0 or divisible by `p`. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  console.log(show(f64.nthRootCount(7n, 3n)));
  ```

  ```text
  "3"
  ```

- **Method:** Compute the greatest common divisor.

### `isNthPower`

- **In plain words:** Tells you whether a number is an n-th power.
- **Call:** `f64.isNthPower(x, n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Padic` | none | the p-adic number | a p-adic number that is not zero. The prime is at most 2^20. |
  | `n` | `bigint` | none | the whole number | a whole number from 1 up, not divisible by the prime. |

- **Result:** `boolean`; unit: none. `true` or `false`.
- **Errors:** throws `PadicError` when `x` is a zero, the prime is above 2^20, or `n` is 0 or divisible by the prime. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  const x = f64.fromInteger(7n, 6n, 4);
  console.log(show(f64.isNthPower(x, 3n)));
  ```

  ```text
  true
  ```

- **Method:** Check that `n` divides the valuation and that the residue is an n-th power.

### `nthRoot`

- **In plain words:** Finds an n-th root of a number, when one exists.
- **Call:** `f64.nthRoot(x, n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Padic` | none | the p-adic number | a p-adic number that is not zero, with a valuation that `n` divides. The prime is at most 2^20. |
  | `n` | `bigint` | none | the whole number | a whole number from 1 up, not divisible by the prime. |

- **Result:** Padic object `{ p, unit, val, prec }`; unit: none. A root with the relative precision of `x`. Fields: `p` (the prime, `bigint`), `unit` (the unit part, `bigint`), `val` (power of p, `number`), `prec` (digits known, `number`).
- **Errors:** throws `PadicError` when `x` is a zero or not an n-th power, the prime is above 2^20, or `n` is 0 or divisible by the prime. Correct the argument that the error names in `e.input`.
- **Example:**

  ```js
  const x = f64.fromInteger(7n, 6n, 4);
  console.log(show(f64.nthRoot(x, 3n)));
  ```

  ```text
  {"p":"7","unit":"808","val":0,"prec":4}
  ```

- **Method:** Take the root of the residue, then lift it with Newton's method.

#### Reserved names and the generic call

### `new`

- **In plain words:** Builds a p-adic number when you already know its valuation, its unit and its precision.
- **Call:** `f64.new(p, val, unit, prec)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `bigint` | none | the prime | not used |
  | `val` | `number` | power of p | power of p in front of the digits | not used |
  | `unit` | `bigint` | none | the unit part | not used |
  | `prec` | `number` | base-p digits | how many base-p digits to keep | not used |

- **Result:** none. The name is reserved in this binding.
- **Errors:** always throws `PadicError` with `status` 100 and `code` `bad_call`. Use `fromInteger`, `fromRational` or `fromDigits` to make a number.
- **Example:**

  ```js
  try {
    f64.new(7n, 0, 3n, 4);
  } catch (e) {
    console.log(show([e.status, e.code]));
  }
  ```

  ```text
  [100,"bad_call"]
  ```

- **Method:** Check the inputs and store them. In this binding the call stops at once with `bad_call`.

### `zero`

- **In plain words:** Builds a zero that is known only up to a power of `p`, written `O(p^a)`.
- **Call:** `f64.zero(p, abs_prec)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `bigint` | none | the prime | not used |
  | `abs_prec` | `number` | power of p | absolute precision | not used |

- **Result:** none. The name is reserved in this binding.
- **Errors:** always throws `PadicError` with `status` 100 and `code` `bad_call`. Use `fromInteger`, `fromRational` or `fromDigits` to make a number.
- **Example:**

  ```js
  try {
    f64.zero(7n, 3);
  } catch (e) {
    console.log(show([e.status, e.code]));
  }
  ```

  ```text
  [100,"bad_call"]
  ```

- **Method:** Store the zero with no digits. In this binding the call stops at once with `bad_call`.

### `call`

- **In plain words:** Calls a module function by its snake_case name, for example `'valuation'`.
- **Call:** `f64.call(name, args)`
- **Inputs:** `name` (`string`) is the name of a module function. `args` (`readonly unknown[]`) is the list of arguments, in the order of the typed function.
- **Result:** the same value as the typed function.
- **Errors:** an unknown name or a malformed argument throws `PadicError` with code `bad_call`. The typed function can throw its own errors.
- **Example:**

  ```js
  console.log(show(f64.call('valuation', [7n, 98n])));
  ```

  ```text
  2
  ```

- **Method:** The wrapper converts the arguments and calls the module by name.

## Errors

A failed call throws `PadicError`. It has these fields:

- `status`: the full C status number.
- `code`: a short name, for example `invalid_input`.
- `input`: the name of the bad argument.
- `reason`: a sentence that tells what is wrong.

The `STATUS` object lists the kinds:

| Name | Code | When it is thrown | What to correct |
|---|---|---|---|
| `INVALID_INPUT` | `invalid_input` | An argument is out of range, for example a number that is not prime. | Change the argument that `input` names. |
| `NO_VALUE` | `no_value` | The call is valid, but no result exists (for example a root that does not exist). | Use other data, or test first with `isSquare` or `isNthPower`. |
| `NULL_POINTER` | `null_pointer` | An internal pointer is missing. | Report it as an error in the library. |
| `PANIC` | `panic` | The module caught an internal failure. | Report it as an error in the library. |
| `UNKNOWN_ERROR` | `unknown_error` | An error with no other name. | Report it as an error in the library. |
| `BAD_CALL` (100) | `bad_call` | A function name is unknown, a name is reserved, or an argument is malformed. | Check the call against this page. |

`OK` (0) is the status of a call that works. A panic that traps in the module gives a `WebAssembly.RuntimeError`. It is not a `PadicError`.

## Number types

- Integers (primes, numerators, denominators, unit parts, digits) are `bigint`. Write `7n`, not `7`.
- Valuations, precisions, degrees and multiplicities are `number`.
- A p-adic number is a `Padic` object `{ p, unit, val, prec }`. The number is `p` to the power `val`, times `unit`, known modulo `p` to the power `prec`.
- A pair (a fraction or a rational) is `[top, bottom]`, two `bigint` values.
- The limit is: `p` to the power `prec` is at most 2^62, and valuations stay within plus or minus 2^30.
- Results are exact integers. The wrapper does not use floating point. Do not round values with `Math.fround`. There is no single precision.
- Use one module instance for each thread.

## Accuracy

Every result is an exact integer, so there is no rounding error.
The tests ran 6,821 rows of fixed test data through the WebAssembly module and compared each result bit for bit with the native Rust build. The largest difference is 0 bits: every bit is equal.
The test run also checks that the module has no imports.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-padic/blob/main/CHANGELOG.md).

### Unreleased

- No change that a user of JavaScript can see after 0.1.1.

### 0.1.1 (2026-12-11 on npm)

- First release of `@ricemath/padic` on npm. It has every function on this page, with types in `padic.d.ts`.
- The functions are the same as in the Rust crate 0.1.0 and 0.1.1.

## Help

Questions and error reports: [the issues page](https://github.com/ricemath/ricemath-padic/issues).

## Technical notes

- The wrapper `wasm/js/padic.js` is an ES module for Node 22 and browsers, with no imports, dependencies or input and output. It only moves values into and out of the module memory.
- Full reference for the maintainers: [docs/wasm.md](https://github.com/ricemath/ricemath-padic/blob/main/docs/wasm.md).
- The checks run by `tools/gate.sh`: `wasm/tests/check-types.mjs` (types), `wasm/tests/replay.mjs` (equal bits) and `wasm/tests/readme.mjs` (this page: it runs every example block and compares its printed result with the text block after it).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
