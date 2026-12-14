# MATLAB and Octave (`ricemath.padic`), for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-padic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-padic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-padic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-padic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-padic/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-padic/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-padic/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-padic/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#vb)

`ricemath-padic` is a library for a kind of number called a p-adic number. A p-adic number is a way to look at whole numbers and fractions through one prime number `p`. Two numbers are "close" when their difference is divisible by many factors of `p`. The library keeps an exact count of the digits that you know, so the answer never claims more than the data supports. People use it in number theory and computer algebra. Example: you want a square root of 2 that works modulo 7, then modulo 49, then modulo 343. The library finds the root 3 modulo 7 and improves it to as many digits as you ask for. All results are exact.

## Install

Local bindings, not published to Octave Forge or MATLAB File Exchange. Every call uses the C library through one MEX gateway. Binary packages require Octave >= 8 and match the build platform.

The library is in this repository only. It is in no package registry. Build it from a checkout.

Supported versions: Octave 8 or newer, and MATLAB with MEX support (R2018a API). The gate builds and tests on Linux with Octave. MATLAB is a manual build step.

### Build with Octave

From the repository root, with Rust, Python 3, Octave and its development tools, run the gate's Linux build commands:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-padic-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_padic_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_padic_mex.mex
```

Use the checkout directly, or build and install a local binary package:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
ricemath.padic.valuation(5, 125)
addpath('matlab/pkg');
archive = build_pkg(tempname(), fullfile(pwd(), 'target/matlab/ricemath_padic_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-padic');
ricemath.padic.valuation(5, 125)
```

`build_pkg(out_dir, mex_file)` requires output outside the checkout. It stages the source helper, generated namespace, MEX, DESCRIPTION, both licences and INDEX under `out_dir`, cleans staging with `onCleanup`, and returns `ricemath-padic-0.1.1.tar.gz`. INDEX comes from `python3 -I tools/matlab/gen_mex.py --list`; only building needs Python. Uninstall with `pkg('uninstall', '-local', 'ricemath-padic')`.

### Build with MATLAB

Build the static library with cargo above, then run this in MATLAB from the repository root; adjust system libraries for other platforms:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_padic_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_padic_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

The gate has no MATLAB licence and does not compile with MATLAB. MATLAB `checkcode` and runtime checks are owner steps (D54). The package builder and installation test are Octave-specific; MATLAB uses `addpath` as above.

The import line is the `addpath` call, and the package name is `ricemath.padic`. You call each function as `ricemath.padic.<function>(...)`.

## Quick start

A complete program that gets a result:

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab');
x = ricemath.padic.from_rational(5, 1, 3, 4);
fprintf('val=%.12g unit=%.12g prec=%.12g\n', x.val, x.unit, x.prec);
```

A complete program that shows an error:

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab');
try
    ricemath.padic.valuation(5, 0);
catch err
    disp(err.identifier);
end
```

The program prints `ricemath:padic:no_value`, because the valuation of 0 is infinite.

```matlab
% Example calls through the C library. Copyright (c) 2026 Kevin J. Rice
x = ricemath.padic.from_rational(5, 1, 3, 4);
fprintf('from_rational val=%.12g unit=%.12g prec=%.12g\n', x.val, x.unit, x.prec);
y = ricemath.padic.add(x, x);
fprintf('add val=%.12g unit=%.12g prec=%.12g\n', y.val, y.unit, y.prec);
fprintf('valuation=%.12g\n', ricemath.padic.valuation(5, 125));
root = ricemath.padic.hensel_lift(7, [-2, 0, 1], 3, 2);
fprintf('hensel_lift val=%.12g unit=%.12g prec=%.12g\n', root.val, root.unit, root.prec);
gamma = ricemath.padic.morita_gamma(x);
fprintf('morita_gamma val=%.12g unit=%.12g prec=%.12g\n', ...
        gamma.val, gamma.unit, gamma.prec);
[result, err] = ricemath.padic.valuation(5, 0);
fprintf('error status=%.12g kind=%s reason=%s\n', err.status, err.kind_name, err.reason);
```

<!-- expected output of matlab/examples/example.m -->
```text
from_rational val=0 unit=417 prec=4
add val=0 unit=209 prec=4
valuation=3
hensel_lift val=0 unit=10 prec=2
morita_gamma val=0 unit=216 prec=4
error status=2 kind=no_value reason=the valuation of 0 is infinite
```

## Functions

Arguments follow C order, omitting output pointers, capacities and `detail`. `x`, `a`, `b` are p-adic structs unless stated otherwise; `p` is prime and `prec` counts base-p digits. V has fields `p`, `unit` (`uint64`), `val`, `prec` (double), representing `p^val * unit + O(p^(val + prec))`. Zero has `unit = prec = 0`, absolute precision `val`. Bounds: `p^prec <= 2^62`, `abs(val) <= 2^30`.

Ordinary real numeric inputs become double: finite integers with `abs(x) < 2^53` within the C type's range. For larger integers use `uint64`, `int64` or wide records (Bits). Complex, sparse and nonnumeric inputs are rejected. Scalar calls broadcast singleton dimensions across numeric and struct arrays. Slice calls take row/column vectors and scalar nonslice arguments, returning columns. Polynomial coefficients are lowest degree first. Limits: 62 digits, 33 polynomial coefficients, 64 Mahler values, 8 diagonal entries. See [C API](c-api.md) and core specs for input and precision rules.

