# Release checklist: ricemath-padic 0.1.0

The owner does these steps. Nothing was published, tagged or pushed in the release row. Run the
commands from the repository root. The expected outputs below were not observed (except where
"Commands run in the release row" says so).

**Open before step 1:** `cargo package --list` has NOT been run (see the last section). Step 2 is
its first run.

## Owner steps

### 1. Licence check

```sh
grep '^license' Cargo.toml
cat LICENSE-MIT LICENSE-APACHE NOTICE PROVENANCE.md
```

Expected: `license = "MIT OR Apache-2.0"`; both licence texts; the copyright holder Kevin J. Rice;
`NOTICE` and `PROVENANCE.md` name every source used.

### 2. Review the package list

```sh
cargo package --list --offline
```

Expected: exit code 0 and one path per line. It must contain `Cargo.toml`, `README.md`,
`LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`, the files of `src/`, `tests/` (with
`tests/common/mod.rs`, `tests/fixtures/exact.tsv` and `tests/fixtures/MANIFEST`),
`examples/validation_report.rs` and `docs/validation-report.json`.

Review: `Cargo.toml` has no `include` or `exclude` key, so repository files such as `AGENTS.md`,
`CLAUDE.md`, `PLAN.md`, `tools/` and `docs/worker-notes/` (if present) are expected in the package
too. Decide whether to add an `exclude` key before publishing.

### 3. Remove `publish = false`

Delete the line `publish = false` and its comment in `Cargo.toml`. Update the status section of
`README.md` and the heading text of `CHANGELOG.md`, which say that nothing is published. Then:

```sh
grep -c '^publish' Cargo.toml
nice -n 10 tools/gate.sh
git commit -am "Release 0.1.0"
```

Expected: `0`; the last line of the gate is `GATE GREEN`; one new commit.

### 4. Dry run of the publish (needs the network)

```sh
cargo publish --dry-run
```

Expected: the package is built and verified, then a warning that the upload is aborted because of
the dry run; exit code 0.

### 5. Tag

```sh
git tag -a v0.1.0 -m "ricemath-padic 0.1.0"
git tag --list v0.1.0
```

Expected: `v0.1.0`.

### 6. Push

```sh
git push origin HEAD v0.1.0
```

Expected: the release branch and the new tag `v0.1.0` are accepted by the remote.

### 7. Publish

```sh
cargo publish
```

Expected: the upload of `ricemath-padic v0.1.0` succeeds; exit code 0. This cannot be undone (a
version can only be yanked).

## Open decisions for the owner

From `PLAN.md`, section "Open decisions for the owner":

1. Check the crates `padic` and `adic` (plan note). `PLAN.md` asked for this before the rows ran;
   the rows are now done, and no record of the check is in this repository. On a full overlap,
   decide whether to publish, narrow or drop.
2. The bounded precision `p^prec <= 2^62` until D1 (bigint).
3. Morita's gamma in 0.1 (adjustment 4 of `PLAN.md`) and its `2^20` cap.

Later, not in 0.1: arbitrary precision (after D1), the Hilbert symbol and quadratic forms over
`Q_p`, roots that are not simple, Newton polygons, factoring over `Z_p`, unramified and ramified
extensions, p-adic L-functions, operator traits (`Add`, `Mul`) on `Padic`, the Python package (its
own repository), calculator pages, a C ABI and other languages, the platform matrix of the owner
decision of 2026-11-28. `PLAN.md` also lists as later: square classes, p-adic factoring of
polynomials and the Mahler expansion.

Also not done (`PLAN.md`, "Not measured or not done in the seed"): no 1.85 toolchain build, no CI
workflow file, no speed measurement.

## Commands run in the release row

### `cargo package --list --allow-dirty --offline`

**Result: not run.** The session that wrote this file was refused permission for the command
("This command requires approval") and did not retry it. There are no output lines to record, and
the package content is NOT verified.

