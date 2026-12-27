# ricemath-padic, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-padic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-padic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-padic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-padic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-padic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-padic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-padic/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-padic/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-padic/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-padic/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-padic/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-padic/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-padic/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-padic/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/under-construction.md#vb)

`ricemath-padic` is a library for a kind of number called a p-adic number. A p-adic number is a way to look at whole numbers and fractions through one prime number `p`. Two numbers are "close" when their difference is divisible by many factors of `p`. The library keeps an exact count of the digits that you know, so the answer never claims more than the data supports. People use it in number theory and computer algebra. Example: you want a square root of 2 that works modulo 7, then modulo 49, then modulo 343. The library finds the root 3 modulo 7 and improves it to as many digits as you ask for. All results are exact.

The C library is the crate `ricemath-padic-capi`. It is a thin layer over the Rust crate: each result equals the Rust result, it keeps no state and it does not allocate. The header `ricemath_padic.h` also works in C++: it has `extern "C"` guards.

## Install

To build the C library from source, use a checkout of this repository. You need a C compiler (C99 or later) and a Rust toolchain (Rust 1.85 or later). The commands below are for Linux.

The shared library names itself by its file name (`libricemath_padic_capi.so` on Linux, `@rpath/libricemath_padic_capi.dylib` on macOS), not by a folder of the build machine. A program finds it through an rpath set at link time, or through a standard folder such as `/usr/local/lib` after it is installed there.

```sh
cargo build --release -p ricemath-padic-capi
```

This makes `target/release/libricemath_padic_capi.a` (static) and a shared library. The import line is:

```c
#include "ricemath_padic.h"
```

Link with the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_padic_capi.a -ldl -lpthread -lm
```

Or link with the shared library (set `LD_LIBRARY_PATH=target/release` to run the program):

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_padic_capi -lm
```

For firmware (no `std`), build one Rust static library. It holds the panic handler:

