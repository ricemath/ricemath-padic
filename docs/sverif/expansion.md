# Expansion after release 0.1

This is a proposal, not a change to PLAN.md, the work packet, the release scope or the API.
Inputs: AGENTS.md, PLAN.md, PROVENANCE.md, docs/sverif/dod.md, all 17 spec files,
public function declarations and src/lib.rs re-exports. No implementation is proposed for this row.
The draft YAML files use the spec/ fields; their fixture and test paths are future deliverables,
not claims that those files exist. Proposed row names are descriptive labels, not service task IDs.

## Source and licence boundary

- R: repository definitions in the named spec or PLAN.md, under MIT OR Apache-2.0.
  Convenience use cases below are design inferences from those definitions, not upstream claims.
- B: the named books in PROVENANCE.md, versions "as published"; copyrighted books, citation only,
  with no permission to copy text or code inferred. All remain `read: none`, locator `missing`.
- X: sympy 1.14.0 documentation, BSD-3-Clause, approved in PROVENANCE.md; mpmath 1.3.0,
  BSD-3-Clause, is only the recorded companion dependency, not a p-adic oracle.
  Existing spec claims support possible value routes; no new upstream availability was verified.
- SKIPPED: upstream module and adjacent-module names/docstrings from sympy 1.14.0 and mpmath 1.3.0;
  this run prohibits network, so no download was attempted. No upstream source code was read.
- SKIPPED: `padic` and `adic` documentation. PROVENANCE.md records neither version nor licence;
  licence and pinned-version checks must precede any reading. No overlap conclusion is possible.
- SKIPPED: book/paper text; not supplied locally as task inputs. No locator or direct reading is claimed.
  No new source is introduced, no denylisted source was read, and no reference values are supplied.
  No external dataset is needed for these proposals. Any later dataset needs its own terms and owner check.

## What is already present

PLAN.md's later list is historical. spec/hilbert_symbol.yaml and quadratic_form.yaml implement
Hilbert symbols, square classes and quadratic-form invariants; general_hensel.yaml and
roots_in_zp.yaml cover non-simple lifting and bounded root enumeration; newton_polygon.yaml and
mahler.yaml cover polygons and transforms. nth_root.yaml and unit_power.yaml also extend the
original scope. These are not new candidates. Their original deferral was a release scope choice,
not a recorded mathematical obstacle; that reason no longer excludes the bounded APIs that exist.
The root re-exports omit some module APIs, so absence there alone does not establish a gap (D1.14).

## Candidate table

Signatures are Rust sketches; new types below are conceptual and require separate design.
All candidates retain no_std, no allocation, no dependency, exact arithmetic and checked overflow.
O = independent Python integers/fractions; S = a second independent construction; X = approved
external values where available; P = Rust properties. Oracles never call the implementation.
Sizes count Medium rows, not functions alone: core includes Rust, spec, oracle, generated fixtures
and tests. The top four drafts specify their bounded domains without further mathematical research.

