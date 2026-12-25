with AUnit.Test_Cases;
--  Fixture replay of src/gamma.rs: factorial_unit, factorial_padic and
--  binomial_padic (tests/data/factorial.tsv).
package Gamma_Tests is
   procedure Register (T : in out AUnit.Test_Cases.Test_Case'Class);
end Gamma_Tests;
