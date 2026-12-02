This attempt fixes the five reported generator lint findings without changing the task plan.
I will inspect the existing implementation and its line budget, then make the smallest correction.
Validation will use the focused Rust tests and the declared project gate.
Replaced the five reported temporary list iterables with tuples; focused Rust tests pass (3 tests, 0.02 seconds). The CodeGraph index has no symbols; inspected the named files directly. Next: Refurb and full gate.
Refurb passes with no findings. A replay with system Python changed only the version header; replayed with the specified Python 3.14.4 interpreter to restore it and confirmed all data rows match. Full gate is still running.
Complete: all five FURB109 findings fixed with no added code lines. Refurb passes, focused tests pass, generator values are unchanged, and tools/gate.sh finished with GATE GREEN. No Rust implementation or spec changes were needed.
