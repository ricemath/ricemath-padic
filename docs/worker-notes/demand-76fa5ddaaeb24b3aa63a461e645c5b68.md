Implement MATLAB error forms and exact fixture replay for packet revision 4.
Read the repository plan and binding contract before changing code.
Write error tests first, then make the smallest binding changes needed.
Run focused Octave tests and the declared gate; record counts and timings.
Wrote error tests first; existing wrappers expose one output and MEX throws away C details. Packet owner exceptions cover the generator and gateway changes needed here.
Confirmed the first error test fails on the original single-output wrapper. Implemented per-call C details and generated additive wrapper outputs; now adding all-function wire decoding and bit comparisons.
Both error-form tests now pass, including success reset and broadcast failure. Running full fixture replay; split message formatting into a helper to keep miss_hit complexity within limits.
Full wire replay and project gate are running. MATLAB style, lint and metrics pass after the helper split; regenerated bindings pass their reproducibility check.