```sh
cargo rustc --release -p ricemath-padic-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

The header `capi/include/ricemath_padic.h` is generated. Do not edit it by hand.

## Prebuilt archives

Download C library archives from [GitHub Releases](https://github.com/ricemath/ricemath-padic/releases).
Each archive contains the C99 header in `include/` and the libraries in `lib/`.
It also contains `LICENSE-MIT`, `LICENSE-APACHE`, and `NOTICE`.
Unix archives contain shared and static libraries.
Windows archives contain a DLL and its import library.
They also contain the static library if the build produces it.

The archive name is `ricemath-padic-capi-<version>-<target>.tar.gz`.
Windows uses `ricemath-padic-capi-<version>-<target>.zip`.
The archives for a fixed processor level have the level at the end of the name: `ricemath-padic-capi-<version>-<target>-<level>`.

| Target | System |
|---|---|
| `x86_64-unknown-linux-gnu` | Linux, x86-64, glibc |
| `aarch64-unknown-linux-gnu` | Linux, Arm64, glibc |
| `x86_64-apple-darwin` | macOS, Intel |
| `aarch64-apple-darwin` | macOS, Apple silicon |
| `x86_64-pc-windows-msvc` | Windows, x86-64, MSVC |
| `aarch64-pc-windows-msvc` | Windows, Arm64, MSVC |

There are 10 archives. The normal archive of each target is the first choice and is recommended.
It runs on every processor of its target.

| Archive | Processor level | Use |
|---|---|---|
| `<target>` (normal) | baseline | Recommended. Runs on every processor of the target. |
| `x86_64-unknown-linux-gnu-x86-64-v3`, `x86_64-pc-windows-msvc-x86-64-v3` | x86-64-v3 | Only on processors with AVX2, BMI2 and FMA. |
| `x86_64-unknown-linux-gnu-x86-64-v4`, `x86_64-pc-windows-msvc-x86-64-v4` | x86-64-v4 | Only on processors with AVX-512. |

The level builds use `-C target-feature=-fma`, so results are bit-equal to the normal archive.
A level archive is replayed against the results of the normal build before release.
If a build machine has no x86-64-v4, the archive is built and not run. The release text then lists it as `built and not run`.

To see the level of a processor on Linux, run `/lib64/ld-linux-x86-64.so.2 --help`.
The list at the end shows `x86-64-v3 (supported, searched)` and `x86-64-v4 (supported, searched)` for the levels that the processor has.
A program stops on a processor below the level of its archive.

Download `SHA256SUMS.txt` from the same release.
Put it and the archives in one directory.
Run this command with all ten archives present:

```sh
sha256sum -c SHA256SUMS.txt
```

Check that each line ends with `OK` before you extract an archive.
To check only the archives that you downloaded, use `sha256sum --ignore-missing -c SHA256SUMS.txt`.
Use a SHA-256 tool on systems that do not provide `sha256sum`.
Use `include/` as the compiler include path.
Use `lib/` as the linker library path.
Make the shared library available to the system loader when you run your program.
On Windows, link with `ricemath_padic_capi.dll.lib` and keep the DLL beside the program.

Tag pushes for `v<version>` or `c-v<version>` attach these files to the tag release.
A manual workflow run builds archives as workflow artifacts.
A manual run does not create or change a release.

## Quick start

The examples on this page use these helpers. Each example runs in its own block after them.

<!-- prelude of the examples -->
```c
#include "ricemath_padic.h"
#include <stdio.h>
#define LL(x) ((unsigned long long)(x))
#define I(x) ((long long)(x).lo)
static const rm_padic_value A = {7, 3, 0, 4}; /* 3 + O(7^4) */
static const rm_padic_value B = {7, 5, 0, 4}; /* 5 + O(7^4) */
static void show(int32_t code, const rm_padic_value *x) {
    if (code != 0) {
        (void)printf("code=%d kind=%s\n", code, rm_padic_error_kind_name(code));
    } else {
        (void)printf("p=%llu val=%d unit=%llu prec=%u\n", LL(x->p), x->val, LL(x->unit), x->prec);
    }
}
```

A program that gets a result: 3 + 5 in the 7-adic numbers.

<!-- example: quick-start -->
```c
rm_padic_value r = {0, 0, 0, 0};
int32_t code = rm_padic_add(&A, &B, &r, NULL);
show(code, &r);
```

```text
p=7 val=0 unit=8 prec=4
```

A program that shows an error: the valuation of 0 is infinite, so `rm_padic_valuation` gives kind 2 (`no_value`). Read the reason in the detail struct.

<!-- example: quick-start-error -->
```c
rm_padic_int128 zero = rm_padic_int128_from_i64(0);
rm_padic_error_detail detail;
uint32_t v = 0;
int32_t code = rm_padic_valuation(2, &zero, &v, &detail);
(void)printf("code=%d kind=%s reason=%s\n", code, rm_padic_error_kind_name(code), detail.reason);
```

```text
code=2 kind=no_value reason=the valuation of 0 is infinite
```

The program `capi/examples/example.c` is a longer example. It prints the block below.

<!-- expected output of capi/examples/example.c -->
```text
from_rational code=0 val=0 unit=11204 prec=5
digits code=0 count=5: 4 4 4 4 4
to_rational code=0 18446744073709551614/3
valuation code=0 value=5
simple_roots code=0 count=2 units=108 235
sqrt code=0 val=0 unit=2166 prec=4
error code=2 kind=no_value position=- reason=the valuation of 0 is infinite
```

## Functions

A function is `rm_padic_<function>`. The arguments follow the order of the Rust function, then the outputs. Every function except `rm_padic_error_kind`, `rm_padic_error_kind_name` and `rm_padic_version` takes a last argument `rm_padic_error_detail *detail` that may be null. Each function returns an `int32_t` code (0 is success), except the status functions.

Rules for all functions:

- An input pointer is read only. The caller owns it. The library keeps no pointer after the call.
- An output pointer is written only on code 0. The caller owns the memory.
- A null pointer gives kind 3 (`null_pointer`), also at length 0. Only `detail` may be null.
- An input array is a pointer and a length. An output array is a pointer, a capacity and a `count` pointer. The library writes `count` values.
- A returned string is static. Do not free it.
- Use one `rm_padic_error_detail` for each call in progress. It must not overlap another argument.
- The library shares no state between threads.

Index:

[`valuation`](#valuation) | [`rational_valuation`](#rational_valuation) | [`factorial_valuation`](#factorial_valuation) | [`binomial_valuation`](#binomial_valuation) | [`padic_abs`](#padic_abs) | [`from_integer`](#from_integer) | [`from_rational`](#from_rational) | [`teichmuller`](#teichmuller) | [`from_digits`](#from_digits) | [`add`](#add) | [`sub`](#sub) | [`neg`](#neg) | [`mul`](#mul) | [`div`](#div) | [`inverse`](#inverse) | [`pow`](#pow) | [`digits`](#digits) | [`to_rational`](#to_rational) | [`mahler_coefficients`](#mahler_coefficients) | [`mahler_values`](#mahler_values) | [`morita_gamma`](#morita_gamma) | [`factorial_unit`](#factorial_unit) | [`factorial_padic`](#factorial_padic) | [`binomial_padic`](#binomial_padic) | [`roots_mod_p`](#roots_mod_p) | [`hensel_lift`](#hensel_lift) | [`hensel_lift_general`](#hensel_lift_general) | [`simple_roots`](#simple_roots) | [`newton_polygon`](#newton_polygon) | [`root_valuations`](#root_valuations) | [`roots_in_zp`](#roots_in_zp) | [`sqrt`](#sqrt) | [`is_square`](#is_square) | [`hilbert_symbol`](#hilbert_symbol) | [`square_class`](#square_class) | [`form_discriminant`](#form_discriminant) | [`hasse_invariant`](#hasse_invariant) | [`is_isotropic`](#is_isotropic) | [`log`](#log) | [`exp`](#exp) | [`principal_unit`](#principal_unit) | [`unit_power`](#unit_power) | [`principal_root`](#principal_root) | [`nth_root_count`](#nth_root_count) | [`is_nth_power`](#is_nth_power) | [`nth_root`](#nth_root) | [`new`](#new) | [`zero`](#zero) | [`error_kind`](#error_kind) | [`error_kind_name`](#error_kind_name) | [`version`](#version)

### `valuation`

- **In plain words:** Tells you how many times your prime divides a whole number. Use it when you want to know how "p-heavy" a number is.
- **Call:** `int32_t rm_padic_valuation(uint64_t p, const rm_padic_int128 *n, uint32_t *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `uint64_t` | none | the prime | a prime number, up to 2^64. |
| `n` | `const rm_padic_int128 *` | none | the whole number | a whole number, not zero (up to 128 bits). |
| `out` | `uint32_t *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `uint32_t *out`. A count of factors, 0 or more.
- **Errors:** `p` is not prime, or `n` is 0 (a count would never end). The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: valuation -->
```c
rm_padic_int128 n = rm_padic_int128_from_i64(96);
uint32_t v = 0;
int32_t code = rm_padic_valuation(2, &n, &v, NULL);
(void)printf("code=%d valuation=%u\n", code, v);
```

```text
code=0 valuation=5
```

- **Method:** Divide `n` by `p` again and again and count the divisions.

### `rational_valuation`

- **In plain words:** Tells you how many times your prime divides a fraction. A negative answer means the prime divides the bottom part more often.
- **Call:** `int32_t rm_padic_rational_valuation(uint64_t p, const rm_padic_int128 *num, const rm_padic_int128 *den, int32_t *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `uint64_t` | none | the prime | a prime. |
| `num` | `const rm_padic_int128 *` | none | top of a fraction | whole numbers, the top and the bottom of the fraction. Neither may be 0. |
| `den` | `const rm_padic_int128 *` | none | bottom of a fraction | whole numbers, the top and the bottom of the fraction. Neither may be 0. |
| `out` | `int32_t *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `int32_t *out`. A whole number, positive, zero or negative.
- **Errors:** `p` is not prime, `den` is 0, or `num` is 0. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: rational_valuation -->
```c
rm_padic_int128 num = rm_padic_int128_from_i64(18);
rm_padic_int128 den = rm_padic_int128_from_i64(4);
int32_t v = 0;
int32_t code = rm_padic_rational_valuation(3, &num, &den, &v, NULL);
(void)printf("code=%d valuation=%d\n", code, v);
```

```text
code=0 valuation=2
```

- **Method:** Count the factors of `p` in `num` and subtract the count for `den`.

### `factorial_valuation`

- **In plain words:** Tells you how many times your prime divides `n!` (1 x 2 x ... x n). You get the answer without building the huge product.
- **Call:** `int32_t rm_padic_factorial_valuation(uint64_t p, uint64_t n, uint64_t *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `uint64_t` | none | the prime | a prime. |
| `n` | `uint64_t` | none | the whole number | a whole number from 0 up to 2^64 - 1. |
| `out` | `uint64_t *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `uint64_t *out`. A count of factors, 0 or more.
- **Errors:** `p` is not prime. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: factorial_valuation -->
```c
uint64_t v = 0;
int32_t code = rm_padic_factorial_valuation(5, 100, &v, NULL);
(void)printf("code=%d valuation=%llu\n", code, LL(v));
```

```text
code=0 valuation=24
```

- **Method:** Add `n/p`, `n/p^2`, `n/p^3` and so on, each rounded down (Legendre's formula).

### `binomial_valuation`

- **In plain words:** Tells you how many times your prime divides "n choose k", the number of ways to pick `k` items from `n`.
- **Call:** `int32_t rm_padic_binomial_valuation(uint64_t p, uint64_t n, uint64_t k, uint64_t *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `uint64_t` | none | the prime | a prime. |
| `n` | `uint64_t` | none | the whole number | whole numbers with `k` not larger than `n`. |
| `k` | `uint64_t` | none | second whole number (the digit count of `a0` for `hensel_lift_general`) | whole numbers with `k` not larger than `n`. |
| `out` | `uint64_t *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `uint64_t *out`. A count of factors, 0 or more.
- **Errors:** `p` is not prime, or `k` is larger than `n`. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: binomial_valuation -->
```c
uint64_t v = 0;
int32_t code = rm_padic_binomial_valuation(2, 10, 3, &v, NULL);
(void)printf("code=%d valuation=%llu\n", code, LL(v));
```

```text
code=0 valuation=3
```

- **Method:** Take the count for `n!` and subtract the counts for `k!` and `(n-k)!`.

### `padic_abs`

- **In plain words:** Tells you how "big" a fraction is when you look at it through your prime. A number with many factors of `p` counts as small.
- **Call:** `int32_t rm_padic_padic_abs(uint64_t p, const rm_padic_int128 *num, const rm_padic_int128 *den, rm_padic_int128 *out_num, rm_padic_int128 *out_den, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `uint64_t` | none | the prime | a prime. |
| `num` | `const rm_padic_int128 *` | none | top of a fraction | whole numbers, the top and bottom of the fraction. `den` may not be 0. |
| `den` | `const rm_padic_int128 *` | none | bottom of a fraction | whole numbers, the top and bottom of the fraction. `den` may not be 0. |
| `out_num` | `rm_padic_int128 *` | none | top of the result fraction | not null |
| `out_den` | `rm_padic_int128 *` | none | bottom of the result fraction | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_int128 *out_num`, `rm_padic_int128 *out_den`. An exact fraction `(top, bottom)`. Zero gives `(0, 1)`.
- **Errors:** `p` is not prime, `den` is 0, or the answer does not fit in 128 bits. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: padic_abs -->
```c
rm_padic_int128 num = rm_padic_int128_from_i64(6);
rm_padic_int128 den = rm_padic_int128_from_i64(5);
rm_padic_int128 on = rm_padic_int128_from_i64(0);
rm_padic_int128 od = rm_padic_int128_from_i64(0);
int32_t code = rm_padic_padic_abs(3, &num, &den, &on, &od, NULL);
(void)printf("code=%d abs=%llu/%llu\n", code, LL(on.lo), LL(od.lo));
```

```text
code=0 abs=1/3
```

- **Method:** Find the valuation `v` and return `p` to the power `-v` as a fraction. ## Making p-adic numbers A p-adic number is a number with a fixed number of exact digits. These functions make one.

### `from_integer`

- **In plain words:** Turns a whole number into a p-adic number. Use it to enter your data.
- **Call:** `int32_t rm_padic_from_integer(uint64_t p, const rm_padic_int128 *n, uint32_t prec, rm_padic_value *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `uint64_t` | none | the prime | a prime. |
| `n` | `const rm_padic_int128 *` | none | the whole number | a whole number (128 bits). |
| `prec` | `uint32_t` | digits in base `p` | number of known digits | how many base-`p` digits to keep, at least 1, and `p^prec` at most 2^62. |
| `out` | `rm_padic_value *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_value *out`. A p-adic number. The number 0 gives a zero with the stated precision.
- **Errors:** `p` is not prime, `prec` is 0, or `p^prec` is more than 2^62. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: from_integer -->
```c
rm_padic_value r = {0, 0, 0, 0};
rm_padic_int128 n = rm_padic_int128_from_i64(-5);
show(rm_padic_from_integer(7, &n, 4, &r, NULL), &r);
```

```text
p=7 val=0 unit=2396 prec=4
```

- **Method:** Reduce `n` modulo `p^prec` and store the digits.

### `from_rational`

- **In plain words:** Turns a fraction into a p-adic number. Use it when your data is a fraction such as 3/7.
- **Call:** `int32_t rm_padic_from_rational(uint64_t p, const rm_padic_int128 *num, const rm_padic_int128 *den, uint32_t prec, rm_padic_value *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `uint64_t` | none | the prime | a prime. |
| `num` | `const rm_padic_int128 *` | none | top of a fraction | whole numbers, the top and bottom. `den` may not be 0. |
| `den` | `const rm_padic_int128 *` | none | bottom of a fraction | whole numbers, the top and bottom. `den` may not be 0. |
| `prec` | `uint32_t` | digits in base `p` | number of known digits | digits to keep, at least 1, `p^prec` at most 2^62. |
| `out` | `rm_padic_value *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_value *out`. A p-adic number.
- **Errors:** `p` is not prime, `den` is 0, `prec` is 0, or `p^prec` is more than 2^62. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: from_rational -->
```c
rm_padic_value r = {0, 0, 0, 0};
rm_padic_int128 num = rm_padic_int128_from_i64(-2);
rm_padic_int128 den = rm_padic_int128_from_i64(3);
show(rm_padic_from_rational(7, &num, &den, 5, &r, NULL), &r);
```

```text
p=7 val=0 unit=11204 prec=5
```

- **Method:** Divide `num` by `den` using exact modular arithmetic.

### `teichmuller`

- **In plain words:** Gives the "cleanest" p-adic number that has the same last digit as `a`. Use it when you need a root of 1 that matches a residue.
- **Call:** `int32_t rm_padic_teichmuller(uint64_t p, uint64_t a, uint32_t prec, rm_padic_value *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `uint64_t` | none | the prime | a prime. |
| `a` | `uint64_t` | none | first number (a residue for `teichmuller`) | a whole number from 0 to `p - 1`. |
| `prec` | `uint32_t` | digits in base `p` | number of known digits | digits to keep, at least 1, `p^prec` at most 2^62. |
| `out` | `rm_padic_value *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_value *out`. A p-adic number. Input 0 gives a zero.
- **Errors:** `p` is not prime, `a` is `p` or more, `prec` is 0, or `p^prec` is more than 2^62. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: teichmuller -->
```c
rm_padic_value r = {0, 0, 0, 0};
show(rm_padic_teichmuller(7, 3, 4, &r, NULL), &r);
```

```text
p=7 val=0 unit=1354 prec=4
```

- **Method:** Raise `a` to the power `p` again and again until the digits stop changing.

### `from_digits`

- **In plain words:** Builds a p-adic number from its digits, lowest digit first.
- **Call:** `int32_t rm_padic_from_digits(uint64_t p, int32_t val, const uint64_t *digits, size_t digits_len, rm_padic_value *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `uint64_t` | none | the prime | a prime. |
| `val` | `int32_t` | power of `p` | the valuation | the power of `p` of the first digit, from -2^30 to 2^30. |
| `digits` | `const uint64_t *` | none | digits, lowest first | a list of 1 or more digits, each below `p`, with `p^length` at most 2^62. |
| `digits_len` | `size_t` | elements | length of `digits` | see the function description |
| `out` | `rm_padic_value *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_value *out`. A p-adic number.
- **Errors:** `p` is not prime, `val` is out of range, `digits` is empty, a digit is `p` or more, or there are too many digits. It also fails when the final power is out of range. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: from_digits -->
```c
rm_padic_value r = {0, 0, 0, 0};
const uint64_t d[3] = {3, 1, 2};
show(rm_padic_from_digits(7, 0, d, 3, &r, NULL), &r);
```

```text
p=7 val=0 unit=108 prec=3
```

- **Method:** Sum `digit[i] x p^i`, multiply by `p^val` and store the result in normal form. ## Doing arithmetic These functions add, multiply and divide p-adic numbers. Both numbers must use the same prime.

### `add`

- **In plain words:** Adds two p-adic numbers. The answer is only as exact as the less exact input.
- **Call:** `int32_t rm_padic_add(const rm_padic_value *a, const rm_padic_value *b, rm_padic_value *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_padic_value *` | none | first number (a residue for `teichmuller`) | p-adic numbers with the same prime. |
| `b` | `const rm_padic_value *` | none | second number | p-adic numbers with the same prime. |
| `out` | `rm_padic_value *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_value *out`. The sum. It keeps the smaller absolute precision.
- **Errors:** The primes differ, or the result power is out of range (beyond 2^30). The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: add -->
```c
rm_padic_value r = {0, 0, 0, 0};
show(rm_padic_add(&A, &B, &r, NULL), &r);
```

```text
p=7 val=0 unit=8 prec=4
```

- **Method:** Add the aligned digits and cut to the smaller precision.

### `sub`

- **In plain words:** Subtracts one p-adic number from another. A zero answer means only that the two agree to their precision.
- **Call:** `int32_t rm_padic_sub(const rm_padic_value *a, const rm_padic_value *b, rm_padic_value *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_padic_value *` | none | first number (a residue for `teichmuller`) | p-adic numbers with the same prime. |
| `b` | `const rm_padic_value *` | none | second number | p-adic numbers with the same prime. |
| `out` | `rm_padic_value *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_value *out`. The difference. It keeps the smaller absolute precision.
- **Errors:** The primes differ, or the result power is out of range. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: sub -->
```c
rm_padic_value r = {0, 0, 0, 0};
show(rm_padic_sub(&A, &B, &r, NULL), &r);
```

```text
p=7 val=0 unit=2399 prec=4
```

- **Method:** Add `a` and the negation of `b`.

### `neg`

- **In plain words:** Flips the sign of a p-adic number.
- **Call:** `int32_t rm_padic_neg(const rm_padic_value *x, rm_padic_value *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_padic_value *` | none | the p-adic number | a p-adic number. |
| `out` | `rm_padic_value *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_value *out`. The negative of `x`, with the same precision.
- **Errors:** It never fails. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: neg -->
```c
rm_padic_value r = {0, 0, 0, 0};
show(rm_padic_neg(&A, &r, NULL), &r);
```

```text
p=7 val=0 unit=2398 prec=4
```

- **Method:** Subtract the unit from `p^precision` and keep the valuation.

### `mul`

- **In plain words:** Multiplies two p-adic numbers.
- **Call:** `int32_t rm_padic_mul(const rm_padic_value *a, const rm_padic_value *b, rm_padic_value *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_padic_value *` | none | first number (a residue for `teichmuller`) | p-adic numbers with the same prime. |
| `b` | `const rm_padic_value *` | none | second number | p-adic numbers with the same prime. |
| `out` | `rm_padic_value *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_value *out`. The product. It keeps the smaller relative precision (number of good digits).
- **Errors:** The primes differ, or the result power is out of range. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: mul -->
```c
rm_padic_value r = {0, 0, 0, 0};
show(rm_padic_mul(&A, &B, &r, NULL), &r);
```

```text
p=7 val=0 unit=15 prec=4
```

- **Method:** Multiply the units, add the valuations and cut to the smaller precision.

### `div`

- **In plain words:** Divides one p-adic number by another.
- **Call:** `int32_t rm_padic_div(const rm_padic_value *a, const rm_padic_value *b, rm_padic_value *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_padic_value *` | none | first number (a residue for `teichmuller`) | p-adic numbers with the same prime. `b` may not be a zero. |
| `b` | `const rm_padic_value *` | none | second number | p-adic numbers with the same prime. `b` may not be a zero. |
| `out` | `rm_padic_value *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_value *out`. The quotient. It keeps the smaller relative precision.
- **Errors:** The primes differ, `b` is a zero, or the result power is out of range. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: div -->
```c
rm_padic_value r = {0, 0, 0, 0};
show(rm_padic_div(&A, &B, &r, NULL), &r);
```

```text
p=7 val=0 unit=961 prec=4
```

- **Method:** Multiply `a` by the inverse of the unit of `b`.

### `inverse`

- **In plain words:** Gives `1 / x`. Use it when you need to divide by `x` later.
- **Call:** `int32_t rm_padic_inverse(const rm_padic_value *x, rm_padic_value *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_padic_value *` | none | the p-adic number | a p-adic number that is not zero. |
| `out` | `rm_padic_value *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_value *out`. The inverse, with the same relative precision.
- **Errors:** `x` is a zero. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: inverse -->
```c
rm_padic_value r = {0, 0, 0, 0};
show(rm_padic_inverse(&A, &r, NULL), &r);
```

```text
p=7 val=0 unit=1601 prec=4
```

- **Method:** Invert the unit modulo `p^precision` and negate the valuation.

### `pow`

- **In plain words:** Raises a p-adic number to a whole power. A negative power divides.
- **Call:** `int32_t rm_padic_pow(const rm_padic_value *x, int64_t e, rm_padic_value *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_padic_value *` | none | the p-adic number | a p-adic number. |
| `e` | `int64_t` | none | the exponent | a whole number (64 bits), positive, zero or negative. |
| `out` | `rm_padic_value *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_value *out`. `x` to the power `e`, with the same relative precision.
- **Errors:** `x` is a zero and `e` is 0 or less, or the result power is out of range. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: pow -->
```c
rm_padic_value r = {0, 0, 0, 0};
show(rm_padic_pow(&A, 3, &r, NULL), &r);
```

```text
p=7 val=0 unit=27 prec=4
```

- **Method:** Repeated squaring modulo `p^precision`. ## Digits and fractions These functions look inside a p-adic number or rebuild a fraction from it.

### `digits`

- **In plain words:** Writes the digits of a p-adic number into your list, lowest digit first.
- **Call:** `int32_t rm_padic_digits(const rm_padic_value *x, uint64_t *out, size_t out_len, size_t *count, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_padic_value *` | none | the p-adic number | a p-adic number. |
| `out` | `uint64_t *` | see Result | the result | a list with room for at least `x.precision()` digits (at most 62). |
| `out_len` | `size_t` | elements | capacity of `out` | the library writes at most this many |
| `count` | `size_t *` | elements | the library writes the number of values here | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `uint64_t *out`, `size_t out_len`, `size_t *count`. The count of digits written. A zero writes none.
- **Errors:** `out` is too short. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: digits -->
```c
uint64_t d[8] = {0, 0, 0, 0, 0, 0, 0, 0};
size_t count = 0;
size_t i = 0;
int32_t code = rm_padic_digits(&B, d, 8, &count, NULL);
(void)printf("code=%d count=%llu:", code, LL(count));
for (i = 0; i < count; ++i) { (void)printf(" %llu", LL(d[i])); }
(void)printf("\n");
```

```text
code=0 count=4: 5 0 0 0
```

- **Method:** Read the unit in base `p`.

### `to_rational`

- **In plain words:** Finds the small fraction that a p-adic number stands for. Use it to get a readable answer back.
- **Call:** `int32_t rm_padic_to_rational(const rm_padic_value *x, rm_padic_int128 *out_num, rm_padic_int128 *out_den, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_padic_value *` | none | the p-adic number | a p-adic number with enough digits to hold the fraction. |
| `out_num` | `rm_padic_int128 *` | none | top of the result fraction | not null |
| `out_den` | `rm_padic_int128 *` | none | bottom of the result fraction | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_int128 *out_num`, `rm_padic_int128 *out_den`. A pair `(top, bottom)` with the bottom above 0.
- **Errors:** No small enough fraction fits the digits, or the numbers do not fit 128 bits. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: to_rational -->
```c
rm_padic_value x = {0, 0, 0, 0};
rm_padic_int128 num = rm_padic_int128_from_i64(-2);
rm_padic_int128 den = rm_padic_int128_from_i64(3);
rm_padic_int128 on = rm_padic_int128_from_i64(0);
rm_padic_int128 od = rm_padic_int128_from_i64(0);
int32_t code = rm_padic_from_rational(7, &num, &den, 5, &x, NULL);
if (code == 0) { code = rm_padic_to_rational(&x, &on, &od, NULL); }
(void)printf("code=%d %lld/%lld\n", code, I(on), I(od));
```

```text
code=0 -2/3
```

- **Method:** Rational reconstruction: find the fraction whose parts are at most the square root of half the modulus.

### `mahler_coefficients`

- **In plain words:** Turns a list of sample values `f(0), f(1), ...` into the Mahler coefficients, which describe a function on whole numbers.
- **Call:** `int32_t rm_padic_mahler_coefficients(const rm_padic_value *values, size_t len, rm_padic_value *out, size_t out_len, size_t *count, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `const rm_padic_value *` | none | input values | 1 to 64 p-adic numbers with one prime. |
| `len` | `size_t` | elements | length of `values` | at most 64 for the Mahler functions |
| `out` | `rm_padic_value *` | see Result | the result | a list at least as long. |
| `out_len` | `size_t` | elements | capacity of `out` | the library writes at most this many |
| `count` | `size_t *` | elements | the library writes the number of values here | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_value *out`, `size_t out_len`, `size_t *count`. The count written (same as the input length).
- **Errors:** `values` is empty, longer than 64, or mixes primes; `out` is too short; or a step overflows the power range. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: mahler_coefficients -->
```c
const rm_padic_value v[3] = {{7, 1, 0, 4}, {7, 2, 0, 4}, {7, 5, 0, 4}}; /* f(0), f(1), f(2) */
rm_padic_value out[3] = {{0, 0, 0, 0}, {0, 0, 0, 0}, {0, 0, 0, 0}};
size_t count = 0;
size_t i = 0;
int32_t code = rm_padic_mahler_coefficients(v, 3, out, 3, &count, NULL);
(void)printf("code=%d ", code);
(void)printf("count=%llu\n", LL(count));
for (i = 0; i < count; ++i) { show(0, &out[i]); }
```

```text
code=0 count=3
p=7 val=0 unit=1 prec=4
p=7 val=0 unit=1 prec=4
p=7 val=0 unit=2 prec=4
```

- **Method:** Take repeated forward differences.

### `mahler_values`

- **In plain words:** Does the reverse of `mahler_coefficients`: it turns the coefficients back into the sample values.
- **Call:** `int32_t rm_padic_mahler_values(const rm_padic_value *values, size_t len, rm_padic_value *out, size_t out_len, size_t *count, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `const rm_padic_value *` | none | input values | valid values; not null |
| `len` | `size_t` | elements | length of `values` | at most 64 for the Mahler functions |
| `out` | `rm_padic_value *` | see Result | the result | a list at least as long. |
| `out_len` | `size_t` | elements | capacity of `out` | the library writes at most this many |
| `count` | `size_t *` | elements | the library writes the number of values here | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_value *out`, `size_t out_len`, `size_t *count`. The count written.
- **Errors:** `coeffs` is empty, longer than 64, or mixes primes; `out` is too short; or a step overflows. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: mahler_values -->
```c
const rm_padic_value v[3] = {{7, 1, 0, 4}, {7, 2, 0, 4}, {7, 5, 0, 4}}; /* f(0), f(1), f(2) */
rm_padic_value out[3] = {{0, 0, 0, 0}, {0, 0, 0, 0}, {0, 0, 0, 0}};
size_t count = 0;
size_t i = 0;
int32_t code = rm_padic_mahler_values(v, 3, out, 3, &count, NULL);
(void)printf("code=%d ", code);
(void)printf("count=%llu\n", LL(count));
for (i = 0; i < count; ++i) { show(0, &out[i]); }
```

```text
code=0 count=3
p=7 val=0 unit=1 prec=4
p=7 val=0 unit=3 prec=4
p=7 val=0 unit=10 prec=4
```

- **Method:** Sum with binomial weights, in place. ## Special functions These functions are the p-adic versions of the factorial, the binomial and the gamma function.

### `morita_gamma`

- **In plain words:** Gives Morita's p-adic gamma function, a smooth stand-in for the factorial on p-adic numbers. It is not the usual gamma function.
- **Call:** `int32_t rm_padic_morita_gamma(const rm_padic_value *x, rm_padic_value *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_padic_value *` | none | the p-adic number | a p-adic number with a prime up to 2^20, a valuation of 0 or more, and an absolute precision of at least 1. |
| `out` | `rm_padic_value *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_value *out`. A unit (valuation 0). Its precision is capped near 2^20 residues.
- **Errors:** The prime is above 2^20, the valuation is negative, or the absolute precision is below 1. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: morita_gamma -->
```c
rm_padic_value r = {0, 0, 0, 0};
show(rm_padic_morita_gamma(&A, &r, NULL), &r);
```

```text
p=7 val=0 unit=2399 prec=4
```

- **Method:** Multiply the integers below `n` that `p` does not divide, with a sign, and extend by continuity.

### `factorial_unit`

- **In plain words:** Gives `n!` with all factors of `p` removed. Use it when only the part that `p` does not divide matters.
- **Call:** `int32_t rm_padic_factorial_unit(uint64_t p, uint64_t n, uint32_t prec, rm_padic_value *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `uint64_t` | none | the prime | a prime up to 2^20. |
| `n` | `uint64_t` | none | the whole number | a whole number up to 2^64 - 1. |
| `prec` | `uint32_t` | digits in base `p` | number of known digits | digits, at least 1, with `p^prec` at most 2^20. |
| `out` | `rm_padic_value *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_value *out`. A p-adic number with valuation 0 and precision `prec`.
- **Errors:** `p` is not prime or is above 2^20, or `prec` is out of range. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: factorial_unit -->
```c
rm_padic_value r = {0, 0, 0, 0};
show(rm_padic_factorial_unit(7, 10, 4, &r, NULL), &r);
```

```text
p=7 val=0 unit=2185 prec=4
```

- **Method:** Multiply complete blocks of residues modulo `p^prec` and recurse on `n/p`.

### `factorial_padic`

- **In plain words:** Gives `n!` as a p-adic number, with both the power of `p` and the digits.
- **Call:** `int32_t rm_padic_factorial_padic(uint64_t p, uint64_t n, uint32_t prec, rm_padic_value *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `uint64_t` | none | the prime | a prime up to 2^20. |
| `n` | `uint64_t` | none | the whole number | a whole number. |
| `prec` | `uint32_t` | digits in base `p` | number of known digits | digits, at least 1, with `p^prec` at most 2^20. |
| `out` | `rm_padic_value *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_value *out`. A p-adic number with precision `prec`.
- **Errors:** `p` or `prec` is out of range, or the power of `p` in `n!` is above 2^30. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: factorial_padic -->
```c
rm_padic_value r = {0, 0, 0, 0};
show(rm_padic_factorial_padic(7, 10, 4, &r, NULL), &r);
```

```text
p=7 val=1 unit=2185 prec=4
```

- **Method:** Use Legendre's formula for the power and `factorial_unit` for the digits.

### `binomial_padic`

- **In plain words:** Gives "n choose k" as a p-adic number.
- **Call:** `int32_t rm_padic_binomial_padic(uint64_t p, uint64_t n, uint64_t k, uint32_t prec, rm_padic_value *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `uint64_t` | none | the prime | a prime up to 2^20. |
| `n` | `uint64_t` | none | the whole number | whole numbers with `k` not above `n`. |
| `k` | `uint64_t` | none | second whole number (the digit count of `a0` for `hensel_lift_general`) | whole numbers with `k` not above `n`. |
| `prec` | `uint32_t` | digits in base `p` | number of known digits | digits, at least 1, with `p^prec` at most 2^20. |
| `out` | `rm_padic_value *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_value *out`. A p-adic number with precision `prec`.
- **Errors:** `p` or `prec` is out of range, `k` is above `n`, or the power of `p` is above 2^30. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: binomial_padic -->
```c
rm_padic_value r = {0, 0, 0, 0};
show(rm_padic_binomial_padic(7, 10, 3, 4, &r, NULL), &r);
```

```text
p=7 val=0 unit=120 prec=4
```

- **Method:** Divide the factorial units and use the binomial valuation. ## Polynomial roots These functions find the roots of a polynomial `c0 + c1 x + c2 x^2 + ...` in the p-adic numbers. List the coefficients with the constant term first.

### `roots_mod_p`

- **In plain words:** Finds every whole number from 0 to `p - 1` that makes the polynomial divisible by `p`. These are the starting points for exact roots.
- **Call:** `int32_t rm_padic_roots_mod_p(uint64_t p, const int64_t *coeffs, size_t coeffs_len, uint64_t *out, size_t out_len, size_t *count, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `uint64_t` | none | the prime | a prime up to 2^20. |
| `coeffs` | `const int64_t *` | none | polynomial coefficients, lowest power first | 1 to 33 whole numbers (64 bits). |
| `coeffs_len` | `size_t` | elements | length of `coeffs` | 1 to 33 |
| `out` | `uint64_t *` | see Result | the result | room for at least `coeffs.len() - 1` roots. |
| `out_len` | `size_t` | elements | capacity of `out` | the library writes at most this many |
| `count` | `size_t *` | elements | the library writes the number of values here | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `uint64_t *out`, `size_t out_len`, `size_t *count`. The count of roots, listed once each in rising order.
- **Errors:** `p` is out of range, `coeffs` is empty or too long, `out` is too short, or every coefficient is divisible by `p`. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: roots_mod_p -->
```c
const int64_t c[3] = {-2, 0, 1}; /* x^2 - 2 */
uint64_t out[2] = {0, 0};
size_t count = 0;
size_t i = 0;
int32_t code = rm_padic_roots_mod_p(7, c, 3, out, 2, &count, NULL);
(void)printf("code=%d count=%llu:", code, LL(count));
for (i = 0; i < count; ++i) { (void)printf(" %llu", LL(out[i])); }
(void)printf("\n");
```

```text
code=0 count=2: 3 4
```

- **Method:** Test every residue.

### `hensel_lift`

- **In plain words:** Improves one known root modulo `p` to many digits. Use it when the root is simple (the polynomial is not flat there).
- **Call:** `int32_t rm_padic_hensel_lift(uint64_t p, const int64_t *coeffs, size_t coeffs_len, uint64_t a0, uint32_t prec, rm_padic_value *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `uint64_t` | none | the prime | a prime. |
| `coeffs` | `const int64_t *` | none | polynomial coefficients, lowest power first | 1 to 33 whole numbers. |
| `coeffs_len` | `size_t` | elements | length of `coeffs` | 1 to 33 |
| `a0` | `uint64_t` | none | the start of the lift | the known root, below `p`. |
| `prec` | `uint32_t` | digits in base `p` | number of known digits | digits, at least 1, `p^prec` at most 2^62. |
| `out` | `rm_padic_value *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_value *out`. A p-adic number with absolute precision `prec`.
- **Errors:** `p` is not prime, `coeffs` has a bad length, `a0` is `p` or more, `prec` is out of range, or `a0` is not a simple root. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: hensel_lift -->
```c
rm_padic_value r = {0, 0, 0, 0};
const int64_t c[3] = {-2, 0, 1}; /* x^2 - 2 */
show(rm_padic_hensel_lift(7, c, 3, 3, 4, &r, NULL), &r);
```

```text
p=7 val=0 unit=2166 prec=4
```

- **Method:** Newton's method modulo `p^prec`.

### `hensel_lift_general`

- **In plain words:** Improves a root even when the polynomial is flat at the starting point, if the start is close enough.
- **Call:** `int32_t rm_padic_hensel_lift_general(uint64_t p, const int64_t *coeffs, size_t coeffs_len, uint64_t a0, uint32_t k, uint32_t prec, rm_padic_value *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `uint64_t` | none | the prime | a prime. |
| `coeffs` | `const int64_t *` | none | polynomial coefficients, lowest power first | 1 to 33 whole numbers. |
| `coeffs_len` | `size_t` | elements | length of `coeffs` | 1 to 33 |
| `a0` | `uint64_t` | none | the start of the lift | a start below `p^k`. |
| `k` | `uint32_t` | none | second whole number (the digit count of `a0` for `hensel_lift_general`) | the digits of `a0`, with `p^k` at most 2^62. |
| `prec` | `uint32_t` | digits in base `p` | number of known digits | digits, at least 1. |
| `out` | `rm_padic_value *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_value *out`. A p-adic number with absolute precision `prec`.
- **Errors:** An input is out of range, the derivative is 0, the start is not close enough to a root, or the work modulus is above 2^62. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: hensel_lift_general -->
```c
rm_padic_value r = {0, 0, 0, 0};
const int64_t c[3] = {-2, 0, 1}; /* x^2 - 2 */
show(rm_padic_hensel_lift_general(7, c, 3, 3, 1, 4, &r, NULL), &r);
```

```text
p=7 val=0 unit=2166 prec=4
```

- **Method:** Newton's method after dividing out the power of `p` of the derivative.

### `simple_roots`

- **In plain words:** Finds every simple root in the p-adic whole numbers, with many digits.
- **Call:** `int32_t rm_padic_simple_roots(uint64_t p, const int64_t *coeffs, size_t coeffs_len, uint32_t prec, rm_padic_value *out, size_t out_len, size_t *count, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `uint64_t` | none | the prime | a prime up to 2^20. |
| `coeffs` | `const int64_t *` | none | polynomial coefficients, lowest power first | 1 to 33 whole numbers. |
| `coeffs_len` | `size_t` | elements | length of `coeffs` | 1 to 33 |
| `prec` | `uint32_t` | digits in base `p` | number of known digits | digits, at least 1, `p^prec` at most 2^62. |
| `out` | `rm_padic_value *` | see Result | the result | room for `coeffs.len() - 1` roots. |
| `out_len` | `size_t` | elements | capacity of `out` | the library writes at most this many |
| `count` | `size_t *` | elements | the library writes the number of values here | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_value *out`, `size_t out_len`, `size_t *count`. The count of roots, in order modulo `p`. Double roots are skipped.
- **Errors:** An input is out of range, or every coefficient is divisible by `p`. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: simple_roots -->
```c
const int64_t c[3] = {-2, 0, 1}; /* x^2 - 2 */
rm_padic_value out[2] = {{0, 0, 0, 0}, {0, 0, 0, 0}};
size_t count = 0;
size_t i = 0;
int32_t code = rm_padic_simple_roots(7, c, 3, 4, out, 2, &count, NULL);
(void)printf("code=%d ", code);
(void)printf("count=%llu\n", LL(count));
for (i = 0; i < count; ++i) { show(0, &out[i]); }
```

```text
code=0 count=2
p=7 val=0 unit=2166 prec=4
p=7 val=0 unit=235 prec=4
```

- **Method:** Find roots modulo `p` and lift each with Newton's method.

### `newton_polygon`

- **In plain words:** Draws the "Newton polygon" of a polynomial: a lower outline that shows how big the roots are.
- **Call:** `int32_t rm_padic_newton_polygon(uint64_t p, const int64_t *coeffs, size_t coeffs_len, rm_padic_vertex *out, size_t out_len, size_t *count, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `uint64_t` | none | the prime | a prime. |
| `coeffs` | `const int64_t *` | none | polynomial coefficients, lowest power first | 1 to 33 whole numbers, not all 0. |
| `coeffs_len` | `size_t` | elements | length of `coeffs` | 1 to 33 |
| `out` | `rm_padic_vertex *` | see Result | the result | room for `coeffs.len()` corner points. |
| `out_len` | `size_t` | elements | capacity of `out` | the library writes at most this many |
| `count` | `size_t *` | elements | the library writes the number of values here | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_vertex *out`, `size_t out_len`, `size_t *count`. The count of corner points written. Each is a pair (index, valuation).
- **Errors:** `p` is not prime, `coeffs` is empty, too long or all zero, or `out` is too short. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: newton_polygon -->
```c
const int64_t c[3] = {7, 0, 1}; /* x^2 + 7 */
rm_padic_vertex out[3] = {{0, 0}, {0, 0}, {0, 0}};
size_t count = 0;
size_t i = 0;
int32_t code = rm_padic_newton_polygon(7, c, 3, out, 3, &count, NULL);
(void)printf("code=%d count=%llu:", code, LL(count));
for (i = 0; i < count; ++i) { (void)printf(" (%u,%u)", out[i].degree, out[i].valuation); }
(void)printf("\n");
```

```text
code=0 count=2: (0,1) (2,0)
```

- **Method:** Take the lower convex hull of the points (index, valuation of the coefficient).

### `root_valuations`

- **In plain words:** Tells you the sizes of the roots of a polynomial without finding them.
- **Call:** `int32_t rm_padic_root_valuations(uint64_t p, const int64_t *coeffs, size_t coeffs_len, rm_padic_root_valuation *out, size_t out_len, size_t *count, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `uint64_t` | none | the prime | a prime. |
| `coeffs` | `const int64_t *` | none | polynomial coefficients, lowest power first | 1 to 33 whole numbers, not all 0. |
| `coeffs_len` | `size_t` | elements | length of `coeffs` | 1 to 33 |
| `out` | `rm_padic_root_valuation *` | see Result | the result | room for `coeffs.len()` triples. |
| `out_len` | `size_t` | elements | capacity of `out` | the library writes at most this many |
| `count` | `size_t *` | elements | the library writes the number of values here | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_root_valuation *out`, `size_t out_len`, `size_t *count`. The count of triples (top, bottom, count): a size as a fraction and how many roots have it.
- **Errors:** `p` is not prime, `coeffs` is empty, too long or all zero, or `out` is too short. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: root_valuations -->
```c
const int64_t c[3] = {7, 0, 1}; /* x^2 + 7 */
rm_padic_root_valuation out[3] = {{0, 1, 0}, {0, 1, 0}, {0, 1, 0}};
size_t count = 0;
size_t i = 0;
int32_t code = rm_padic_root_valuations(7, c, 3, out, 3, &count, NULL);
(void)printf("code=%d count=%llu:", code, LL(count));
for (i = 0; i < count; ++i) { (void)printf(" %lld/%llu x%u", (long long)out[i].numerator, LL(out[i].denominator), out[i].multiplicity); }
(void)printf("\n");
```

```text
code=0 count=1: 1/2 x2
```

- **Method:** Read the slopes of the Newton polygon.

### `roots_in_zp`

- **In plain words:** Finds every root in the p-adic whole numbers, even double roots.
- **Call:** `int32_t rm_padic_roots_in_zp(uint64_t p, const int64_t *coeffs, size_t coeffs_len, uint32_t prec, rm_padic_value *out, size_t out_len, size_t *count, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `uint64_t` | none | the prime | a prime up to 2^20. |
| `coeffs` | `const int64_t *` | none | polynomial coefficients, lowest power first | 1 to 33 whole numbers, degree at most 32. |
| `coeffs_len` | `size_t` | elements | length of `coeffs` | 1 to 33 |
| `prec` | `uint32_t` | digits in base `p` | number of known digits | digits, at least 1. |
| `out` | `rm_padic_value *` | see Result | the result | room for the degree many roots. |
| `out_len` | `size_t` | elements | capacity of `out` | the library writes at most this many |
| `count` | `size_t *` | elements | the library writes the number of values here | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_value *out`, `size_t out_len`, `size_t *count`. The count of roots found.
- **Errors:** An input is out of range, every coefficient is divisible by `p`, a repeated root cannot be resolved, or the work modulus is above 2^62. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: roots_in_zp -->
```c
const int64_t c[3] = {-2, 0, 1}; /* x^2 - 2 */
rm_padic_value out[2] = {{0, 0, 0, 0}, {0, 0, 0, 0}};
size_t count = 0;
size_t i = 0;
int32_t code = rm_padic_roots_in_zp(7, c, 3, 4, out, 2, &count, NULL);
(void)printf("code=%d ", code);
(void)printf("count=%llu\n", LL(count));
for (i = 0; i < count; ++i) { show(0, &out[i]); }
```

```text
code=0 count=2
p=7 val=0 unit=2166 prec=4
p=7 val=0 unit=235 prec=4
```

- **Method:** Search digit by digit and lift each branch. ## Square roots and quadratic forms These functions answer questions about squares and about forms such as `a x^2 + b y^2`.

### `sqrt`

- **In plain words:** Finds a square root of a p-adic number, if one exists.
- **Call:** `int32_t rm_padic_sqrt(const rm_padic_value *x, rm_padic_value *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_padic_value *` | none | the p-adic number | a p-adic number. For prime 2, it needs at least 3 good digits. |
| `out` | `rm_padic_value *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_value *out`. A root. For odd primes it keeps the precision. For prime 2 it loses one digit.
- **Errors:** `x` has an odd valuation, its unit is not a square, or (prime 2) it has fewer than 3 good digits. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: sqrt -->
```c
rm_padic_value r = {0, 0, 0, 0};
rm_padic_value x = {7, 2, 0, 4}; /* 2 + O(7^4) */
show(rm_padic_sqrt(&x, &r, NULL), &r);
```

```text
p=7 val=0 unit=2166 prec=4
```

- **Method:** Newton's method on the unit, then halve the valuation.

### `is_square`

- **In plain words:** Tells you whether a p-adic number has a square root. Use it when you do not need the root itself.
- **Call:** `int32_t rm_padic_is_square(const rm_padic_value *x, int32_t *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_padic_value *` | none | the p-adic number | a p-adic number. For prime 2, it needs at least 3 good digits. |
| `out` | `int32_t *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `int32_t *out`. `true` or `false`. A zero gives `true`.
- **Errors:** Prime 2 with an even valuation and fewer than 3 good digits. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: is_square -->
```c
rm_padic_value x = {7, 2, 0, 4}; /* 2 + O(7^4) */
int32_t yes = 0;
int32_t code = rm_padic_is_square(&x, &yes, NULL);
(void)printf("code=%d is_square=%d\n", code, yes);
```

```text
code=0 is_square=1
```

- **Method:** Check that the valuation is even and the unit is a square.

### `hilbert_symbol`

- **In plain words:** Gives the Hilbert symbol of two numbers: `1` if `a x^2 + b y^2 = 1` can be solved, `-1` if not.
- **Call:** `int32_t rm_padic_hilbert_symbol(const rm_padic_value *a, const rm_padic_value *b, int32_t *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_padic_value *` | none | first number (a residue for `teichmuller`) | nonzero p-adic numbers with the same prime. For prime 2, each needs at least 3 good digits. |
| `b` | `const rm_padic_value *` | none | second number | nonzero p-adic numbers with the same prime. For prime 2, each needs at least 3 good digits. |
| `out` | `int32_t *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `int32_t *out`. `1` or `-1`.
- **Errors:** The primes differ, a number is zero, or prime 2 has too few digits. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: hilbert_symbol -->
```c
int32_t s = 0;
int32_t code = rm_padic_hilbert_symbol(&A, &B, &s, NULL);
(void)printf("code=%d symbol=%d\n", code, s);
```

```text
code=0 symbol=1
```

- **Method:** Use the standard formula with Legendre symbols.

### `square_class`

- **In plain words:** Sorts a number into its "square class": two numbers share a class when one is the other times a square.
- **Call:** `int32_t rm_padic_square_class(const rm_padic_value *x, rm_padic_int128 *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_padic_value *` | none | the p-adic number | a nonzero p-adic number. For prime 2, it needs at least 3 good digits. |
| `out` | `rm_padic_int128 *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_int128 *out`. A small whole number that stands for the class.
- **Errors:** `x` is a zero, or prime 2 has too few digits. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: square_class -->
```c
rm_padic_int128 c = rm_padic_int128_from_i64(0);
int32_t code = rm_padic_square_class(&A, &c, NULL);
(void)printf("code=%d class=%lld\n", code, I(c));
```

```text
code=0 class=3
```

- **Method:** Look at the valuation and the unit modulo 8 (prime 2) or the residue (odd prime).

### `form_discriminant`

- **In plain words:** Gives the square class of the product of the numbers on the diagonal of a quadratic form.
- **Call:** `int32_t rm_padic_form_discriminant(const rm_padic_value *diag, size_t diag_len, rm_padic_int128 *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diag` | `const rm_padic_value *` | none | diagonal of the quadratic form | 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits. |
| `diag_len` | `size_t` | elements | length of `diag` | 1 to 8 |
| `out` | `rm_padic_int128 *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_int128 *out`. A small whole number (the class).
- **Errors:** `diag` is empty, too long or mixes primes; an entry is zero or has too few digits; or the product is out of range. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: form_discriminant -->
```c
const rm_padic_value diag[2] = {{7, 3, 0, 4}, {7, 5, 0, 4}};
rm_padic_int128 d = rm_padic_int128_from_i64(0);
int32_t code = rm_padic_form_discriminant(diag, 2, &d, NULL);
(void)printf("code=%d discriminant=%lld\n", code, I(d));
```

```text
code=0 discriminant=1
```

- **Method:** Multiply the entries and take the square class.

### `hasse_invariant`

- **In plain words:** Gives a sign that, with the discriminant, tells quadratic forms apart.
- **Call:** `int32_t rm_padic_hasse_invariant(const rm_padic_value *diag, size_t diag_len, int32_t *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diag` | `const rm_padic_value *` | none | diagonal of the quadratic form | 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits. |
| `diag_len` | `size_t` | elements | length of `diag` | 1 to 8 |
| `out` | `int32_t *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `int32_t *out`. `1` or `-1`.
- **Errors:** `diag` is empty, too long or mixes primes, or an entry is zero or has too few digits. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: hasse_invariant -->
```c
const rm_padic_value diag[2] = {{7, 3, 0, 4}, {7, 5, 0, 4}};
int32_t h = 0;
int32_t code = rm_padic_hasse_invariant(diag, 2, &h, NULL);
(void)printf("code=%d hasse=%d\n", code, h);
```

```text
code=0 hasse=1
```

- **Method:** Multiply the Hilbert symbols of all pairs of entries.

### `is_isotropic`

- **In plain words:** Tells you whether a quadratic form can be zero for some input that is not all zeros.
- **Call:** `int32_t rm_padic_is_isotropic(const rm_padic_value *diag, size_t diag_len, int32_t *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `diag` | `const rm_padic_value *` | none | diagonal of the quadratic form | 1 to 8 nonzero p-adic numbers with the same prime. For prime 2, each needs 3 good digits. |
| `diag_len` | `size_t` | elements | length of `diag` | 1 to 8 |
| `out` | `int32_t *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `int32_t *out`. `true` or `false`.
- **Errors:** `diag` is empty, too long or mixes primes, an entry is zero or has too few digits, or the determinant is out of range. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: is_isotropic -->
```c
const rm_padic_value diag[2] = {{7, 3, 0, 4}, {7, 5, 0, 4}};
int32_t yes = 0;
int32_t code = rm_padic_is_isotropic(diag, 2, &yes, NULL);
(void)printf("code=%d isotropic=%d\n", code, yes);
```

```text
code=0 isotropic=0
```

- **Method:** Use the size of the form, the discriminant and the Hasse invariant. ## Logarithm, exponential and roots of order n These functions are the p-adic versions of `log`, `exp` and the n-th root.

### `log`

- **In plain words:** Gives the p-adic logarithm of a number. Use it to turn products into sums.
- **Call:** `int32_t rm_padic_log(const rm_padic_value *x, rm_padic_value *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_padic_value *` | none | the p-adic number | a p-adic number that is not zero. |
| `out` | `rm_padic_value *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_value *out`. A p-adic number known to the relative precision of `x`.
- **Errors:** `x` is a zero. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: log -->
```c
rm_padic_value r = {0, 0, 0, 0};
rm_padic_value x = {7, 8, 0, 4}; /* 8 + O(7^4) */
show(rm_padic_log(&x, &r, NULL), &r);
```

```text
p=7 val=1 unit=71 prec=3
```

- **Method:** Use the series on the unit part. The factors `p` and `-1` give 0.

### `exp`

- **In plain words:** Gives the p-adic exponential of a number that is small enough to converge.
- **Call:** `int32_t rm_padic_exp(const rm_padic_value *x, rm_padic_value *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_padic_value *` | none | the p-adic number | a p-adic number with valuation at least 1 (at least 2 for prime 2). A zero needs the same bound. |
| `out` | `rm_padic_value *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_value *out`. A unit. Its precision is the smaller of the input precision and the most that fits in 2^62.
- **Errors:** `x` is outside the range where the series converges. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: exp -->
```c
rm_padic_value r = {0, 0, 0, 0};
rm_padic_value x = {7, 1, 1, 3}; /* 7 + O(7^4) */
show(rm_padic_exp(&x, &r, NULL), &r);
```

```text
p=7 val=0 unit=890 prec=4
```

- **Method:** Sum the series `x^k / k!`.

### `principal_unit`

- **In plain words:** Strips the power of `p` and the root-of-1 factor from a number, and leaves the part that is close to 1.
- **Call:** `int32_t rm_padic_principal_unit(const rm_padic_value *x, rm_padic_value *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_padic_value *` | none | the p-adic number | a p-adic number that is not zero. |
| `out` | `rm_padic_value *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_value *out`. A number that is 1 modulo `p` (modulo 4 for prime 2).
- **Errors:** `x` is a zero. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: principal_unit -->
```c
rm_padic_value r = {0, 0, 0, 0};
show(rm_padic_principal_unit(&A, &r, NULL), &r);
```

```text
p=7 val=0 unit=743 prec=4
```

- **Method:** Divide by the Teichmuller factor of the unit.

### `unit_power`

- **In plain words:** Raises a number that is close to 1 to a p-adic power, not just a whole power.
- **Call:** `int32_t rm_padic_unit_power(const rm_padic_value *x, const rm_padic_value *a, rm_padic_value *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_padic_value *` | none | the p-adic number | a unit that is 1 modulo `p` (modulo 4 for prime 2). |
| `a` | `const rm_padic_value *` | none | first number (a residue for `teichmuller`) | a p-adic number with the same prime and valuation 0 or more. |
| `out` | `rm_padic_value *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_value *out`. A p-adic number.
- **Errors:** `x` is not close to 1, `a` has a negative valuation, or the primes differ. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: unit_power -->
```c
rm_padic_value r = {0, 0, 0, 0};
rm_padic_value x = {7, 8, 0, 4}; /* 8 + O(7^4) */
show(rm_padic_unit_power(&x, &A, &r, NULL), &r);
```

```text
p=7 val=0 unit=512 prec=4
```

- **Method:** Raise `x` to a whole power that agrees with `a` to the needed digits.

### `principal_root`

- **In plain words:** Finds the n-th root of a number that is close to 1.
- **Call:** `int32_t rm_padic_principal_root(const rm_padic_value *x, uint64_t n, rm_padic_value *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_padic_value *` | none | the p-adic number | a unit that is 1 modulo `p` (modulo 4 for prime 2). |
| `n` | `uint64_t` | none | the whole number | a whole number from 1 up, not divisible by `p`. |
| `out` | `rm_padic_value *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_value *out`. The one root that is also close to 1.
- **Errors:** `x` is a zero or not close to 1, or `n` is 0 or divisible by `p`. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: principal_root -->
```c
rm_padic_value r = {0, 0, 0, 0};
rm_padic_value x = {7, 8, 0, 4}; /* 8 + O(7^4) */
show(rm_padic_principal_root(&x, 2, &r, NULL), &r);
```

```text
p=7 val=0 unit=470 prec=4
```

- **Method:** Raise `x` to the inverse of `n` modulo `p^precision`.

### `nth_root_count`

- **In plain words:** Counts how many n-th roots of 1 exist in the p-adic numbers.
- **Call:** `int32_t rm_padic_nth_root_count(uint64_t p, uint64_t n, uint64_t *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `uint64_t` | none | the prime | a prime up to 2^20. |
| `n` | `uint64_t` | none | the whole number | a whole number from 1 up, not divisible by `p`. |
| `out` | `uint64_t *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `uint64_t *out`. A count. It is the greatest common divisor of `n` and `p - 1` (1 for prime 2).
- **Errors:** `p` is not prime or is above 2^20, or `n` is 0 or divisible by `p`. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: nth_root_count -->
```c
uint64_t count = 0;
int32_t code = rm_padic_nth_root_count(7, 3, &count, NULL);
(void)printf("code=%d count=%llu\n", code, LL(count));
```

```text
code=0 count=3
```

- **Method:** Compute the greatest common divisor.

### `is_nth_power`

- **In plain words:** Tells you whether a number is an n-th power.
- **Call:** `int32_t rm_padic_is_nth_power(const rm_padic_value *x, uint64_t n, int32_t *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_padic_value *` | none | the p-adic number | a p-adic number that is not zero. The prime is at most 2^20. |
| `n` | `uint64_t` | none | the whole number | a whole number from 1 up, not divisible by the prime. |
| `out` | `int32_t *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `int32_t *out`. `true` or `false`.
- **Errors:** `x` is a zero, the prime is above 2^20, or `n` is 0 or divisible by the prime. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: is_nth_power -->
```c
rm_padic_value x = {7, 2, 0, 4}; /* 2 + O(7^4) */
int32_t yes = 0;
int32_t code = rm_padic_is_nth_power(&x, 2, &yes, NULL);
(void)printf("code=%d is_nth_power=%d\n", code, yes);
```

```text
code=0 is_nth_power=1
```

- **Method:** Check that `n` divides the valuation and that the residue is an n-th power.

### `nth_root`

- **In plain words:** Finds an n-th root of a number, when one exists.
- **Call:** `int32_t rm_padic_nth_root(const rm_padic_value *x, uint64_t n, rm_padic_value *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_padic_value *` | none | the p-adic number | a p-adic number that is not zero, with a valuation that `n` divides. The prime is at most 2^20. |
| `n` | `uint64_t` | none | the whole number | a whole number from 1 up, not divisible by the prime. |
| `out` | `rm_padic_value *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_value *out`. A root with the relative precision of `x`.
- **Errors:** `x` is a zero or not an n-th power, the prime is above 2^20, or `n` is 0 or divisible by the prime. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: nth_root -->
```c
rm_padic_value r = {0, 0, 0, 0};
rm_padic_value x = {7, 2, 0, 4}; /* 2 + O(7^4) */
show(rm_padic_nth_root(&x, 2, &r, NULL), &r);
```

```text
p=7 val=0 unit=2166 prec=4
```

- **Method:** Take the root of the residue, then lift it with Newton's method. ## Methods of the `Padic` type A `Padic` value holds a prime, a valuation, a unit and a precision. These methods read or build one.

### `new`

- **In plain words:** Builds a p-adic number when you already know its valuation, its unit and its precision.
- **Call:** `int32_t rm_padic_new(uint64_t p, int32_t val, uint64_t unit, uint32_t prec, rm_padic_value *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `uint64_t` | none | the prime | a prime. |
| `val` | `int32_t` | power of `p` | the valuation | the power of `p`, from -2^30 to 2^30. |
| `unit` | `uint64_t` | none | the digits as a whole number | a whole number below `p^prec` that `p` does not divide (or 0 for a zero). |
| `prec` | `uint32_t` | digits in base `p` | number of known digits | the digit count, `p^prec` at most 2^62. |
| `out` | `rm_padic_value *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_value *out`. A p-adic number.
- **Errors:** `p` is not prime, `val` is out of range, `prec` does not fit `unit`, or `unit` is not below `p^prec` or is divisible by `p`. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: new -->
```c
rm_padic_value r = {0, 0, 0, 0};
show(rm_padic_new(7, 1, 3, 4, &r, NULL), &r);
```

```text
p=7 val=1 unit=3 prec=4
```

- **Method:** Check the inputs and store them.

### `zero`

- **In plain words:** Builds a zero that is known only up to a power of `p`, written `O(p^a)`.
- **Call:** `int32_t rm_padic_zero(uint64_t p, int32_t absolute_precision, rm_padic_value *out, rm_padic_error_detail *detail);`
- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `uint64_t` | none | the prime | a prime. |
| `absolute_precision` | `int32_t` | power of `p` | the power of `p` where the error starts | a whole number from -2^30 to 2^30. |
| `out` | `rm_padic_value *` | see Result | the result | not null |
| `detail` | `rm_padic_error_detail *` | none | error detail | may be null |

- **Result:** the code (`int32_t`). On code 0 the library writes: `rm_padic_value *out`. A zero with that precision.
- **Errors:** `p` is not prime, or the precision is out of range. The code is kind 1 (`invalid_input`) for a bad argument, or kind 2 (`no_value`) when the answer does not exist. A null pointer gives kind 3. A panic gives kind 4. Read `rm_padic_error_kind(code)` and `detail->reason`, correct the argument and call again.
- **Example:**

<!-- example: zero -->
```c
rm_padic_value r = {0, 0, 0, 0};
show(rm_padic_zero(7, 5, &r, NULL), &r);
```

```text
p=7 val=5 unit=0 prec=0
```

- **Method:** Store the zero with no digits.

### `error_kind`

- **In plain words:** Gives the kind (0 to 5) of a code.
- **Call:** `int32_t rm_padic_error_kind(int32_t code);`
- **Inputs:** `int32_t code`: a code from another call; no unit; any value.
- **Result:** `int32_t`: the kind.
- **Errors:** none. It never fails.
- **Example:**

<!-- example: error_kind -->
```c
int32_t code = 2 + 256 * (1 + 1); /* kind 2 at position 1 */
(void)printf("kind=%d\n", rm_padic_error_kind(code));
```

```text
kind=2
```

- **Method:** Take the code modulo 256.

### `error_kind_name`

- **In plain words:** Gives the name of the kind of a code, as a static text. Do not free it. A number outside 0 to 5 gives `"unknown"`.
- **Call:** `const char *rm_padic_error_kind_name(int32_t code);`
- **Inputs:** `int32_t code`: a code from another call; no unit; any value.
- **Result:** `const char *`: the kind name.
- **Errors:** none. It never fails.
- **Example:**

<!-- example: error_kind_name -->
```c
int32_t code = 2 + 256 * (1 + 1); /* kind 2 at position 1 */
(void)printf("name=%s position=%d\n", rm_padic_error_kind_name(code), code / 256 - 1);
```

```text
name=no_value position=1
```

- **Method:** Look up the kind in a fixed table of names.

### `version`

- **In plain words:** Gives the version of the library, as a static text. Do not free it.
- **Call:** `const char *rm_padic_version(void);`
- **Inputs:** none.
- **Result:** `const char *`: the version text.
- **Errors:** none. It never fails.
- **Example:**

<!-- example: version -->
```c
(void)printf("version=%s\n", rm_padic_version());
```

```text
version=0.1.2
```

- **Method:** Return the version text of the crate.

Not in this language: prime, unit, precision, absolute_precision, is_zero. Read the fields of `rm_padic_value` instead (see Number types).

## Errors

A code is 0 for success, or `kind + 256 * (position + 1)`, or `kind` alone when no position is known. The position is the number of the argument that is wrong, counted from 0.

| Kind | Name | Cause |
|---|---|---|
| 0 | success | The outputs are written. |
| 1 | `invalid_input` | An argument is out of range, for example a number that is not a prime, or a malformed `rm_padic_value`. |
| 2 | `no_value` | The answer does not exist, for example the valuation of 0. |
| 3 | `null_pointer` | A required pointer is null. |
| 4 | `panic` | An internal fault. It does not cross the C boundary. |
| 5 | `unknown_error` | An error of a kind that this version does not know. |

- `rm_padic_error_kind(code)` gives the kind.
- `rm_padic_error_kind_name(code)` gives its name (`"unknown"` for a number outside 0 to 5).
- The position of a code is `code / 256 - 1`. It is none when `code / 256` is 0.

`rm_padic_error_detail` (size 208: `code` at 0, `set` at 4, `expected` at 8, `found` at 16, `index` at 24, `expected_value` at 32, `found_value` at 40, `field` at 48, `reason` at 80) is written on every outcome when the pointer is not null. The `set` bits say which numbers are valid. The core errors hold no number, so this version sets none. `field` is the name in the core library, and the code gives the C argument. For example an invalid `rm_padic_value` `b` gives the position of `b` and the field `unit`. `reason` is a text.

## Number types

- `rm_padic_value` (size 24: `p` at 0, `unit` at 8, `val` at 16, `prec` at 20) holds `p^val * unit + O(p^(val + prec))`. The zero `O(p^a)` has `val = a`, `unit = 0`, `prec = 0`. `RM_PADIC_MAX_MODULUS` (2^62) limits `p^prec`. `RM_PADIC_MAX_VALUATION` (2^30) limits `val`. An invalid struct gives kind 1 at its own position.
- `rm_padic_int128` (size 16: `lo` at 0, `hi` at 8) holds the two's complement bits, low half first. The inline helpers `rm_padic_int128_from_i64` and `rm_padic_int128_from_u64` make one. Signed arguments are signed. `rm_padic_padic_abs` gives unsigned results.
- `rm_padic_vertex` has `degree` and `valuation` (both `uint32_t`). `rm_padic_root_valuation` has `numerator` (`int64_t`), `denominator` (`uint64_t`) and `multiplicity` (`uint32_t`).
- Diagonal arrays contain 1 to 8 values. The Mahler functions take at most 64 values.
- C has no accessor functions. Read the fields of the struct:
  - `val`: Reads the power of `p` that stands in front of the digits. For a zero it gives the power of the error term.
  - `p`: Reads the prime of a p-adic number.
  - `unit`: Reads the digits of the number as one whole number, with no factor of `p`.
  - `prec`: Tells you how many digits are known. It is 0 for a zero.
  - `val + prec`: Tells you the power of `p` at which the number stops being known.
  - `unit == 0`: Tells you whether the number is a zero (only known to be small).

## Accuracy

The tests compare each C function with the Rust function on the same inputs. They compare the Rust results with values from independent routes in Python (integers, fractions and sympy). Every result is exact, so the largest error is 0 on all compared cases. A p-adic number keeps an exact count of known digits, so a result never claims more digits than the input supports.

## Release notes

Newest first. Only what a user of C can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-padic/blob/main/CHANGELOG.md).

- **Unreleased:** no user-visible change after 0.1.1 yet.
- **0.1.1 (2026-12-08):** the C library is in this repository and in no package registry. Build it from a checkout. The functions are the same as in 0.1.0.
- **0.1.0 (2026-12-08):** first release of the Rust crate. The C library gives its functions to C.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-padic/issues).

## Technical notes

For maintainers.

- The library holds the panic handler, so firmware links one Rust static library only.
- The header is generated by `python3 -I tools/gen_capi.py`. The gate checks it.
- The gate compiles `capi/examples/example.c` with the static and the shared library and compares its output with the block above. It also compiles `capi/tests/smoke.c` with `-Wall -Wextra -Werror -pedantic`.
- The test `capi/tests/page_examples.rs` runs each example of this page and compares its output with the text block after it.
- The library lists 48 functions and 3 status functions. New exports are appended in this order.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-padic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
