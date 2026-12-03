Implement the seven Go conversion and expansion functions from the repository Rust definitions.
Write failing Go tests first, reuse the fixture replay helper, and preserve error validation order.
Keep implementation changes to the four assigned Go files; this required note records progress.
Run focused Go tests and the declared project gate; leave git writes to the launcher.
Read Rust definitions and existing Go helpers; wrote replay and property tests first. The 923 exact rows cover five functions; Mahler has a separate generated table, which the new tests also replay.
Confirmed tests failed on missing functions, then implemented all seven. First focused run passed all result comparisons, including 270 Mahler rows; corrected the test report's mistaken expectation of sympy rows for FromInteger (the table has none).
Focused race tests pass: 923 exact conversion/digit/reconstruction rows plus 270 Mahler rows and every requested Rust property-test port. Full gate is running; checking formatter and Go lint requirements next.
