Implement the owner-approved smaller scope: general Hensel lifting only.
Read repository rules and existing modular arithmetic before coding.
Generate exact independent reference data; prove the Rust test fails before implementation.
Run focused tests and the declared gate; leave roots_in_zp for its own row.
CodeGraph has an empty index; source inspection found reusable Horner and modular helpers.
Generated 296 exact cases; independent Newton and brute-force/digit routes agree. Running the new test before adding the API.
Failing-first test now fails only on the missing API. Implemented checked general Newton lifting and its spec; next verify focused tests and lints.
Focused tests pass in 0.03 seconds; spec check passes. Added nonlinear simple-lift agreement, degree-32 successes, strict-condition failures, and the maximal working-modulus boundary.
Full gate passes formatting, clippy, spec/docs checks, and Python lint; Rust suite is running. All 304 generated cases pass, including high-degree and maximum-modulus cases.
Standard Rust suite and doctests pass; validation report matches. Gate is now checking no_std mode, then documentation and the optional embedded target.
Complete: all 304 generated rows and route P tests pass; failing-first import failure was observed. Full tools/gate.sh finished GATE GREEN, including no_std tests and embedded-target build. Scope remains hensel_lift_general only.
