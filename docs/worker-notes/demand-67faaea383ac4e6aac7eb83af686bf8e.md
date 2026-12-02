This attempt fixes the five reported generator lint findings without changing the task plan.
I will inspect the existing implementation and its line budget, then make the smallest correction.
Validation will use the focused Rust tests and the declared project gate.
Replaced the five reported temporary list iterables with tuples; focused Rust tests pass (3 tests, 0.02 seconds). The CodeGraph index has no symbols; inspected the named files directly. Next: Refurb and full gate.
