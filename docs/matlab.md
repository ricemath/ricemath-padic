# MATLAB and Octave (`ricemath.padic`)

## Status

Local bindings, not published to Octave Forge or MATLAB File Exchange. Every call uses the C library through one MEX gateway. Binary packages require Octave >= 8 and match the build platform.

## Build with Octave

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
out_dir = tempname();
archive = build_pkg(out_dir, fullfile(pwd(), 'target/matlab/ricemath_padic_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-padic');
ricemath.padic.valuation(5, 125)
```

`build_pkg(out_dir, mex_file)` requires output outside the checkout. It stages the source helper, generated namespace, MEX, DESCRIPTION, both licences and INDEX under `out_dir`, cleans staging with `onCleanup`, and returns `ricemath-padic-0.1.0.tar.gz`. INDEX comes from `python3 -I tools/matlab/gen_mex.py --list`; only building needs Python. Uninstall with `pkg('uninstall', '-local', 'ricemath-padic')`.

## Build with MATLAB

Build the static library with cargo above, then run this in MATLAB from the repository root; adjust system libraries for other platforms:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_padic_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_padic_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

The gate has no MATLAB licence and does not compile with MATLAB. MATLAB `checkcode` and runtime checks are owner steps (D54). The package builder and installation test are Octave-specific; MATLAB uses `addpath` as above.

## API

Arguments follow C order, omitting output pointers, capacities and `detail`. `x`, `a`, `b` are p-adic structs unless stated otherwise; `p` is prime and `prec` counts base-p digits. V has fields `p`, `unit` (`uint64`), `val`, `prec` (double), representing `p^val * unit + O(p^(val + prec))`. Zero has `unit = prec = 0`, absolute precision `val`. Bounds: `p^prec <= 2^62`, `abs(val) <= 2^30`.

Ordinary real numeric inputs become double: finite integers with `abs(x) < 2^53` within the C type's range. For larger integers use `uint64`, `int64` or wide records (Bits). Complex, sparse and nonnumeric inputs are rejected. Scalar calls broadcast singleton dimensions across numeric and struct arrays. Slice calls take row/column vectors and scalar nonslice arguments, returning columns. Polynomial coefficients are lowest degree first. Limits: 62 digits, 33 polynomial coefficients, 64 Mahler values, 8 diagonal entries. See [C API](c-api.md) and core specs for input and precision rules.

| C export | MATLAB call and arguments | Result fields or type |
|---|---|---|
| `rm_padic_add` | `ricemath.padic.add(a, b)` | V: p, unit, val, prec |
| `rm_padic_binomial_padic` | `ricemath.padic.binomial_padic(p, n, k, prec)` | V: p, unit, val, prec |
| `rm_padic_binomial_valuation` | `ricemath.padic.binomial_valuation(p, n, k)` | uint64 |
| `rm_padic_digits` | `ricemath.padic.digits(x)` | uint64 column |
| `rm_padic_div` | `ricemath.padic.div(a, b)` | V: p, unit, val, prec |
| `rm_padic_error_kind` | `ricemath.padic.error_kind(code)` | double (integer; booleans are 0 or 1) |
| `rm_padic_error_kind_name` | `ricemath.padic.error_kind_name(code)` | character string |
| `rm_padic_exp` | `ricemath.padic.exp(x)` | V: p, unit, val, prec |
| `rm_padic_factorial_padic` | `ricemath.padic.factorial_padic(p, n, prec)` | V: p, unit, val, prec |
| `rm_padic_factorial_unit` | `ricemath.padic.factorial_unit(p, n, prec)` | V: p, unit, val, prec |
| `rm_padic_factorial_valuation` | `ricemath.padic.factorial_valuation(p, n)` | uint64 |
| `rm_padic_form_discriminant` | `ricemath.padic.form_discriminant(diag)` | wide signed integer: lo, hi (uint64) |
| `rm_padic_from_digits` | `ricemath.padic.from_digits(p, val, digits)` | V: p, unit, val, prec |
| `rm_padic_from_integer` | `ricemath.padic.from_integer(p, n, prec)` | V: p, unit, val, prec |
| `rm_padic_from_rational` | `ricemath.padic.from_rational(p, num, den, prec)` | V: p, unit, val, prec |
| `rm_padic_hasse_invariant` | `ricemath.padic.hasse_invariant(diag)` | double (integer; booleans are 0 or 1) |
| `rm_padic_hensel_lift` | `ricemath.padic.hensel_lift(p, coeffs, a0, prec)` | V: p, unit, val, prec |
| `rm_padic_hensel_lift_general` | `ricemath.padic.hensel_lift_general(p, coeffs, a0, k, prec)` | V: p, unit, val, prec |
| `rm_padic_hilbert_symbol` | `ricemath.padic.hilbert_symbol(a, b)` | double (integer; booleans are 0 or 1) |
| `rm_padic_inverse` | `ricemath.padic.inverse(x)` | V: p, unit, val, prec |
| `rm_padic_is_isotropic` | `ricemath.padic.is_isotropic(diag)` | double (integer; booleans are 0 or 1) |
| `rm_padic_is_nth_power` | `ricemath.padic.is_nth_power(x, n)` | double (integer; booleans are 0 or 1) |
| `rm_padic_is_square` | `ricemath.padic.is_square(x)` | double (integer; booleans are 0 or 1) |
| `rm_padic_log` | `ricemath.padic.log(x)` | V: p, unit, val, prec |
| `rm_padic_mahler_coefficients` | `ricemath.padic.mahler_coefficients(values)` | V column |
| `rm_padic_mahler_values` | `ricemath.padic.mahler_values(values)` | V column |
| `rm_padic_morita_gamma` | `ricemath.padic.morita_gamma(x)` | V: p, unit, val, prec |
| `rm_padic_mul` | `ricemath.padic.mul(a, b)` | V: p, unit, val, prec |
| `rm_padic_neg` | `ricemath.padic.neg(x)` | V: p, unit, val, prec |
| `rm_padic_new` | `ricemath.padic.new(p, val, unit, prec)` | V: p, unit, val, prec |
| `rm_padic_newton_polygon` | `ricemath.padic.newton_polygon(p, coeffs)` | struct column: degree, valuation (double) |
| `rm_padic_nth_root` | `ricemath.padic.nth_root(x, n)` | V: p, unit, val, prec |
| `rm_padic_nth_root_count` | `ricemath.padic.nth_root_count(p, n)` | uint64 |
| `rm_padic_padic_abs` | `ricemath.padic.padic_abs(p, num, den)` | out_num, out_den (wide integer records) |
| `rm_padic_pow` | `ricemath.padic.pow(x, e)` | V: p, unit, val, prec |
| `rm_padic_principal_root` | `ricemath.padic.principal_root(x, n)` | V: p, unit, val, prec |
| `rm_padic_principal_unit` | `ricemath.padic.principal_unit(x)` | V: p, unit, val, prec |
| `rm_padic_rational_valuation` | `ricemath.padic.rational_valuation(p, num, den)` | double (integer; booleans are 0 or 1) |
| `rm_padic_root_valuations` | `ricemath.padic.root_valuations(p, coeffs)` | struct column: numerator (int64), denominator (uint64), multiplicity (double) |
| `rm_padic_roots_in_zp` | `ricemath.padic.roots_in_zp(p, coeffs, prec)` | V column |
| `rm_padic_roots_mod_p` | `ricemath.padic.roots_mod_p(p, coeffs)` | uint64 column |
| `rm_padic_simple_roots` | `ricemath.padic.simple_roots(p, coeffs, prec)` | V column |
| `rm_padic_sqrt` | `ricemath.padic.sqrt(x)` | V: p, unit, val, prec |
| `rm_padic_square_class` | `ricemath.padic.square_class(x)` | wide signed integer: lo, hi (uint64) |
| `rm_padic_sub` | `ricemath.padic.sub(a, b)` | V: p, unit, val, prec |
| `rm_padic_teichmuller` | `ricemath.padic.teichmuller(p, a, prec)` | V: p, unit, val, prec |
| `rm_padic_to_rational` | `ricemath.padic.to_rational(x)` | out_num, out_den (wide integer records) |
| `rm_padic_unit_power` | `ricemath.padic.unit_power(x, a)` | V: p, unit, val, prec |
| `rm_padic_valuation` | `ricemath.padic.valuation(p, n)` | double (integer; booleans are 0 or 1) |
| `rm_padic_version` | `ricemath.padic.version()` | character string |
| `rm_padic_zero` | `ricemath.padic.zero(p, absolute_precision)` | V: p, unit, val, prec |

`pow(x, e)` takes a signed numeric exponent; `unit_power(x, a)` takes a p-adic exponent. `diag` holds p-adic diagonal entries; Mahler `values` holds p-adic samples or coefficients. `padic_abs` returns unsigned wide records; `to_rational`, `square_class`, `form_discriminant` return signed records.

Every wrapper supports both forms:

```octave
result = ricemath.padic.from_integer(5, 1, 4);
[result, err] = ricemath.padic.from_integer(4, 1, 4);
```

One output throws on C errors with identifier `ricemath:padic:<kind_name>`; kinds: `invalid_input`, `no_value`, `null_pointer`, `panic`, `unknown_error`. Two outputs return `result = []` and an error struct on C errors, or `err = []` on success. Conversion/shape errors can throw `ricemath:padic:invalid_input` in either form; broadcast incompatibility can raise the host's dimension error.

Error fields: `status` (full C code, double), `kind_name`, `field`, `reason`, `message` (text). Optional `expected`, `found`, `index`, `expected_value`, `found_value` require the C detail mask; the current core sets none. Codes are `kind + 256 * (position + 1)`, or `kind` without a position; positions are zero-based C argument indices. `field` names the core field. Messages preserve the core reason: `invalid input <field>: <reason>`, or the kind with underscores replaced by spaces followed by `: <reason>`.

## Bits

The core uses exact integers without floating point. Primes, units, digits and unsigned 64-bit results stay `uint64`; signed slope numerators stay `int64`; smaller integers use double exactly. Wide records contain `lo`, `hi` (`uint64`), the low/high 64 bits, using two's complement for signed values. An `i128` argument accepts this record. Do not convert wide words or large units to double. The example's `%.12g` prints small integers, not a large-integer serialization. Replays compare exact bits without tolerance; C outputs and error details belong to each call.

## Lint and tests

The gate runs `python3 -I tools/matlab/gen_mex.py --check`, then miss_hit `mh_style`, `mh_lint`, `mh_metric` on `matlab/` (`--ci` where supported). Configuration sets script names and metric limits. Exceptions use `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`, never a whole-pass suppression. Gateway C lint uses GCC warnings/static analysis, clang-tidy and cppcheck when available, with project configuration and Octave headers.

After building the MEX, the gate generates independent native Rust fixture results and runs Octave:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-padic-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_PADIC_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`matlab/tests/run_tests.m` runs every `test_*.m` file's `%!test` blocks. `test_replay.m` compares exact bits, codes and core fields with Rust, including errors and edge cases. `test_docs.m` checks the script, output and API names, and names changed output lines. `test_pkg.m` builds, installs, loads, calls and uninstalls in a child process with temporary prefix/list, verifies installed paths, and cleans up with `onCleanup` in under one minute. Parent settings and the user's package store remain untouched. README adds one MATLAB/Octave bullet beside other bindings.

## Example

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
