Status: draft for the owner. Not posted.

Before a post, the owner checks:

- The repository is public.
- The tag or commit of the install line exists. The install line uses `TAG-OR-COMMIT`; no Blood release tag of this package exists yet (`git tag -l` shows none).
- The rules of each venue were read again on the day of the post.
- The Blood version of the text is still the tested one (Blood 0.0.25).

Result of the run that wrote this file: nothing was posted, sent or submitted, no account was made, no log-in was made, and no issue, discussion or pull request was opened. The web pages of the Blood project were not read in this run (offline), so every venue below is marked `not read in this run` except where the compiler or the repository states a fact.

## Venues

The compiler (`blood guide packages`, read on 2027-01-01) names one Blood project address: `https://github.com/anomalyco/blood`. The guide names no chat, no forum, no discussion board and no news place for programming languages. No such place is listed below.

### 1. Blood project repository

- Name: Blood project repository (anomalyco/blood).
- Link: https://github.com/anomalyco/blood (named by the compiler guide, `blood guide packages`, read on 2027-01-01).
- What it is: the home of the Blood compiler and of Blood's own packages.
- Who may post: not read in this run.
- Posting rules: not read in this run. Rules page: not read in this run.
- Account needed: not read in this run.
- Form wanted (length, title, tags): not read in this run.
- Date the page was read: not read in this run.

### 2. Chat, forum, discussions and news places of Blood

- Not listed. No page that was read names one. Mark: not read in this run.

### 3. General news place for programming languages

- Not listed. No page of the Blood project that was read names one. Mark: not read in this run.

## Texts

### Short text (at most 280 characters)

ricemath_padic: p-adic arithmetic, logarithms, roots, Hensel lifting and Newton polygons for Blood. Pure Blood: no C, caps: []. Each ported function gives the same bits as the Rust library. Blood 0.0.25 is pre-alpha; this package is young. MIT or Apache-2.0.

### One-paragraph text

ricemath_padic is a native Blood package for p-adic numbers. It does p-adic arithmetic, logarithms, roots, Hensel lifting, Newton polygons and quadratic forms. It is written in Blood only, calls no C library and no Rust library, and asks for no capability of the host (caps: []). Each ported function gives the same bits as the Rust library of the repository. It is tested with Blood 0.0.25. Blood is pre-alpha, and this package is young. The licence is MIT or Apache-2.0. To add it, run `blood pkg add github:ricemath/ricemath-padic@TAG-OR-COMMIT --path blood/padic`. Report a fault at https://github.com/ricemath/ricemath-padic.

### Long text

Title: ricemath_padic: p-adic numbers for Blood

The p-adic numbers are an exact kind of number. Each one is a prime power times a unit, known to a stated number of digits. The package ricemath_padic does p-adic arithmetic, logarithms, roots, Hensel lifting, Newton polygons and quadratic forms.

It is a native Blood package. It is written in Blood only. It has no C code, it calls no C library and no Rust library, and it asks for no capability of the host. Its manifest says caps: [].

Each ported function gives the same bits as the Rust library of the repository. The repository tests this with a replay that compares every function that it covers with the Rust results.

The Rust library has 53 public functions. Each one has a Blood twin. The number forms with the endings _ratio, _i64, _u and _propagate are not in Blood. They need the shared number types as a Blood package.

This package is tested with Blood 0.0.25. Blood is pre-alpha. It changes often and is not for production use. This package is young.

Speed: the performance page records measurements on one computer. Its final comparison shows no speed change above the measurement noise.

The licence is MIT or Apache-2.0, at your option.

To add the package, run:

    blood pkg add github:ricemath/ricemath-padic@TAG-OR-COMMIT --path blood/padic

To report a fault, open it in the repository of the package: https://github.com/ricemath/ricemath-padic.

## Truth: what proves each statement

The install line is the line of `blood/README.md`, with the commit id written as `TAG-OR-COMMIT` in the texts. The README line is `blood pkg add github:ricemath/ricemath-padic@<full commit id> --path blood/padic`: see `blood/README.md`, section Install.

- The package is a native Blood package with `caps: []`: `blood/padic/package.blood` (line 1).
- It has no C code: `blood/` has no `.c` or `.h` file (checked with `find blood -name "*.c" -o -name "*.h"`, which printed nothing).
- The package version is 0.1.2: `blood/padic/package.blood` (line 1).
- The Rust library has 53 public functions, each with a Blood twin: `src/*.rs` (the `pub fn` lines before `#[cfg(test)]`) and `blood/padic/*.blood`; the check `blood/check_names.mjs` prints `Blood public names: pass`.
- The number forms with the endings _ratio, _i64, _u and _propagate are not in Blood: `blood/README.md`, line 742 (`Not in this language:`).
- Each ported function gives the same bits as Rust: `blood/PERFORMANCE.md`, section "Benchmarks" and the line on the replay `check.main`; the Rust side is `examples/blood_table.rs`.
- Tested with Blood 0.0.25: `blood/README.md`, line 5 (the bold line, "tested with Blood 0.0.25 only"); `blood/PERFORMANCE.md`, table "Environment" (`blood 0.0.25`).
- Blood is pre-alpha and not for production use: `blood/README.md`, line 5.
- The package is young: `blood/padic/package.blood` has version 0.1.2; no older Blood release of the package is named in the repository. (This is a description of the age of the package, not a measurement.)
- The speed statement: `blood/PERFORMANCE.md`, section "Before and after (final comparison)": no speed change above the measurement noise.
- The licence is MIT or Apache-2.0: `README.md` (the licence line) and the files `LICENSE-MIT` and `LICENSE-APACHE`.
- To report a fault, the repository address: `blood/README.md`, the links at the top of the page; `README.md`.
- Blood 0.0.25 is the compiler version, `blood --version`, which printed `blood 0.0.25 (store vintage #e480e909)` on 2027-01-01.
- The repository tags: `git tag -l` shows `c-v0.1.2`, `go/v0.1.2`, `py-v0.1.2`, `v0.1.0` and `v0.1.1`. None of them is a Blood release of this package, so the texts name none of them and write `TAG-OR-COMMIT`.
- The Blood project address `https://github.com/anomalyco/blood`: `blood guide packages` (the compiler's own guide, read on 2027-01-01).
