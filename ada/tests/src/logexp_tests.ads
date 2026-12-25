with AUnit.Test_Cases;
--  Fixture replay of src/logexp.rs: log (exact.tsv) and the unit power and
--  n-th root functions (tests/data/unit_power.tsv, tests/data/nth_root.tsv).
package Logexp_Tests is
   procedure Register (T : in out AUnit.Test_Cases.Test_Case'Class);
end Logexp_Tests;
