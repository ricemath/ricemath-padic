I will inspect the failing number_forms test and package inclusion rules at the declared base.
I will fix the missing packaged support module within the packet scope, then run focused package and lint checks.
I will not run the full gate because the task instructions prohibit it and its runtime exceeds the session budget.
The packaged test had a module path mismatch and Cargo explicitly excluded the helper folder; I fixed both scoped causes.
Next I will package the crate and run the number_forms integration tests from the extracted package, then check formatting/lints.
