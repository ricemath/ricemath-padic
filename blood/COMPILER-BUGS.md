# Blood compiler faults

## Purpose

This document records compiler faults found by this port for Blood developers.
Each entry contains a complete reproducer and diagnostics, with a workaround when available.

## Section parts

- Source and package
- Commands and environment
- Expected and actual output
- Workaround and notes, including sizes tried

No suspected compiler fault has been identified. The following language limit has a working port representation.

## Language limit: native 128-bit integers

### Source

Save as `main.blood` in a fresh directory outside the workspace:

```blood
namespace native_limit
pub fn identity(n: u128) -> u128 { n }
```

### Package

Save as `package.blood` beside it:

```blood
Package { name: "native_limit", caps: [] }
```

### Commands

From that directory, with the installed offline toolchain:

```sh
ulimit -v 8388608
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood --version
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood check
```

### Environment

- Compiler output: `blood 0.0.25 (store vintage #e480e909)`
- OS: Ubuntu 26.04.1 LTS; Linux 7.0.0-44-generic
- Processor architecture: x86_64

### Expected

A native unsigned 128-bit identity function would type-check if this integer width were supported.

### Actual

Exit status 1. Complete compiler diagnostic (cache-directory notices excluded):

```text
[load] rejected unbound_name: u128 (main.blood) at main.blood:2:20
 --> main.blood:2:20
  |
2 | pub fn identity(n: u128) -> u128 { n }
```

### Workaround

`wide.blood` supplies private two-word storage and only the arithmetic needed by this port.
The public `i128` and `u128` names are refinement types over that storage, with an unconditional rule.
Signed values use two's complement; unsigned values use magnitude. The refinement constructor accepts
an inferred record, for example `ricemath_padic.i128(.{ hi: 0, lo: 2 })`.
A negative one has both words equal to `18446744073709551615`.
No native function is omitted. Adding native 128-bit integers would remove these explicit constructors.

### Notes

The reproducer uses one parameter and one return value; no larger program is necessary.
The port exercises 0, 1, 64-bit maxima, signed 128-bit minima and maxima, and the unsigned 128-bit maximum.
No foreign linkage is used. Compiler stores and all executions remain in fresh copies outside `blood/`.