| ID / kind | Name and Rust signature sketch | User reason and source | Source / licence | Oracle route | Core size / needs |
|---|---|---|---|---|---|
| C1 Convenience | `truncate(x: &Padic, absolute_precision: i32) -> Result<Padic, Error>` | Callers comparing results need a shared absolute precision without rebuilding digits (R: spec/arith.yaml; D4.5). | R; B: Gouvea, unread, citation only. | O: residue reduction; S: digit prefix; X: none; P: idempotence and nested truncation. | 1 m; draft truncate.yaml; no new tool, lint checker, crate or research. |
| C2 Convenience | `scale_p(x: &Padic, exponent: i32) -> Result<Padic, Error>` | Callers with a valuation shift avoid constructing an approximate power of p and losing digits (R: PLAN.md C1; spec/arith.yaml). | R; B: Gouvea, unread, citation only. | O: shift v and A; S: scaled exact fractions; X: none; P: inverse shifts, including zero bounds. | 1 m; draft scale_p.yaml; no new tool, lint checker, crate or research. |
| A4 Adjacent | `polynomial_value(coeffs: &[i64], x: &Padic) -> Result<Padic, Error>` | A caller with Hensel's coefficient slice can check the polynomial at a result without writing its own precision loop (R: spec/hensel.yaml). | R; B: Cohen, unread, citation only. | O: modular Horner; S: direct powers in fractions; X: none; P: constant/linear cases and certified roots. | DISC-7 owner; 1-2 m; draft polynomial_value.yaml; no new tool or crate; retain bounded Z_p domain. |
| C4 Convenience | `mahler_evaluate(coeffs: &[Padic], x: u64) -> Result<Padic, Error>` | A caller with Mahler coefficients wants one integer argument rather than all consecutive values (R: spec/mahler.yaml). | R; B: Robert, unread, citation only. | O: binomial sum; S: repeated differences at small x; X: none; P: agreement with mahler_values. | 1-2 m; draft mahler_evaluate.yaml; checked binomial intermediates; no new tool, lint checker or crate. |
| C5 Convenience | `batch_inverse(xs: &[Padic], out: &mut [Padic]) -> Result<usize, Error>` | A caller with many values can use one checked slice API (R: spec/arith.yaml inverse; frequent batch use is an inference). | R; B: Cohen, unread, citation only. | O: per-entry modular inversion; S: Euclid; X: mod_inverse via existing spec route; P: each product is one to common precision. | 1-2 m; decide scalar loop versus shared inversion, maximum length, zero and partial-output policy; no new dependency or checker. |
| C6 Convenience | `nth_roots(x: &Padic, n: u64, out: &mut [Padic]) -> Result<usize, Error>` | Callers need every branch rather than the selected nth_root (R: spec/nth_root.yaml). | R; B: Robert, unread, citation only. | O: torsion multiplication; S: small-modulus enumeration; X: nthroot_mod only after domain check; P: count and powers. | 2 m; keep n coprime to p; decide order, capacity and p cap; research branch precision at p=2; no new crate/checker. |
| S1 Sibling | `factor_zp(p: u64, coeffs: &[i64], prec: u32, out: &mut [Factor]) -> Result<usize, Error>` | Roots alone do not supply higher-degree factors (R: PLAN.md later list, factoring over Z_p). | R; B: Cohen, unread, citation only. | O: modular factor lifting; S: exhaustive small-degree factors; X: none until approved documentation confirms domain; P: product reconstruction. | At least 4 m; bound degree and factor storage, square-free versus repeated factors, research and new Factor design; no dependency approved. |
| S2 Sibling | `unramified_mul(ctx: &Unramified, a: &[u64], b: &[u64], out: &mut [u64]) -> Result<usize, Error>` | Users of nonsplit polynomial factors need extension arithmetic (R: PLAN.md extensions). | R; B: Gouvea/Robert, unread, citation only. | O: quotient-polynomial arithmetic; S: small-ring tables; X: none; P: field identities at capped precision. | At least 6 m; new context/type design and irreducibility research; DISC-7 scope decision; no extra crate/checker approved. |
| S3 Sibling | `big_from_rational(ctx: &BigPadicContext, num: &[u64], den: &[u64], out: &mut [u64]) -> Result<usize, Error>` | More digits are needed when u64 precision is insufficient (R: PLAN.md D1 deferral). | R; B: Gouvea, unread, citation only. | O: Python big integers; S: digit division; X: none; P: prefix agreement with bounded conversions. | At least 6 m; BLOCKED on D1 and storage/overflow design, possible separate crate requires approval; no dependency or allocation change authorized. |
| S4 Sibling | `impl core::ops::Add for Padic { type Output = Result<Padic, Error>; ... }` | Expression syntax could reduce boilerplate for checked arithmetic (R: PLAN.md operator-trait deferral). | R; no external text needed. | O/S: same exact-fraction routes as add; X: none; P: equality with named API and error preservation. | 1-2 m; decide ownership variants and fallibility ergonomics; no binding work for syntax-only API, no new checker or crate. |
| A1 Adjacent | `crt_pair(a: u64, m: u64, b: u64, n: u64) -> Result<(u64, u64), Error>` | Combining local congruences is the next step after separate prime computations (R: spec/expansion.yaml reconstruction; design inference). | R; B: Cohen, unread, citation only. | O: Euclidean CRT; S: small brute force; X: none until documentation checked; P: both congruences. | 1-2 m; owned by modular-arithmetic/CRT catalog crate, not DISC-7; exact shelf ID unavailable here, owner must assign; decide coprimality and overflow. |
| A2 Adjacent | `local_norm(ctx: &Extension, x: &[u64]) -> Result<Padic, Error>` | Extension users need a base-field invariant after multiplication (R: PLAN.md extensions; design inference). | R; B: Serre, unread, citation only. | O: multiplication-matrix determinant; S: conjugate product in small extensions; X: none; P: multiplicativity. | At least 3 m after S2; owner: DISC-7 if extensions retained, otherwise the owner-assigned extension-arithmetic catalog crate (ID unavailable); research ramification and precision. |
| A3 Adjacent | `padic_l_value(ctx: &LContext, s: &Padic) -> Result<Padic, Error>` | Analytic users may need L-values beyond log/exp (R: PLAN.md L-functions; B: Koblitz title only). | R; B: Koblitz, unread, citation only; no data source selected. | O/S: not yet defined; X: none; P: interpolation identities only after normalisation chosen. | Unsizeable implementation until research; scope 2 m research first; proposed owner DISC-7 with catalog-owner confirmation, possible analytic crate boundary; no dependency/checker approved. |

