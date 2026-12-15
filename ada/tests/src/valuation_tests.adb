with AUnit.Assertions; use AUnit.Assertions;
with Ada.Strings.Unbounded;
with Fixture_Reader;
with Interfaces;
with Replay;
with Ricemath_Padic; use Ricemath_Padic;
with Ricemath_Padic.Valuation; use Ricemath_Padic.Valuation;

package body Valuation_Tests is
   use type Interfaces.Unsigned_64;
   use type Integer_128;
   use type Unsigned_128;
   subtype U64 is Interfaces.Unsigned_64;
   subtype Vector is Fixture_Reader.String_Vectors.Vector;

   function Run_Valuation (Name : String; P : U64; Args : Vector)
     return Replay.Outcome is
      function Outcome (R : Result) return Replay.Outcome
      is (if R.Kind /= Ok then
            (True, R.Kind, Ada.Strings.Unbounded.To_Unbounded_String (R.Name))
          else (False, Replay.Fields (Replay.Trim (R.Value'Image))));
   begin
      if Name = "valuation" then
         return Outcome (Ricemath_Padic.Valuation.Valuation (P, Integer_128'Value (Args (0))));
      elsif Name = "rational_valuation" then
         return Outcome (Rational_Valuation
           (P, Integer_128'Value (Args (0)), Integer_128'Value (Args (1))));
      elsif Name = "factorial_valuation" then
         return Outcome (Factorial_Valuation (P, U64'Value (Args (0))));
      elsif Name = "binomial_valuation" then
         return Outcome (Binomial_Valuation
           (P, U64'Value (Args (0)), U64'Value (Args (1))));
      end if;
      declare
         R : constant Fraction_Result := Padic_Abs
           (P, Integer_128'Value (Args (0)), Integer_128'Value (Args (1)));
      begin
         if R.Kind /= Ok then
            return (True, R.Kind, Ada.Strings.Unbounded.To_Unbounded_String (R.Name));
         end if;
         return (False, Replay.Fields
           (Replay.Trim (R.Num'Image) & ";" & Replay.Trim (R.Den'Image)));
      end;
   end Run_Valuation;

   --  Given every valuation fixture, when replayed, then values agree exactly
   --  and errors agree by kind and name. Integer results serve both float modes.
   procedure Replay_All (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab : constant Fixture_Reader.Table := Fixture_Reader.Read ("tests/fixtures/exact.tsv");
      Names : constant Vector := Replay.Fields
        ("valuation;rational_valuation;factorial_valuation;binomial_valuation;padic_abs");
      Rows : constant array (0 .. 4) of Natural := [93, 44, 62, 55, 44];
      Errors : constant array (0 .. 4) of Natural := [12, 11, 1, 8, 6];
   begin
      for K in 0 .. 4 loop
         declare
            R : constant Replay.Report := Replay.Run (Tab, Names (K), Run_Valuation'Access);
         begin
            Assert (R.Failures.Is_Empty,
                    Names (K) & (if R.Failures.Is_Empty then "" else R.Failures (0)));
            Assert (R.Rows = Rows (K) and R.Error_Rows = Errors (K), "replay counts");
         end;
      end loop;
   end Replay_All;

   --  Given small integers, when valued, then product and sum laws hold.
   procedure Identities (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Primes : constant array (1 .. 4) of U64 := [2, 3, 5, 7];
      Factors : constant array (1 .. 5) of Integer_128 := [1, 6, 25, 98, 1024];
   begin
      for P of Primes loop
         for A in Integer_128 range 1 .. 59 loop
            for B of Factors loop
               declare
                  VA : constant Integer_128 := Ricemath_Padic.Valuation.Valuation (P, A).Value;
                  VB : constant Integer_128 := Ricemath_Padic.Valuation.Valuation (P, B).Value;
                  VS : constant Result := Ricemath_Padic.Valuation.Valuation (P, A + B);
               begin
                  Assert (Ricemath_Padic.Valuation.Valuation (P, A * B).Value = VA + VB, "product valuation");
                  Assert (VS.Kind = Ok and then VS.Value >= Integer_128'Min (VA, VB), "sum");
                  if VA /= VB then
                     Assert (VS.Value = Integer_128'Min (VA, VB), "unequal valuations");
                  end if;
               end;
            end loop;
         end loop;
      end loop;
   end Identities;

   --  Given small factorials, when Legendre is used, then direct division
   --  agrees, and binomial valuation is symmetric. Also test u64::MAX.
   procedure Factorials (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Primes : constant array (1 .. 6) of U64 := [2, 3, 5, 7, 11, 13];
      F : Unsigned_128 := 1;
   begin
      for N in U64 range 1 .. 30 loop
         F := F * Unsigned_128 (N);
         for P of Primes loop
            declare
               Rest : Unsigned_128 := F;
               Want : Integer_128 := 0;
            begin
               while Rest mod Unsigned_128 (P) = 0 loop
                  Rest := Rest / Unsigned_128 (P);
                  Want := Want + 1;
               end loop;
               Assert (Factorial_Valuation (P, N).Value = Want, "Legendre");
               for K in U64 range 0 .. N loop
                  Assert (Binomial_Valuation (P, N, K).Value =
                          Binomial_Valuation (P, N, N - K).Value, "symmetry");
               end loop;
            end;
         end loop;
      end loop;
      Assert (Factorial_Valuation (2, U64'Last).Value = Integer_128 (U64'Last - 64), "u64 max");
   end Factorials;

   --  Given zero or extreme inputs, when checked, then errors and order match Rust.
   procedure Boundaries (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R : constant Fraction_Result := Padic_Abs (2, Integer_128'First, 1);
   begin
      Assert (Ricemath_Padic.Valuation.Valuation (2, Integer_128'First).Value = 127, "i128 min magnitude");
      Assert (R.Kind = Ok and then R.Num = 1 and then R.Den = 2**127, "exact norm");
      Assert (Ricemath_Padic.Valuation.Valuation (0, 0).Name = "p", "prime before zero");
      Assert (Rational_Valuation (4, 0, 0).Name = "p", "prime before denominator");
      Assert (Rational_Valuation (2, 0, 0).Name = "den", "denominator before numerator");
      Assert (Rational_Valuation (2, 0, 1).Kind = No_Value, "zero valuation");
      Assert (Padic_Abs (2, 0, 0).Name = "den", "zero norm denominator check");
      Assert (Binomial_Valuation (4, 0, 1).Name = "p", "prime before k");
      Assert (Binomial_Valuation (2, 0, 1).Kind = No_Value, "k above n");
      Assert (Factorial_Valuation (18_446_744_073_709_551_557, U64'Last).Value = 1,
              "prime above maximum modulus");
   end Boundaries;

   --  Given small fractions, when exact norms are multiplied, then the
   --  product formula holds with the ordinary absolute value.
   procedure Norms (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Primes : constant array (1 .. 4) of U64 := [2, 3, 5, 7];
      type Fraction is record
         Num, Den : Integer_128;
      end record;
      Inputs : constant array (1 .. 3) of Fraction := [(360, 7), (-2, 1225), (49, 30)];
   begin
      for X of Inputs loop
         declare
            N, D : Unsigned_128 := 1;
         begin
            for P of Primes loop
               declare
                  R : constant Fraction_Result := Padic_Abs (P, X.Num, X.Den);
               begin
                  Assert (R.Kind = Ok, "norm exists");
                  N := N * R.Num;
                  D := D * R.Den;
               end;
            end loop;
            Assert (N * Unsigned_128 (abs X.Num) = D * Unsigned_128 (X.Den), "norm product");
         end;
      end loop;
   end Norms;

   procedure Register (T : in out AUnit.Test_Cases.Test_Case'Class) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Replay_All'Access, "Valuation exact fixture replay");
      Register_Routine (T, Identities'Access, "Valuation product and sum laws");
      Register_Routine (T, Factorials'Access, "Valuation factorial and binomial laws");
      Register_Routine (T, Norms'Access, "Valuation norm product formula");
      Register_Routine (T, Boundaries'Access, "Valuation boundaries and error order");
   end Register;
end Valuation_Tests;
