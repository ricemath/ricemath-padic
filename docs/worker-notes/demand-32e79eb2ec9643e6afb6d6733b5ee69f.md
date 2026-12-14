I will compare the gate requirements with the GitHub runner setup.
I will add failing prerequisite checks before changing the setup.
I will install missing tools with repository or local versions and preserve the gate steps.
I will run focused workflow tests and the complete project gate.
The new setup coverage test failed on the original setup and named all missing providers. Added apt tools, pinned MISS_HIT, maturin and Excel packages, the Windows target, and the pyo3 fetch. Next: syntax checks and regression tests.
All 69 workflow tests pass, including removal cases. bash -n passed for both shell scripts, and node --check passed for the Node test. The complete nice-limited gate is running; no gate step was changed.