What was checked instead, by reading files only (this is not a result of cargo):

- `Cargo.toml` has no `include` or `exclude` key.
- A search of the `.rs` files for `include!`, `include_str!`, `include_bytes!`, `#[path]` and
  `CARGO_MANIFEST_DIR` found two uses: `examples/validation_report.rs` includes
  `tests/common/mod.rs`, and `tests/common/mod.rs` reads `tests/fixtures/exact.tsv`.
- Both files are tracked by git, so they are expected to be in the package.

### `nice -n 10 tools/gate.sh`

Run with the version 0.1.0. Exit code 0. Last lines:

```text
== no_std build for a microcontroller target (thumbv7em-none-eabihf)
   Compiling ricemath-padic v0.1.0
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.26s

GATE GREEN
```

(The local checkout path is left out of the `Compiling` line.) The gate also printed one warning,
`this lint expectation is unfulfilled` for `dead_code` in `examples/validation_report.rs` during
the example test; that file is outside the file set of the release row.

## crates.io package

### Gate step `crates.io package: file list and size`

Output line on this repository:

```text
crates.io package: 59 files, archive 169048 bytes
```

### Extra paths of the `include` list (`Cargo.toml`)

None (`EXTRA = ()` in the gate step). The data files that the crate tests read are under `tests/`
(`tests/data/`, `tests/fixtures/`), which the list of step 1 holds.

### Test files left out of the package (owner answer 2026-12-07)

The package holds the crate and the tests of its functions, not the tests of the repository. Each
entry below is a `"!/tests/<file>.rs"` entry at the end of `include`; no test file changed.

| File | Reason |
| --- | --- |
| `tests/check_fn_docs.rs` | runs `tools/lint/check_fn_docs.py` (a repository tool) |
| `tests/doc_examples.rs` | reads `docs/guide/` pages and checks the links of `README.md` to repository documents |
| `tests/lint_standard.rs` | runs `tools/lint/check_lints.py` (a repository tool) |
| `tests/oracle_density.rs` | runs `tools/oracle/gen_fixtures.py` (a repository tool) |
| `tests/oracle_refactory.rs` | runs `tools/oracle/gen_fixtures.py` (a repository tool) |
| `tests/sverif.rs` | reads `PLAN.md`, `docs/`, `go/` and `capi/tests/replay.rs` (`capi/` is a nested package that `cargo package` never includes) |

### Trusted publishing (owner steps, after the first publish by hand)

1. crates.io, crate `ricemath-padic`, Settings, Trusted Publishing: add GitHub repository
   `ricemath/ricemath-padic-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub, repository Settings, Environments: add environment `crates-io` with required reviewers.
3. `.github/workflows/release.yml` runs on a pushed tag `v<version>`. It publishes nothing for a
   version that is on crates.io. It uses no stored token.

### Proof: the packed crate builds and tests outside the work tree

Earlier run (`include` list with 25 extra repository paths), `cargo package --allow-dirty
--offline`, exit 0, last line:

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.27s
```

In that run, `cargo test --offline` in a copy of `target/package/ricemath-padic-0.1.0/` (in the
ignored folder `target/pkg-proof/`, with one `[workspace]` line added to the copy's `Cargo.toml`)
failed on one error only: ``couldn't read `tests/../capi/tests/replay.rs` `` from `tests/sverif.rs`.
With that file added by hand, it exited 0, last line:

```text
all doctests ran in 0.67s; merged doctests compilation took 0.62s
```

The current list leaves out `tests/sverif.rs` and the five other repository tests above, so the
tests in the package are a subset of the tests that passed in that copy. NOT YET RUN with the current
list: `cargo package --allow-dirty --offline` and `cargo test --offline` in a copy outside the
repository. This session could not run `cargo` outside `tools/gate.sh`. The owner runs both and
writes their last lines here. The temporary copy of the earlier run was removed.
