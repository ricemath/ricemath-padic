# MATLAB and Octave (`ricemath.padic`)

## Status

Local bindings, not published to Octave Forge or MATLAB File Exchange. Each function
calls the C library through one MEX gateway; there is no separate numerical method.
Octave 8 or newer and its development tools are required for the package. A binary
package contains a MEX for the operating system and architecture that built it.

## Build with Octave

Run from the repository root with Rust, Python 3, Octave and `mkoctfile` available.
These are the cargo and MEX commands used by `tools/gate.sh` on Linux:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-padic-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_padic_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_padic_mex.mex
```

Use the checkout directly in Octave:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
ricemath.padic.valuation(5, 125)
```

Or build and install a local binary package:

```octave
addpath('matlab/pkg');
out_dir = tempname();
archive = build_pkg(out_dir, fullfile(pwd(), 'target/matlab/ricemath_padic_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-padic');
ricemath.padic.valuation(5, 125)
```

`build_pkg(out_dir, mex_file)` requires an output directory outside the checkout.
It copies the source helper, generated namespace, prebuilt MEX, DESCRIPTION and
both licences into a temporary staging directory under `out_dir`. INDEX is derived
from `python3 -I tools/matlab/gen_mex.py --list`. The staging directory is removed
with `onCleanup`; the result is `ricemath-padic-0.1.0.tar.gz`. It needs Python 3 to
list exports, but installing and using the binary package needs only Octave.
`pkg('uninstall', '-local', 'ricemath-padic')` removes the local installation.

## Build with MATLAB

Build the C static library with the cargo command above. On Linux, run this in
MATLAB from the repository root (adjust system libraries for other platforms):

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_padic_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_padic_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

MATLAB compilation is not run by the gate: no MATLAB licence is available there.
Under owner decision D54, MATLAB `checkcode` and a MATLAB runtime check are owner
steps. The Octave package builder and its installation test are Octave-specific;
MATLAB users add the source and generated directories plus their MEX directory.

## API

The following table names every generated function. Arguments follow the C order
with output pointers, capacities and `detail` omitted. The MATLAB call column gives
the arguments explicitly. `x`, `a`, `b` are p-adic structs unless a numeric exponent
is stated below. `p` is prime; `prec` is a count of base-p digits. A value `V` has
fields `p` (`uint64`), `unit` (`uint64`), `val` (double), `prec` (double) and represents
`p^val * unit + O(p^(val + prec))`. A zero has `unit = 0`, `prec = 0` and absolute
precision `val`. The core requires `p^prec <= 2^62`, `abs(val) <= 2^30`.

Ordinary real numeric inputs become double. They must be finite integers with
`abs(x) < 2^53`, within the corresponding C integer range. Use `uint64` and `int64`
arrays or the wide records described under Bits for larger exact integers. Complex,
sparse and nonnumeric inputs are rejected. Scalar functions broadcast singleton
dimensions across numeric and struct arrays and retain the broadcast shape.
Slice functions take row or column vectors, with scalar nonslice arguments; their
array results are columns. Polynomial coefficients are lowest degree first.
Slices are bounded: digits at most 62, polynomial coefficients at most 33, Mahler
values at most 64 and diagonal forms at most 8 entries. See [C API](c-api.md) and
the core specs for each function's input and precision rules.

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

`pow(x, e)` takes a numeric signed exponent; `unit_power(x, a)` takes a p-adic
exponent. `diag` contains p-adic diagonal entries. `values` in the Mahler calls
contains p-adic samples or coefficients. `padic_abs` returns unsigned wide records;
`to_rational`, `square_class` and `form_discriminant` return signed wide records.

Every wrapper supports two forms:

```octave
result = ricemath.padic.from_integer(5, 1, 4);
[result, err] = ricemath.padic.from_integer(4, 1, 4);
```

The one-output form throws on a C error with identifier
`ricemath:padic:<kind_name>`. Kinds are `invalid_input`, `no_value`, `null_pointer`,
`panic` and `unknown_error`. The two-output form returns `result = []` and an error
struct on a C error; on success `err = []`. Conversion and shape errors can throw
`ricemath:padic:invalid_input` before the C call in either form; incompatible
broadcast dimensions can raise the host's dimension error.

Error fields are `status` (full C code, double), `kind_name`, `field`, `reason` and
`message` (text). Optional `expected`, `found`, `index`, `expected_value`,
`found_value` appear only when marked valid by the C detail mask. The current core
sets none. The code is `kind + 256 * (position + 1)` or just `kind` without a
position; positions are zero-based C argument indices. `field` is the core field
name, which can differ from the C argument name. Messages keep the core reason;
`invalid_input` uses `invalid input <field>: <reason>`, and other kinds use the
kind with underscores replaced by spaces, followed by `: <reason>`.

## Bits

The Rust core uses exact integer arithmetic, with no floating point. The binding
keeps primes, units, digits and unsigned 64-bit results as `uint64`; signed 64-bit
slope numerators are `int64`. Smaller integers use double exactly. A wide integer
record has `lo` and `hi` (`uint64`) holding its low and high 64 bits, in two's
complement for signed results. Pass this record to an `i128` argument to preserve
all 128 bits. Do not convert these words or a large unit to double for computation.
The example prints small integers using `%.12g`; this format is not a serialization
format for large integers. Results and fixture replays compare exact bits, with no
tolerance. C outputs and error details belong to each call.

## Lint and tests

`tools/gate.sh` checks the generated files with
`python3 -I tools/matlab/gen_mex.py --check`, then runs `mh_style`, `mh_lint` and
`mh_metric` on `matlab/` (with `--ci` where supported). The miss_hit configuration
sets script names and metric limits. A justified exception uses
`%| pragma Justify(mh_metric, "<metric>", "<reason>");` or
`% mh:ignore_style -- <reason>`; do not suppress a whole lint pass.
The gateway C lint uses GCC warnings and static analysis, clang-tidy and cppcheck
when available, with the project lint configuration and Octave headers.

The gate builds the MEX and produces the independent native Rust fixture results:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-padic-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_PADIC_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`matlab/tests/run_tests.m` runs every `test_*.m` file's `%!test` blocks.
`test_replay.m` checks the exact result bits, codes and core fields against the
native Rust replay, including errors and edge cases. `test_docs.m` checks the
script, output and every API name, and verifies a changed output line produces a
line-specific failure. `test_pkg.m` builds, installs, loads, calls and uninstalls
in a child Octave process with a temporary package prefix and package list. It
checks calls resolve to the installed files, removes temporary directories with
`onCleanup`, and requires completion in under one minute. It never installs to
the user's package store. The child process leaves parent package settings intact.
The README change is a single MATLAB/Octave bullet beside the other bindings.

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
