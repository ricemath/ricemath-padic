# Milestone PADIC-MS-RELEASE-f50e7d7f: Release: the next version

- PADIC-OWNER-FIX-CRATES-IO-PACKAGE-AND-RELEASE-WORKFLOW | Owner fix: crates.io package of ricemath-padic: include list in Cargo.toml, gate step for the package file list and size, release workflow with trusted publishing | 38dfddc63fe78e84facd8019392ca576b32c010c
- PADIC-PYTHON-PYO3-PYRMATHPADIC | Python pyrmathpadic by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - PADIC-PYTHON-PYO3-PYRMATHPADIC-1 | pyrmathpadic pyo3 (a): Cargo package python/pyo3 and the exception classes | 8d603ff4bc8d08b0f56792ace2b86afb7730d0d9
    - PADIC-PYTHON-WHEEL-PYRMATHPADIC | Python wheel pyrmathpadic: the Rust C library inside a platform wheel, import package pyrmathpadic, gate step, wheel workflow | 9330253991cafd845e861d34a7e43614c5c7b72b
  - PADIC-PYTHON-PYO3-PYRMATHPADIC-2 | pyrmathpadic pyo3 (b): every public ctypes function in the pyo3 module, by source module | 40943a484792d57366c666496a51dce226e4b02f
  - PADIC-PYTHON-PYO3-PYRMATHPADIC-3 | pyrmathpadic pyo3 (c): replay through pyo3, maturin wheel switch, gate wheel step and docs | a2fda7854eb66e7dfdec90c25eb3ce419e454b0a
- PADIC-REFACTORY-5-PADICCGO-PADICCGO-TEST-LOGEXP-CONVERT | Refactory 5: clear 22 lint standard v1 findings in 8 files (padiccgo, padiccgo-test, logexp, convert) with behaviour unchanged | b8659345ca82e23d3034dd837f348cce5f0bfc0e