## Deferral and delivery rules

S1, S2 and S4 were deferred by PLAN.md's release scope, with no individual technical reason given.
The scope reason still holds for 0.1; post-release inclusion needs approval. S3 additionally waits
for D1, which still holds. A3 was explicitly deferred too: its normalisation and bounded algorithm
remain unresolved. Ramified extensions remain deferred even if bounded S2 is selected.
No claim is made about functions in an unread upstream module. Revisit this inventory only in a
separate authorized task when pinned, licence-approved documentation is available.

For each function, add **1-2 m per surface** for C, wasm, Go pure, Go cgo and ctypes: **5-10 m**
above the core estimate, covering public signature, errors, generated declarations as applicable,
exact fixture replay, edge tests and documentation. Thus C1/C2 cost **6-11 m** each across the
present five done-bar surfaces; A4/C4 cost **6-12 m**. Do not hide this work in one core row.
Pyo3 is absent per D5: add **2-3 m** to establish its surface plus **1-2 m per function** if selected;
it requires a separate owner dependency decision, and is not silently part of the current done bar.
Perl, MATLAB, Excel and XLL exist outside D5's five surfaces: reserve another **1-2 m per function
per selected surface** when the owner extends that bar. Non-function syntax S4 has Rust-only cost.
S2/S3's new representations invalidate these binding estimates; scope their ABI separately.

Every future core row needs an explicit exception to the current row file set for oracle generation
and fixture changes, and seed-module access for C2; no such edits are authorized by these drafts.
Tests must use generated exact equality, start by failing before implementation, and finish under
one minute each. No Petri change, whole-board read, runtime logfile read, new dependency or state
file is part of this proposal. The four drafts name their tests and Given/When/Then cases.
The fixed toolchain/lint gates suffice for the four drafted candidates; no new tool or lint checker is proposed.
The release done bar D1-D7 applies to future delivery, not just presence of these draft files.

Gate environment: the packet's temporary directory inside the checkout conflicts with the
existing Octave package-isolation test, which requires output outside the checkout. The first
run reached 6,821 MATLAB replay rows with zero differences but failed that isolation test.
Use a fresh isolated temporary directory outside the checkout for TMPDIR and retain the local
cache for a full rerun; do not change the package test or the package-output guard.

Validation outcome: the second full run passed through Octave, Excel and XLL static analysis,
then exited 1 because Wine could not create server state in the read-only system runtime
directory. A writable XDG_RUNTIME_DIR did not resolve that failure. The XLL Wine harness
remains unverified; the full gate did not reach GATE GREEN. No test or guard was weakened.

## Ranked candidates and decisions before starting

1. **C1 truncate** — [draft](proposed/truncate.yaml); approve name and absolute-precision rejection policy.
2. **C2 scale_p** — [draft](proposed/scale_p.yaml); approve seed-module scope and checked zero-bound shifts.
3. **A4 polynomial_value** — [draft](proposed/polynomial_value.yaml); approve integral argument domain and common absolute output cap.
4. **C4 mahler_evaluate** — [draft](proposed/mahler_evaluate.yaml); approve u64 argument and checked i128 binomial cap.
5. **C5 batch_inverse** — choose zero, length, output-on-error and scalar-loop policy before drafting.
6. **C6 nth_roots** — settle deterministic ordering, p=2 precision, capacity and branch-count cap.
7. **S4 operator Add** — decide whether Result-valued operators improve the checked API enough to include.
8. **A1 crt_pair** — identify its catalog shelf and owner; settle coprime-only input and overflow policy.
9. **S1 factor_zp** — approve bounded square-free scope, factor representation and research rows.
10. **S2 unramified_mul** — assign extension ownership and approve context design before new APIs.
11. **A2 local_norm** — finish S2 and choose unramified-only domain and precision contract.
12. **S3 big_from_rational** — resolve D1 and storage/dependency policy before scheduling implementation.
13. **A3 padic_l_value** — approve a research row, normalisation and catalog boundary before sizing implementation.
