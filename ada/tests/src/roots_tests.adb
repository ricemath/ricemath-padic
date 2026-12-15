with AUnit.Assertions; use AUnit.Assertions;
with Ada.Strings.Unbounded;
with Fixture_Reader;
with Interfaces;
with Replay;
with Ricemath_Padic; use Ricemath_Padic;
with Ricemath_Padic.Arith;
with Ricemath_Padic.Convert;
with Ricemath_Padic.Expansion;
with Ricemath_Padic.Roots; use Ricemath_Padic.Roots;

package body Roots_Tests is
   subtype U64 is Interfaces.Unsigned_64;
   subtype Vector is Fixture_Reader.String_Vectors.Vector;
   use type Interfaces.Unsigned_64;
   use type Convert.Integer_128;

   function Run_Roots (Name : String; P : U64; Args : Vector)
     return Replay.Outcome is
   begin
      if Name = "teichmuller" then
         return Replay.Outcome_Of
           (Teichmuller (P, U64'Value (Args (0)),
                         Interfaces.Unsigned_32'Value (Args (1))));
      end if;
      declare
         X : constant Padic := Replay.Parse (P, Args (0));
      begin
         if Name = "sqrt" then
            return Replay.Outcome_Of (Sqrt (X));
         end if;
         declare
            R : constant Bool_Result := Is_Square (X);
         begin
            if R.Kind /= Ok then
               return (True, R.Kind,
                       Ada.Strings.Unbounded.To_Unbounded_String (R.Name));
            end if;
            return (False, Replay.Fields (if R.Value then "1" else "0"));
         end;
      end;
   end Run_Roots;

   --  Given the fixture rows of src/roots.rs, when replayed, then every row
   --  passes (exact integers: no tolerance in f32 or f64).
   procedure Replay_All (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab   : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/fixtures/exact.tsv");
      Names : constant Vector := Replay.Fields ("sqrt;is_square;teichmuller");
      Rows  : constant array (0 .. 2) of Natural := [206, 206, 138];
   begin
      for K in 0 .. 2 loop
         declare
            R : constant Replay.Report :=
              Replay.Run (Tab, Names (K), Run_Roots'Access);
         begin
            Assert (R.Failures.Is_Empty,
                    Names (K)
                    & (if R.Failures.Is_Empty then "" else R.Failures (0)));
            Assert (R.Rows = Rows (K), "fixture row count");
         end;
      end loop;
   end Replay_All;

   --  Port of the doc examples of src/roots.rs.
   procedure Examples (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Root  : constant Arith.Result := Sqrt ((5, 0, 4, 3));
      Omega : constant Arith.Result := Teichmuller (5, 4, 3);
      Odd   : constant Bool_Result := Is_Square ((3, 1, 1, 4));
   begin
      Assert (Root.Kind = Ok and then Root.Value = (5, 0, 2, 3), "sqrt 4");
      Assert (Omega.Kind = Ok and then Omega.Value = (5, 0, 124, 3), "omega");
      Assert (Odd.Kind = Ok and then not Odd.Value, "odd valuation");
      Assert (Sqrt ((2, 0, 1, 2)).Kind = No_Value, "p = 2, r < 3");
      Assert (Teichmuller (4, 1, 1).Name = "p", "not prime");
      Assert (Teichmuller (5, 5, 1).Name = "a", "a >= p");
   end Examples;

   --  Port of the doc examples of the quadratic form functions.
   procedure Forms (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      A : constant Padic := (3, 0, 2, 1);
      B : constant Padic := (3, 1, 1, 1);
      H : constant Int_Result := Hilbert_Symbol (A, B);
      C : constant Int_Result := Square_Class ((7, 1, 3, 2));
      D : constant Int_Result := Form_Discriminant ([A]);
      I : constant Int_Result := Hasse_Invariant ([A]);
      S : constant Bool_Result := Is_Isotropic ([(3, 0, 1, 1)]);
      Z : constant Int_Result :=
        Form_Discriminant (Expansion.Padic_Array'(1 .. 0 => A));
   begin
      Assert (H.Kind = Ok and then H.Value = -1, "hilbert symbol");
      Assert (C.Kind = Ok and then C.Value = 21, "square class");
      Assert (D.Kind = Ok and then D.Value = 2, "discriminant");
      Assert (I.Kind = Ok and then I.Value = 1, "hasse invariant");
      Assert (S.Kind = Ok and then not S.Value, "isotropic");
      Assert (Z.Kind = Invalid_Input and then Z.Name = "diag", "empty form");
   end Forms;

   procedure Register (T : in out AUnit.Test_Cases.Test_Case'Class) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Replay_All'Access, "Roots fixture replay");
      Register_Routine (T, Examples'Access, "Roots examples");
      Register_Routine (T, Forms'Access, "Roots quadratic forms");
   end Register;
end Roots_Tests;
