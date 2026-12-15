with AUnit.Test_Suites;

--  Tests of Ricemath_Padic.Arith: the replay of exact.tsv and ports of the
--  Rust tests of tests/arith.rs. Arith has no float arithmetic, so one
--  replay covers Float and Long_Float.

package Arith_Tests is

   function Suite return AUnit.Test_Suites.Access_Test_Suite;

end Arith_Tests;