| Function | MATLAB call | C export | Result fields or type |
|---|---|---|---|
| [`add`](#add) | `ricemath.padic.add(a, b)` | `rm_padic_add` | V: p, unit, val, prec |
| [`binomial_padic`](#binomial_padic) | `ricemath.padic.binomial_padic(p, n, k, prec)` | `rm_padic_binomial_padic` | V: p, unit, val, prec |
| [`binomial_valuation`](#binomial_valuation) | `ricemath.padic.binomial_valuation(p, n, k)` | `rm_padic_binomial_valuation` | uint64 |
| [`digits`](#digits) | `ricemath.padic.digits(x)` | `rm_padic_digits` | uint64 column |
| [`div`](#div) | `ricemath.padic.div(a, b)` | `rm_padic_div` | V: p, unit, val, prec |
| [`error_kind`](#error_kind) | `ricemath.padic.error_kind(code)` | `rm_padic_error_kind` | double (integer; booleans are 0 or 1) |
| [`error_kind_name`](#error_kind_name) | `ricemath.padic.error_kind_name(code)` | `rm_padic_error_kind_name` | character string |
| [`exp`](#exp) | `ricemath.padic.exp(x)` | `rm_padic_exp` | V: p, unit, val, prec |
| [`factorial_padic`](#factorial_padic) | `ricemath.padic.factorial_padic(p, n, prec)` | `rm_padic_factorial_padic` | V: p, unit, val, prec |
| [`factorial_unit`](#factorial_unit) | `ricemath.padic.factorial_unit(p, n, prec)` | `rm_padic_factorial_unit` | V: p, unit, val, prec |
| [`factorial_valuation`](#factorial_valuation) | `ricemath.padic.factorial_valuation(p, n)` | `rm_padic_factorial_valuation` | uint64 |
| [`form_discriminant`](#form_discriminant) | `ricemath.padic.form_discriminant(diag)` | `rm_padic_form_discriminant` | wide signed integer: lo, hi (uint64) |
| [`from_digits`](#from_digits) | `ricemath.padic.from_digits(p, val, digits)` | `rm_padic_from_digits` | V: p, unit, val, prec |
| [`from_integer`](#from_integer) | `ricemath.padic.from_integer(p, n, prec)` | `rm_padic_from_integer` | V: p, unit, val, prec |
| [`from_rational`](#from_rational) | `ricemath.padic.from_rational(p, num, den, prec)` | `rm_padic_from_rational` | V: p, unit, val, prec |
| [`hasse_invariant`](#hasse_invariant) | `ricemath.padic.hasse_invariant(diag)` | `rm_padic_hasse_invariant` | double (integer; booleans are 0 or 1) |
| [`hensel_lift`](#hensel_lift) | `ricemath.padic.hensel_lift(p, coeffs, a0, prec)` | `rm_padic_hensel_lift` | V: p, unit, val, prec |
| [`hensel_lift_general`](#hensel_lift_general) | `ricemath.padic.hensel_lift_general(p, coeffs, a0, k, prec)` | `rm_padic_hensel_lift_general` | V: p, unit, val, prec |
| [`hilbert_symbol`](#hilbert_symbol) | `ricemath.padic.hilbert_symbol(a, b)` | `rm_padic_hilbert_symbol` | double (integer; booleans are 0 or 1) |
| [`inverse`](#inverse) | `ricemath.padic.inverse(x)` | `rm_padic_inverse` | V: p, unit, val, prec |
| [`is_isotropic`](#is_isotropic) | `ricemath.padic.is_isotropic(diag)` | `rm_padic_is_isotropic` | double (integer; booleans are 0 or 1) |
| [`is_nth_power`](#is_nth_power) | `ricemath.padic.is_nth_power(x, n)` | `rm_padic_is_nth_power` | double (integer; booleans are 0 or 1) |
| [`is_square`](#is_square) | `ricemath.padic.is_square(x)` | `rm_padic_is_square` | double (integer; booleans are 0 or 1) |
| [`log`](#log) | `ricemath.padic.log(x)` | `rm_padic_log` | V: p, unit, val, prec |
| [`mahler_coefficients`](#mahler_coefficients) | `ricemath.padic.mahler_coefficients(values)` | `rm_padic_mahler_coefficients` | V column |
| [`mahler_values`](#mahler_values) | `ricemath.padic.mahler_values(values)` | `rm_padic_mahler_values` | V column |
| [`morita_gamma`](#morita_gamma) | `ricemath.padic.morita_gamma(x)` | `rm_padic_morita_gamma` | V: p, unit, val, prec |
| [`mul`](#mul) | `ricemath.padic.mul(a, b)` | `rm_padic_mul` | V: p, unit, val, prec |
| [`neg`](#neg) | `ricemath.padic.neg(x)` | `rm_padic_neg` | V: p, unit, val, prec |
| [`new`](#new) | `ricemath.padic.new(p, val, unit, prec)` | `rm_padic_new` | V: p, unit, val, prec |
| [`newton_polygon`](#newton_polygon) | `ricemath.padic.newton_polygon(p, coeffs)` | `rm_padic_newton_polygon` | struct column: degree, valuation (double) |
| [`nth_root`](#nth_root) | `ricemath.padic.nth_root(x, n)` | `rm_padic_nth_root` | V: p, unit, val, prec |
| [`nth_root_count`](#nth_root_count) | `ricemath.padic.nth_root_count(p, n)` | `rm_padic_nth_root_count` | uint64 |
| [`padic_abs`](#padic_abs) | `ricemath.padic.padic_abs(p, num, den)` | `rm_padic_padic_abs` | out_num, out_den (wide integer records) |
| [`pow`](#pow) | `ricemath.padic.pow(x, e)` | `rm_padic_pow` | V: p, unit, val, prec |
| [`principal_root`](#principal_root) | `ricemath.padic.principal_root(x, n)` | `rm_padic_principal_root` | V: p, unit, val, prec |
| [`principal_unit`](#principal_unit) | `ricemath.padic.principal_unit(x)` | `rm_padic_principal_unit` | V: p, unit, val, prec |
| [`rational_valuation`](#rational_valuation) | `ricemath.padic.rational_valuation(p, num, den)` | `rm_padic_rational_valuation` | double (integer; booleans are 0 or 1) |
| [`root_valuations`](#root_valuations) | `ricemath.padic.root_valuations(p, coeffs)` | `rm_padic_root_valuations` | struct column: numerator (int64), denominator (uint64), multiplicity (double) |
| [`roots_in_zp`](#roots_in_zp) | `ricemath.padic.roots_in_zp(p, coeffs, prec)` | `rm_padic_roots_in_zp` | V column |
| [`roots_mod_p`](#roots_mod_p) | `ricemath.padic.roots_mod_p(p, coeffs)` | `rm_padic_roots_mod_p` | uint64 column |
| [`simple_roots`](#simple_roots) | `ricemath.padic.simple_roots(p, coeffs, prec)` | `rm_padic_simple_roots` | V column |
| [`sqrt`](#sqrt) | `ricemath.padic.sqrt(x)` | `rm_padic_sqrt` | V: p, unit, val, prec |
| [`square_class`](#square_class) | `ricemath.padic.square_class(x)` | `rm_padic_square_class` | wide signed integer: lo, hi (uint64) |
| [`sub`](#sub) | `ricemath.padic.sub(a, b)` | `rm_padic_sub` | V: p, unit, val, prec |
| [`teichmuller`](#teichmuller) | `ricemath.padic.teichmuller(p, a, prec)` | `rm_padic_teichmuller` | V: p, unit, val, prec |
| [`to_rational`](#to_rational) | `ricemath.padic.to_rational(x)` | `rm_padic_to_rational` | out_num, out_den (wide integer records) |
| [`unit_power`](#unit_power) | `ricemath.padic.unit_power(x, a)` | `rm_padic_unit_power` | V: p, unit, val, prec |
| [`valuation`](#valuation-of-a-whole-number) | `ricemath.padic.valuation(p, n)` | `rm_padic_valuation` | double (integer; booleans are 0 or 1) |
| [`version`](#version) | `ricemath.padic.version()` | `rm_padic_version` | character string |
| [`zero`](#zero) | `ricemath.padic.zero(p, absolute_precision)` | `rm_padic_zero` | V: p, unit, val, prec |

`pow(x, e)` takes a signed numeric exponent; `unit_power(x, a)` takes a p-adic exponent. `diag` holds p-adic diagonal entries; Mahler `values` holds p-adic samples or coefficients. `padic_abs` returns unsigned wide records; `to_rational`, `square_class`, `form_discriminant` return signed records.

Every wrapper supports `result = ricemath.padic.from_integer(5, 1, 4)` and `[result, err] = ricemath.padic.from_integer(4, 1, 4)`. One output throws on C errors with identifier `ricemath:padic:<kind_name>`; kinds: `invalid_input`, `no_value`, `null_pointer`, `panic`, `unknown_error`. Two outputs return `result = []` and an error struct on C errors, or `err = []` on success. Conversion/shape errors can throw `ricemath:padic:invalid_input` in either form; broadcast incompatibility can raise the host's dimension error. Error fields: `status` (full C code, double), `kind_name`, `field`, `reason`, `message` (text). Optional `expected`, `found`, `index`, `expected_value`, `found_value` require the C detail mask; the current core sets none. Codes are `kind + 256 * (position + 1)`, or `kind` without a position; positions are zero-based C argument indices. `field` names the core field. Messages preserve the core reason: `invalid input <field>: <reason>`, or the kind with underscores replaced by spaces followed by `: <reason>`.

### `add`

- **In plain words:** Adds two p-adic numbers. The answer is only as exact as the less exact input.
- **Call:** `ricemath.padic.add(a, b)`. With two outputs: `[result, err] = ricemath.padic.add(a, b)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `a` | struct (p, unit, val, prec) | none | p-adic numbers with the same prime. |
  | `b` | struct (p, unit, val, prec) | none | p-adic numbers with the same prime. |

- **Result:** V: p, unit, val, prec. The sum. It keeps the smaller absolute precision.
- **Errors:** The primes differ, or the result power is out of range (beyond 2^30). The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  x = ricemath.padic.from_rational(5, 1, 3, 4);
  y = ricemath.padic.add(x, x);
  fprintf('add val=%.12g unit=%.12g prec=%.12g\n', y.val, y.unit, y.prec);
  ```

  ```text
  add val=0 unit=209 prec=4
  ```

- **Method:** Add the aligned digits and cut to the smaller precision.

### `binomial_padic`

- **In plain words:** Gives "n choose k" as a p-adic number.
- **Call:** `ricemath.padic.binomial_padic(p, n, k, prec)`. With two outputs: `[result, err] = ricemath.padic.binomial_padic(p, n, k, prec)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `p` | numeric scalar (double, uint64 or int64) | none | a prime up to 2^20. |
  | `n` | numeric scalar (double, uint64 or int64) | none | whole numbers with `k` not above `n`. |
  | `k` | numeric scalar (double, uint64 or int64) | none | whole numbers with `k` not above `n`. |
  | `prec` | numeric scalar (double, uint64 or int64) | base-p digits | digits, at least 1, with `p^prec` at most 2^20. |

- **Result:** V: p, unit, val, prec. A p-adic number with precision `prec`.
- **Errors:** `p` or `prec` is out of range, `k` is above `n`, or the power of `p` is above 2^30. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Divide the factorial units and use the binomial valuation.

### `binomial_valuation`

- **In plain words:** Tells you how many times your prime divides "n choose k", the number of ways to pick `k` items from `n`.
- **Call:** `ricemath.padic.binomial_valuation(p, n, k)`. With two outputs: `[result, err] = ricemath.padic.binomial_valuation(p, n, k)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `p` | numeric scalar (double, uint64 or int64) | none | a prime. |
  | `n` | numeric scalar (double, uint64 or int64) | none | whole numbers with `k` not larger than `n`. |
  | `k` | numeric scalar (double, uint64 or int64) | none | whole numbers with `k` not larger than `n`. |

- **Result:** uint64. A count of factors, 0 or more.
- **Errors:** `p` is not prime, or `k` is larger than `n`. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Take the count for `n!` and subtract the counts for `k!` and `(n-k)!`.

### `digits`

- **In plain words:** Writes the digits of a p-adic number into your list, lowest digit first.
- **Call:** `ricemath.padic.digits(x)`. With two outputs: `[result, err] = ricemath.padic.digits(x)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `x` | struct (p, unit, val, prec) | none | a p-adic number. |

- **Result:** uint64 column. The count of digits written. A zero writes none.
- **Errors:** `out` is too short. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Read the unit in base `p`.

### `div`

- **In plain words:** Divides one p-adic number by another.
- **Call:** `ricemath.padic.div(a, b)`. With two outputs: `[result, err] = ricemath.padic.div(a, b)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `a` | struct (p, unit, val, prec) | none | p-adic numbers with the same prime. `b` may not be a zero. |
  | `b` | struct (p, unit, val, prec) | none | p-adic numbers with the same prime. `b` may not be a zero. |

- **Result:** V: p, unit, val, prec. The quotient. It keeps the smaller relative precision.
- **Errors:** The primes differ, `b` is a zero, or the result power is out of range. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Multiply `a` by the inverse of the unit of `b`.

### `error_kind`

- **In plain words:** This helper belongs to the MATLAB and Octave code. It gives information about the library or its errors.
- **Call:** `ricemath.padic.error_kind(code)`. With two outputs: `[result, err] = ricemath.padic.error_kind(code)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `code` | numeric scalar (double, uint64 or int64) | none | See the plain words. |

- **Result:** double (integer; booleans are 0 or 1). 
- **Errors:** It gives no error for valid input. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** 

### `error_kind_name`

- **In plain words:** This helper belongs to the MATLAB and Octave code. It gives information about the library or its errors.
- **Call:** `ricemath.padic.error_kind_name(code)`. With two outputs: `[result, err] = ricemath.padic.error_kind_name(code)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `code` | numeric scalar (double, uint64 or int64) | none | See the plain words. |

- **Result:** character string. 
- **Errors:** It gives no error for valid input. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** 

### `exp`

- **In plain words:** Gives the p-adic exponential of a number that is small enough to converge.
- **Call:** `ricemath.padic.exp(x)`. With two outputs: `[result, err] = ricemath.padic.exp(x)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `x` | struct (p, unit, val, prec) | none | a p-adic number with valuation at least 1 (at least 2 for prime 2). A zero needs the same bound. |

- **Result:** V: p, unit, val, prec. A unit. Its precision is the smaller of the input precision and the most that fits in 2^62.
- **Errors:** `x` is outside the range where the series converges. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Sum the series `x^k / k!`.

### `factorial_padic`

- **In plain words:** Gives `n!` as a p-adic number, with both the power of `p` and the digits.
- **Call:** `ricemath.padic.factorial_padic(p, n, prec)`. With two outputs: `[result, err] = ricemath.padic.factorial_padic(p, n, prec)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `p` | numeric scalar (double, uint64 or int64) | none | a prime up to 2^20. |
  | `n` | numeric scalar (double, uint64 or int64) | none | a whole number. |
  | `prec` | numeric scalar (double, uint64 or int64) | base-p digits | digits, at least 1, with `p^prec` at most 2^20. |

- **Result:** V: p, unit, val, prec. A p-adic number with precision `prec`.
- **Errors:** `p` or `prec` is out of range, or the power of `p` in `n!` is above 2^30. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Use Legendre's formula for the power and `factorial_unit` for the digits.

### `factorial_unit`

- **In plain words:** Gives `n!` with all factors of `p` removed. Use it when only the part that `p` does not divide matters.
- **Call:** `ricemath.padic.factorial_unit(p, n, prec)`. With two outputs: `[result, err] = ricemath.padic.factorial_unit(p, n, prec)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `p` | numeric scalar (double, uint64 or int64) | none | a prime up to 2^20. |
  | `n` | numeric scalar (double, uint64 or int64) | none | a whole number up to 2^64 - 1. |
  | `prec` | numeric scalar (double, uint64 or int64) | base-p digits | digits, at least 1, with `p^prec` at most 2^20. |

- **Result:** V: p, unit, val, prec. A p-adic number with valuation 0 and precision `prec`.
- **Errors:** `p` is not prime or is above 2^20, or `prec` is out of range. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Multiply complete blocks of residues modulo `p^prec` and recurse on `n/p`.

### `factorial_valuation`

- **In plain words:** Tells you how many times your prime divides `n!` (1 x 2 x ... x n). You get the answer without building the huge product.
- **Call:** `ricemath.padic.factorial_valuation(p, n)`. With two outputs: `[result, err] = ricemath.padic.factorial_valuation(p, n)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `p` | numeric scalar (double, uint64 or int64) | none | a prime. |
  | `n` | numeric scalar (double, uint64 or int64) | none | a whole number from 0 up to 2^64 - 1. |

- **Result:** uint64. A count of factors, 0 or more.
- **Errors:** `p` is not prime. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Add `n/p`, `n/p^2`, `n/p^3` and so on, each rounded down (Legendre's formula).

### `form_discriminant`

- **In plain words:** Gives the square class of the product of the numbers on the diagonal of a quadratic form.
- **Call:** `ricemath.padic.form_discriminant(diag)`. With two outputs: `[result, err] = ricemath.padic.form_discriminant(diag)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `diag` | array of structs | none | 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits. |

- **Result:** wide signed integer: lo, hi (uint64). A small whole number (the class).
- **Errors:** `diag` is empty, too long or mixes primes; an entry is zero or has too few digits; or the product is out of range. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Multiply the entries and take the square class.

### `from_digits`

- **In plain words:** Builds a p-adic number from its digits, lowest digit first.
- **Call:** `ricemath.padic.from_digits(p, val, digits)`. With two outputs: `[result, err] = ricemath.padic.from_digits(p, val, digits)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `p` | numeric scalar (double, uint64 or int64) | none | a prime. |
  | `val` | numeric scalar (double, uint64 or int64) | none | the power of `p` of the first digit, from -2^30 to 2^30. |
  | `digits` | numeric vector | none | a list of 1 or more digits, each below `p`, with `p^length` at most 2^62. |

- **Result:** V: p, unit, val, prec. A p-adic number.
- **Errors:** `p` is not prime, `val` is out of range, `digits` is empty, a digit is `p` or more, or there are too many digits. It also fails when the final power is out of range. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Sum `digit[i] x p^i`, multiply by `p^val` and store the result in normal form.

### `from_integer`

- **In plain words:** Turns a whole number into a p-adic number. Use it to enter your data.
- **Call:** `ricemath.padic.from_integer(p, n, prec)`. With two outputs: `[result, err] = ricemath.padic.from_integer(p, n, prec)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `p` | numeric scalar (double, uint64 or int64) | none | a prime. |
  | `n` | numeric scalar (double, uint64 or int64) | none | a whole number (128 bits). |
  | `prec` | numeric scalar (double, uint64 or int64) | base-p digits | how many base-`p` digits to keep, at least 1, and `p^prec` at most 2^62. |

- **Result:** V: p, unit, val, prec. A p-adic number. The number 0 gives a zero with the stated precision.
- **Errors:** `p` is not prime, `prec` is 0, or `p^prec` is more than 2^62. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Reduce `n` modulo `p^prec` and store the digits.

### `from_rational`

- **In plain words:** Turns a fraction into a p-adic number. Use it when your data is a fraction such as 3/7.
- **Call:** `ricemath.padic.from_rational(p, num, den, prec)`. With two outputs: `[result, err] = ricemath.padic.from_rational(p, num, den, prec)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `p` | numeric scalar (double, uint64 or int64) | none | a prime. |
  | `num` | numeric scalar (double, uint64 or int64) | none | whole numbers, the top and bottom. `den` may not be 0. |
  | `den` | numeric scalar (double, uint64 or int64) | none | whole numbers, the top and bottom. `den` may not be 0. |
  | `prec` | numeric scalar (double, uint64 or int64) | base-p digits | digits to keep, at least 1, `p^prec` at most 2^62. |

- **Result:** V: p, unit, val, prec. A p-adic number.
- **Errors:** `p` is not prime, `den` is 0, `prec` is 0, or `p^prec` is more than 2^62. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  x = ricemath.padic.from_rational(5, 1, 3, 4);
  fprintf('from_rational val=%.12g unit=%.12g prec=%.12g\n', x.val, x.unit, x.prec);
  ```

  ```text
  from_rational val=0 unit=417 prec=4
  ```

- **Method:** Divide `num` by `den` using exact modular arithmetic.

### `hasse_invariant`

- **In plain words:** Gives a sign that, with the discriminant, tells quadratic forms apart.
- **Call:** `ricemath.padic.hasse_invariant(diag)`. With two outputs: `[result, err] = ricemath.padic.hasse_invariant(diag)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `diag` | array of structs | none | 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits. |

- **Result:** double (integer; booleans are 0 or 1). `1` or `-1`.
- **Errors:** `diag` is empty, too long or mixes primes, or an entry is zero or has too few digits. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Multiply the Hilbert symbols of all pairs of entries.

### `hensel_lift`

- **In plain words:** Improves one known root modulo `p` to many digits. Use it when the root is simple (the polynomial is not flat there).
- **Call:** `ricemath.padic.hensel_lift(p, coeffs, a0, prec)`. With two outputs: `[result, err] = ricemath.padic.hensel_lift(p, coeffs, a0, prec)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `p` | numeric scalar (double, uint64 or int64) | none | a prime. |
  | `coeffs` | numeric vector | none | 1 to 33 whole numbers. |
  | `a0` | numeric scalar (double, uint64 or int64) | none | the known root, below `p`. |
  | `prec` | numeric scalar (double, uint64 or int64) | base-p digits | digits, at least 1, `p^prec` at most 2^62. |

- **Result:** V: p, unit, val, prec. A p-adic number with absolute precision `prec`.
- **Errors:** `p` is not prime, `coeffs` has a bad length, `a0` is `p` or more, `prec` is out of range, or `a0` is not a simple root. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  root = ricemath.padic.hensel_lift(7, [-2, 0, 1], 3, 2);
  fprintf('hensel_lift val=%.12g unit=%.12g prec=%.12g\n', root.val, root.unit, root.prec);
  ```

  ```text
  hensel_lift val=0 unit=10 prec=2
  ```

- **Method:** Newton's method modulo `p^prec`.

### `hensel_lift_general`

- **In plain words:** Improves a root even when the polynomial is flat at the starting point, if the start is close enough.
- **Call:** `ricemath.padic.hensel_lift_general(p, coeffs, a0, k, prec)`. With two outputs: `[result, err] = ricemath.padic.hensel_lift_general(p, coeffs, a0, k, prec)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `p` | numeric scalar (double, uint64 or int64) | none | a prime. |
  | `coeffs` | numeric vector | none | 1 to 33 whole numbers. |
  | `a0` | numeric scalar (double, uint64 or int64) | none | a start below `p^k`. |
  | `k` | numeric scalar (double, uint64 or int64) | none | the digits of `a0`, with `p^k` at most 2^62. |
  | `prec` | numeric scalar (double, uint64 or int64) | base-p digits | digits, at least 1. |

- **Result:** V: p, unit, val, prec. A p-adic number with absolute precision `prec`.
- **Errors:** An input is out of range, the derivative is 0, the start is not close enough to a root, or the work modulus is above 2^62. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Newton's method after dividing out the power of `p` of the derivative.

### `hilbert_symbol`

- **In plain words:** Gives the Hilbert symbol of two numbers: `1` if `a x^2 + b y^2 = 1` can be solved, `-1` if not.
- **Call:** `ricemath.padic.hilbert_symbol(a, b)`. With two outputs: `[result, err] = ricemath.padic.hilbert_symbol(a, b)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `a` | struct (p, unit, val, prec) | none | nonzero p-adic numbers with the same prime. For prime 2, each needs at least 3 good digits. |
  | `b` | struct (p, unit, val, prec) | none | nonzero p-adic numbers with the same prime. For prime 2, each needs at least 3 good digits. |

- **Result:** double (integer; booleans are 0 or 1). `1` or `-1`.
- **Errors:** The primes differ, a number is zero, or prime 2 has too few digits. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Use the standard formula with Legendre symbols.

### `inverse`

- **In plain words:** Gives `1 / x`. Use it when you need to divide by `x` later.
- **Call:** `ricemath.padic.inverse(x)`. With two outputs: `[result, err] = ricemath.padic.inverse(x)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `x` | struct (p, unit, val, prec) | none | a p-adic number that is not zero. |

- **Result:** V: p, unit, val, prec. The inverse, with the same relative precision.
- **Errors:** `x` is a zero. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Invert the unit modulo `p^precision` and negate the valuation.

### `is_isotropic`

- **In plain words:** Tells you whether a quadratic form can be zero for some input that is not all zeros.
- **Call:** `ricemath.padic.is_isotropic(diag)`. With two outputs: `[result, err] = ricemath.padic.is_isotropic(diag)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `diag` | array of structs | none | 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits. |

- **Result:** double (integer; booleans are 0 or 1). `true` or `false`.
- **Errors:** `diag` is empty, too long or mixes primes, an entry is zero or has too few digits, or the determinant is out of range. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Use the size of the form, the discriminant and the Hasse invariant.

### `is_nth_power`

- **In plain words:** Tells you whether a number is an n-th power.
- **Call:** `ricemath.padic.is_nth_power(x, n)`. With two outputs: `[result, err] = ricemath.padic.is_nth_power(x, n)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `x` | struct (p, unit, val, prec) | none | a p-adic number that is not zero. The prime is at most 2^20. |
  | `n` | numeric scalar (double, uint64 or int64) | none | a whole number from 1 up, not divisible by the prime. |

- **Result:** double (integer; booleans are 0 or 1). `true` or `false`.
- **Errors:** `x` is a zero, the prime is above 2^20, or `n` is 0 or divisible by the prime. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Check that `n` divides the valuation and that the residue is an n-th power.

### `is_square`

- **In plain words:** Tells you whether a p-adic number has a square root. Use it when you do not need the root itself.
- **Call:** `ricemath.padic.is_square(x)`. With two outputs: `[result, err] = ricemath.padic.is_square(x)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `x` | struct (p, unit, val, prec) | none | a p-adic number. For prime 2, it needs at least 3 good digits. |

- **Result:** double (integer; booleans are 0 or 1). `true` or `false`. A zero gives `true`.
- **Errors:** Prime 2 with an even valuation and fewer than 3 good digits. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Check that the valuation is even and the unit is a square.

### `log`

- **In plain words:** Gives the p-adic logarithm of a number. Use it to turn products into sums.
- **Call:** `ricemath.padic.log(x)`. With two outputs: `[result, err] = ricemath.padic.log(x)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `x` | struct (p, unit, val, prec) | none | a p-adic number that is not zero. |

- **Result:** V: p, unit, val, prec. A p-adic number known to the relative precision of `x`.
- **Errors:** `x` is a zero. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Use the series on the unit part. The factors `p` and `-1` give 0.

### `mahler_coefficients`

- **In plain words:** Turns a list of sample values `f(0), f(1), ...` into the Mahler coefficients, which describe a function on whole numbers.
- **Call:** `ricemath.padic.mahler_coefficients(values)`. With two outputs: `[result, err] = ricemath.padic.mahler_coefficients(values)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `values` | array of structs | none | 1 to 64 p-adic numbers with one prime. |

- **Result:** V column. The count written (same as the input length).
- **Errors:** `values` is empty, longer than 64, or mixes primes; `out` is too short; or a step overflows the power range. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Take repeated forward differences.

### `mahler_values`

- **In plain words:** Does the reverse of `mahler_coefficients`: it turns the coefficients back into the sample values.
- **Call:** `ricemath.padic.mahler_values(values)`. With two outputs: `[result, err] = ricemath.padic.mahler_values(values)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `values` | array of structs | none | `coeffs`: 1 to 64 p-adic numbers with one prime. `out`: a list at least as long. |

- **Result:** V column. The count written.
- **Errors:** `coeffs` is empty, longer than 64, or mixes primes; `out` is too short; or a step overflows. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Sum with binomial weights, in place.

### `morita_gamma`

- **In plain words:** Gives Morita's p-adic gamma function, a smooth stand-in for the factorial on p-adic numbers. It is not the usual gamma function.
- **Call:** `ricemath.padic.morita_gamma(x)`. With two outputs: `[result, err] = ricemath.padic.morita_gamma(x)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `x` | struct (p, unit, val, prec) | none | a p-adic number with a prime up to 2^20, a valuation of 0 or more, and an absolute precision of at least 1. |

- **Result:** V: p, unit, val, prec. A unit (valuation 0). Its precision is capped near 2^20 residues.
- **Errors:** The prime is above 2^20, the valuation is negative, or the absolute precision is below 1. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  x = ricemath.padic.from_rational(5, 1, 3, 4);
  gamma = ricemath.padic.morita_gamma(x);
  fprintf('morita_gamma val=%.12g unit=%.12g prec=%.12g\n', gamma.val, gamma.unit, gamma.prec);
  ```

  ```text
  morita_gamma val=0 unit=216 prec=4
  ```

- **Method:** Multiply the integers below `n` that `p` does not divide, with a sign, and extend by continuity.

### `mul`

- **In plain words:** Multiplies two p-adic numbers.
- **Call:** `ricemath.padic.mul(a, b)`. With two outputs: `[result, err] = ricemath.padic.mul(a, b)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `a` | struct (p, unit, val, prec) | none | p-adic numbers with the same prime. |
  | `b` | struct (p, unit, val, prec) | none | p-adic numbers with the same prime. |

- **Result:** V: p, unit, val, prec. The product. It keeps the smaller relative precision (number of good digits).
- **Errors:** The primes differ, or the result power is out of range. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Multiply the units, add the valuations and cut to the smaller precision.

### `neg`

- **In plain words:** Flips the sign of a p-adic number.
- **Call:** `ricemath.padic.neg(x)`. With two outputs: `[result, err] = ricemath.padic.neg(x)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `x` | struct (p, unit, val, prec) | none | a p-adic number. |

- **Result:** V: p, unit, val, prec. The negative of `x`, with the same precision.
- **Errors:** It never fails. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Subtract the unit from `p^precision` and keep the valuation.

### `new`

- **In plain words:** Builds a p-adic number when you already know its valuation, its unit and its precision.
- **Call:** `ricemath.padic.new(p, val, unit, prec)`. With two outputs: `[result, err] = ricemath.padic.new(p, val, unit, prec)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `p` | numeric scalar (double, uint64 or int64) | none | a prime. |
  | `val` | numeric scalar (double, uint64 or int64) | none | the power of `p`, from -2^30 to 2^30. |
  | `unit` | numeric scalar (double, uint64 or int64) | none | a whole number below `p^prec` that `p` does not divide (or 0 for a zero). |
  | `prec` | numeric scalar (double, uint64 or int64) | base-p digits | the digit count, `p^prec` at most 2^62. |

- **Result:** V: p, unit, val, prec. A p-adic number.
- **Errors:** `p` is not prime, `val` is out of range, `prec` does not fit `unit`, or `unit` is not below `p^prec` or is divisible by `p`. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Check the inputs and store them.

### `newton_polygon`

- **In plain words:** Draws the "Newton polygon" of a polynomial: a lower outline that shows how big the roots are.
- **Call:** `ricemath.padic.newton_polygon(p, coeffs)`. With two outputs: `[result, err] = ricemath.padic.newton_polygon(p, coeffs)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `p` | numeric scalar (double, uint64 or int64) | none | a prime. |
  | `coeffs` | numeric vector | none | 1 to 33 whole numbers, not all 0. |

- **Result:** struct column: degree, valuation (double). The count of corner points written. Each is a pair (index, valuation).
- **Errors:** `p` is not prime, `coeffs` is empty, too long or all zero, or `out` is too short. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Take the lower convex hull of the points (index, valuation of the coefficient).

### `nth_root`

- **In plain words:** Finds an n-th root of a number, when one exists.
- **Call:** `ricemath.padic.nth_root(x, n)`. With two outputs: `[result, err] = ricemath.padic.nth_root(x, n)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `x` | struct (p, unit, val, prec) | none | a p-adic number that is not zero, with a valuation that `n` divides. The prime is at most 2^20. |
  | `n` | numeric scalar (double, uint64 or int64) | none | a whole number from 1 up, not divisible by the prime. |

- **Result:** V: p, unit, val, prec. A root with the relative precision of `x`.
- **Errors:** `x` is a zero or not an n-th power, the prime is above 2^20, or `n` is 0 or divisible by the prime. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Take the root of the residue, then lift it with Newton's method.

### `nth_root_count`

- **In plain words:** Counts how many n-th roots of 1 exist in the p-adic numbers.
- **Call:** `ricemath.padic.nth_root_count(p, n)`. With two outputs: `[result, err] = ricemath.padic.nth_root_count(p, n)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `p` | numeric scalar (double, uint64 or int64) | none | a prime up to 2^20. |
  | `n` | numeric scalar (double, uint64 or int64) | none | a whole number from 1 up, not divisible by `p`. |

- **Result:** uint64. A count. It is the greatest common divisor of `n` and `p - 1` (1 for prime 2).
- **Errors:** `p` is not prime or is above 2^20, or `n` is 0 or divisible by `p`. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Compute the greatest common divisor.

### `padic_abs`

- **In plain words:** Tells you how "big" a fraction is when you look at it through your prime. A number with many factors of `p` counts as small.
- **Call:** `ricemath.padic.padic_abs(p, num, den)`. With two outputs: `[result, err] = ricemath.padic.padic_abs(p, num, den)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `p` | numeric scalar (double, uint64 or int64) | none | a prime. |
  | `num` | numeric scalar (double, uint64 or int64) | none | whole numbers, the top and bottom of the fraction. `den` may not be 0. |
  | `den` | numeric scalar (double, uint64 or int64) | none | whole numbers, the top and bottom of the fraction. `den` may not be 0. |

- **Result:** out_num, out_den (wide integer records). An exact fraction `(top, bottom)`. Zero gives `(0, 1)`.
- **Errors:** `p` is not prime, `den` is 0, or the answer does not fit in 128 bits. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Find the valuation `v` and return `p` to the power `-v` as a fraction.

### `pow`

- **In plain words:** Raises a p-adic number to a whole power. A negative power divides.
- **Call:** `ricemath.padic.pow(x, e)`. With two outputs: `[result, err] = ricemath.padic.pow(x, e)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `x` | struct (p, unit, val, prec) | none | a p-adic number. |
  | `e` | numeric scalar (double, uint64 or int64) | none | a whole number (64 bits), positive, zero or negative. |

- **Result:** V: p, unit, val, prec. `x` to the power `e`, with the same relative precision.
- **Errors:** `x` is a zero and `e` is 0 or less, or the result power is out of range. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Repeated squaring modulo `p^precision`.

### `principal_root`

- **In plain words:** Finds the n-th root of a number that is close to 1.
- **Call:** `ricemath.padic.principal_root(x, n)`. With two outputs: `[result, err] = ricemath.padic.principal_root(x, n)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `x` | struct (p, unit, val, prec) | none | a unit that is 1 modulo `p` (modulo 4 for prime 2). |
  | `n` | numeric scalar (double, uint64 or int64) | none | a whole number from 1 up, not divisible by `p`. |

- **Result:** V: p, unit, val, prec. The one root that is also close to 1.
- **Errors:** `x` is a zero or not close to 1, or `n` is 0 or divisible by `p`. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Raise `x` to the inverse of `n` modulo `p^precision`.

### `principal_unit`

- **In plain words:** Strips the power of `p` and the root-of-1 factor from a number, and leaves the part that is close to 1.
- **Call:** `ricemath.padic.principal_unit(x)`. With two outputs: `[result, err] = ricemath.padic.principal_unit(x)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `x` | struct (p, unit, val, prec) | none | a p-adic number that is not zero. |

- **Result:** V: p, unit, val, prec. A number that is 1 modulo `p` (modulo 4 for prime 2).
- **Errors:** `x` is a zero. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Divide by the Teichmuller factor of the unit.

### `rational_valuation`

- **In plain words:** Tells you how many times your prime divides a fraction. A negative answer means the prime divides the bottom part more often.
- **Call:** `ricemath.padic.rational_valuation(p, num, den)`. With two outputs: `[result, err] = ricemath.padic.rational_valuation(p, num, den)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `p` | numeric scalar (double, uint64 or int64) | none | a prime. |
  | `num` | numeric scalar (double, uint64 or int64) | none | whole numbers, the top and the bottom of the fraction. Neither may be 0. |
  | `den` | numeric scalar (double, uint64 or int64) | none | whole numbers, the top and the bottom of the fraction. Neither may be 0. |

- **Result:** double (integer; booleans are 0 or 1). A whole number, positive, zero or negative.
- **Errors:** `p` is not prime, `den` is 0, or `num` is 0. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Count the factors of `p` in `num` and subtract the count for `den`.

### `root_valuations`

- **In plain words:** Tells you the sizes of the roots of a polynomial without finding them.
- **Call:** `ricemath.padic.root_valuations(p, coeffs)`. With two outputs: `[result, err] = ricemath.padic.root_valuations(p, coeffs)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `p` | numeric scalar (double, uint64 or int64) | none | a prime. |
  | `coeffs` | numeric vector | none | 1 to 33 whole numbers, not all 0. |

- **Result:** struct column: numerator (int64), denominator (uint64), multiplicity (double). The count of triples (top, bottom, count): a size as a fraction and how many roots have it.
- **Errors:** `p` is not prime, `coeffs` is empty, too long or all zero, or `out` is too short. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Read the slopes of the Newton polygon.

### `roots_in_zp`

- **In plain words:** Finds every root in the p-adic whole numbers, even double roots.
- **Call:** `ricemath.padic.roots_in_zp(p, coeffs, prec)`. With two outputs: `[result, err] = ricemath.padic.roots_in_zp(p, coeffs, prec)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `p` | numeric scalar (double, uint64 or int64) | none | a prime up to 2^20. |
  | `coeffs` | numeric vector | none | 1 to 33 whole numbers, degree at most 32. |
  | `prec` | numeric scalar (double, uint64 or int64) | base-p digits | digits, at least 1. |

- **Result:** V column. The count of roots found.
- **Errors:** An input is out of range, every coefficient is divisible by `p`, a repeated root cannot be resolved, or the work modulus is above 2^62. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Search digit by digit and lift each branch.

### `roots_mod_p`

- **In plain words:** Finds every whole number from 0 to `p - 1` that makes the polynomial divisible by `p`. These are the starting points for exact roots.
- **Call:** `ricemath.padic.roots_mod_p(p, coeffs)`. With two outputs: `[result, err] = ricemath.padic.roots_mod_p(p, coeffs)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `p` | numeric scalar (double, uint64 or int64) | none | a prime up to 2^20. |
  | `coeffs` | numeric vector | none | 1 to 33 whole numbers (64 bits). |

- **Result:** uint64 column. The count of roots, listed once each in rising order.
- **Errors:** `p` is out of range, `coeffs` is empty or too long, `out` is too short, or every coefficient is divisible by `p`. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Test every residue.

### `simple_roots`

- **In plain words:** Finds every simple root in the p-adic whole numbers, with many digits.
- **Call:** `ricemath.padic.simple_roots(p, coeffs, prec)`. With two outputs: `[result, err] = ricemath.padic.simple_roots(p, coeffs, prec)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `p` | numeric scalar (double, uint64 or int64) | none | a prime up to 2^20. |
  | `coeffs` | numeric vector | none | 1 to 33 whole numbers. |
  | `prec` | numeric scalar (double, uint64 or int64) | base-p digits | digits, at least 1, `p^prec` at most 2^62. |

- **Result:** V column. The count of roots, in order modulo `p`. Double roots are skipped.
- **Errors:** An input is out of range, or every coefficient is divisible by `p`. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Find roots modulo `p` and lift each with Newton's method.

### `sqrt`

- **In plain words:** Finds a square root of a p-adic number, if one exists.
- **Call:** `ricemath.padic.sqrt(x)`. With two outputs: `[result, err] = ricemath.padic.sqrt(x)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `x` | struct (p, unit, val, prec) | none | a p-adic number. For prime 2, it needs at least 3 good digits. |

- **Result:** V: p, unit, val, prec. A root. For odd primes it keeps the precision. For prime 2 it loses one digit.
- **Errors:** `x` has an odd valuation, its unit is not a square, or (prime 2) it has fewer than 3 good digits. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Newton's method on the unit, then halve the valuation.

### `square_class`

- **In plain words:** Sorts a number into its "square class": two numbers share a class when one is the other times a square.
- **Call:** `ricemath.padic.square_class(x)`. With two outputs: `[result, err] = ricemath.padic.square_class(x)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `x` | struct (p, unit, val, prec) | none | a nonzero p-adic number. For prime 2, it needs at least 3 good digits. |

- **Result:** wide signed integer: lo, hi (uint64). A small whole number that stands for the class.
- **Errors:** `x` is a zero, or prime 2 has too few digits. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Look at the valuation and the unit modulo 8 (prime 2) or the residue (odd prime).

### `sub`

- **In plain words:** Subtracts one p-adic number from another. A zero answer means only that the two agree to their precision.
- **Call:** `ricemath.padic.sub(a, b)`. With two outputs: `[result, err] = ricemath.padic.sub(a, b)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `a` | struct (p, unit, val, prec) | none | p-adic numbers with the same prime. |
  | `b` | struct (p, unit, val, prec) | none | p-adic numbers with the same prime. |

- **Result:** V: p, unit, val, prec. The difference. It keeps the smaller absolute precision.
- **Errors:** The primes differ, or the result power is out of range. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Add `a` and the negation of `b`.

### `teichmuller`

- **In plain words:** Gives the "cleanest" p-adic number that has the same last digit as `a`. Use it when you need a root of 1 that matches a residue.
- **Call:** `ricemath.padic.teichmuller(p, a, prec)`. With two outputs: `[result, err] = ricemath.padic.teichmuller(p, a, prec)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `p` | numeric scalar (double, uint64 or int64) | none | a prime. |
  | `a` | struct (p, unit, val, prec) | none | a whole number from 0 to `p - 1`. |
  | `prec` | numeric scalar (double, uint64 or int64) | base-p digits | digits to keep, at least 1, `p^prec` at most 2^62. |

- **Result:** V: p, unit, val, prec. A p-adic number. Input 0 gives a zero.
- **Errors:** `p` is not prime, `a` is `p` or more, `prec` is 0, or `p^prec` is more than 2^62. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Raise `a` to the power `p` again and again until the digits stop changing.

### `to_rational`

- **In plain words:** Finds the small fraction that a p-adic number stands for. Use it to get a readable answer back.
- **Call:** `ricemath.padic.to_rational(x)`. With two outputs: `[result, err] = ricemath.padic.to_rational(x)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `x` | struct (p, unit, val, prec) | none | a p-adic number with enough digits to hold the fraction. |

- **Result:** out_num, out_den (wide integer records). A pair `(top, bottom)` with the bottom above 0.
- **Errors:** No small enough fraction fits the digits, or the numbers do not fit 128 bits. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Rational reconstruction: find the fraction whose parts are at most the square root of half the modulus.

### `unit_power`

- **In plain words:** Raises a number that is close to 1 to a p-adic power, not just a whole power.
- **Call:** `ricemath.padic.unit_power(x, a)`. With two outputs: `[result, err] = ricemath.padic.unit_power(x, a)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `x` | struct (p, unit, val, prec) | none | a unit that is 1 modulo `p` (modulo 4 for prime 2). |
  | `a` | struct (p, unit, val, prec) | none | a p-adic number with the same prime and valuation 0 or more. |

- **Result:** V: p, unit, val, prec. A p-adic number.
- **Errors:** `x` is not close to 1, `a` has a negative valuation, or the primes differ. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Raise `x` to a whole power that agrees with `a` to the needed digits.

### `valuation` (of a whole number)

- **In plain words:** Tells you how many times your prime divides a whole number. Use it when you want to know how "p-heavy" a number is.
- **Call:** `ricemath.padic.valuation(p, n)`. With two outputs: `[result, err] = ricemath.padic.valuation(p, n)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `p` | numeric scalar (double, uint64 or int64) | none | a prime number, up to 2^64. |
  | `n` | numeric scalar (double, uint64 or int64) | none | a whole number, not zero (up to 128 bits). |

- **Result:** double (integer; booleans are 0 or 1). A count of factors, 0 or more.
- **Errors:** `p` is not prime, or `n` is 0 (a count would never end). The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Example:**

  ```matlab
  fprintf('valuation=%.12g\n', ricemath.padic.valuation(5, 125));
  ```

  ```text
  valuation=3
  ```

- **Method:** Divide `n` by `p` again and again and count the divisions.

### `version`

- **In plain words:** This helper belongs to the MATLAB and Octave code. It gives information about the library or its errors.
- **Call:** `ricemath.padic.version()`. With two outputs: `[result, err] = ricemath.padic.version()`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | (none) | | | The call takes no input. |

- **Result:** character string. 
- **Errors:** It gives no error for valid input. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** 

### `zero`

- **In plain words:** Builds a zero that is known only up to a power of `p`, written `O(p^a)`.
- **Call:** `ricemath.padic.zero(p, absolute_precision)`. With two outputs: `[result, err] = ricemath.padic.zero(p, absolute_precision)`.
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `p` | numeric scalar (double, uint64 or int64) | none | a prime. |
  | `absolute_precision` | numeric scalar (double, uint64 or int64) | base-p digits | a whole number from -2^30 to 2^30. |

- **Result:** V: p, unit, val, prec. A zero with that precision.
- **Errors:** `p` is not prime, or the precision is out of range. The identifier is `ricemath:padic:<kind>`, for example `ricemath:padic:invalid_input` or `ricemath:padic:no_value`. Correct the input, or catch the error with `try ... catch err, disp(err.identifier), end`.
- **Method:** Store the zero with no digits.


Not in this language: valuation (the method of a p-adic number). Read the field `x.val` of the struct instead.

Not in this language: prime, unit, precision, absolute_precision, is_zero (methods of a p-adic number). Read the fields `x.p`, `x.unit` and `x.prec` of the struct instead.

## Errors

Every wrapper supports `result = ricemath.padic.from_integer(5, 1, 4)` and `[result, err] = ricemath.padic.from_integer(4, 1, 4)`. With one output, a C error throws an error with the identifier `ricemath:padic:<kind_name>`. The kinds are `invalid_input`, `no_value`, `null_pointer`, `panic` and `unknown_error`. Catch it with `try ... catch err ... end` and read `err.identifier`. With two outputs, the call returns `err` with the fields `status`, `kind_name` and `reason`.

## Number types

The core uses exact integers without floating point. Primes, units, digits and unsigned 64-bit results stay `uint64`; signed slope numerators stay `int64`; smaller integers use double exactly. Wide records contain `lo`, `hi` (`uint64`), the low/high 64 bits, using two's complement for signed values. An `i128` argument accepts this record. Do not convert wide words or large units to double. The example's `%.12g` prints small integers, not a large-integer serialization. Replays compare exact bits without tolerance; C outputs and error details belong to each call.

## Accuracy

The library uses exact integers. It does not use floating point. A test compares each result of the MATLAB and Octave code, bit for bit, with the result of the Rust core. The largest error is 0: every compared value is equal.

## Release notes

### Unreleased
- No user-visible change after 0.1.1 yet.
### 0.1.1 (2026-12-08)
- Rust crate `ricemath-padic` 0.1.1 on crates.io. The functions are the same as in 0.1.0.
- Python package `pyrmathpadic` 0.1.1 (released 2026-12-10).
- JavaScript and TypeScript package `@ricemath/padic` 0.1.1 (released 2026-12-11).
- The C library, the Go package, the Perl module, the MATLAB and Octave code and the Excel add-in are in this repository. They are in no package registry. Build them from a checkout.
### 0.1.0 (2026-12-08)
- First release of the Rust crate `ricemath-padic` on crates.io.
- The `Padic` type: a p-adic number with an exact count of known digits. The valuation limit is 2^30 and the modulus limit is 2^62.
- Valuations: `valuation`, `rational_valuation`, `factorial_valuation`, `binomial_valuation`, `padic_abs`.
- Making numbers: `from_integer`, `from_rational`, `from_digits`, `teichmuller`.
- Arithmetic: `add`, `sub`, `neg`, `mul`, `div`, `inverse`, `pow`.
- Digits and fractions: `digits`, `to_rational`, `mahler_coefficients`, `mahler_values`.
- Special functions: `morita_gamma`, `factorial_unit`, `factorial_padic`, `binomial_padic`.
- Polynomial roots: `roots_mod_p`, `hensel_lift`, `hensel_lift_general`, `simple_roots`, `newton_polygon`, `root_valuations`, `roots_in_zp`.
- Squares and quadratic forms: `sqrt`, `is_square`, `hilbert_symbol`, `square_class`, `form_discriminant`, `hasse_invariant`, `is_isotropic`.
- Logarithm, exponential and n-th roots: `log`, `exp`, `principal_unit`, `unit_power`, `principal_root`, `nth_root_count`, `is_nth_power`, `nth_root`.
- Every function has a plain-words page: `docs/pages/functions.md`.
- Every result is exact. The tests compare each result with values from independent routes.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-padic/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-padic/issues).

## Technical notes

The gate runs `python3 -I tools/matlab/gen_mex.py --check`, then miss_hit `mh_style`, `mh_lint`, `mh_metric` on `matlab/` (`--ci` where supported). Configuration sets script names and metric limits. Exceptions use `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`, never a whole-pass suppression. Gateway C lint uses GCC warnings/static analysis, clang-tidy and cppcheck when available, with project configuration and Octave headers.

After building the MEX, the gate generates independent native Rust fixture results and runs Octave:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-padic-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_PADIC_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`matlab/tests/run_tests.m` runs every `test_*.m` file's `%!test` blocks. `test_replay.m` compares exact bits, codes and core fields with Rust, including errors and edge cases. `test_docs.m` checks the script, output and API names, and names changed output lines. `test_pkg.m` builds, installs, loads, calls and uninstalls in a child process with temporary prefix/list, verifies installed paths, and cleans up with `onCleanup` in under one minute. Parent settings and the user's package store remain untouched. README adds one MATLAB/Octave bullet beside other bindings.

**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
