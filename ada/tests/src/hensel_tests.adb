with AUnit.Assertions; use AUnit.Assertions;
with Ada.Strings.Unbounded;
with Fixture_Reader;
with Interfaces;
with Replay; use Replay;
with Ricemath_Padic; use Ricemath_Padic;
with Ricemath_Padic.Arith; use Ricemath_Padic.Arith;
with Ricemath_Padic.Expansion;
with Ricemath_Padic.Hensel; use Ricemath_Padic.Hensel;

package body Hensel_Tests is
   subtype U64 is Interfaces.Unsigned_64;
   subtype I64 is Interfaces.Integer_64;
   subtype Vector is Fixture_Reader.String_Vectors.Vector;
   use type Interfaces.Unsigned_64;
   use type Interfaces.Integer_64;
   use type Interfaces.Unsigned_32;
   use type Interfaces.Integer_32;

   function Poly (Args : Vector; From : Natural) return Coefficient_Array is
      C : Coefficient_Array (1 .. Natural (Args.Length) - From);
   begin
      for K in C'Range loop
         C (K) := I64'Value (Args (From + K - 1));
      end loop;
      return C;
   end Poly;

   function Failed (S : Expansion.Count_Result) return Replay.Outcome
   is (True, S.Kind, Ada.Strings.Unbounded.To_Unbounded_String (S.Name));

   function Run_Hensel (Name : String; P : U64; Args : Vector)
     return Replay.Outcome is
      S : Expansion.Count_Result;
      F : Vector;
   begin
      if Name = "hensel_lift" then
         declare
            R : constant Arith.Result :=
              Hensel_Lift (P, Poly (Args, 2), U64'Value (Args (0)),
                           Interfaces.Unsigned_32'Value (Args (1)));
         begin
            return Outcome_Of (R);
         end;
      elsif Name = "roots_mod_p" then
         declare
            O : Root_Array (1 .. Natural'Value (Args (0)));
         begin
            Roots_Mod_P (P, Poly (Args, 1), O, S);
            if S.Kind /= Ok then
               return Failed (S);
            end if;
            for K in 1 .. S.Count loop
               F.Append (Trim (O (K)'Image));
            end loop;
            return (False, F);
         end;
      else
         declare
            O : Expansion.Padic_Array (1 .. Natural'Value (Args (1)));
         begin
            Simple_Roots (P, Poly (Args, 2),
                          Interfaces.Unsigned_32'Value (Args (0)), O, S);
            if S.Kind /= Ok then
               return Failed (S);
            end if;
            for K in 1 .. S.Count loop
               F.Append (Show (O (K)));
            end loop;
            return (False, F);
         end;
      end if;
   end Run_Hensel;

   --  Given the fixture rows of src/hensel.rs, when replayed in both modes,
   --  then every row passes (exact integers: no tolerance in f32 or f64).
   procedure Replay_All (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab   : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/fixtures/exact.tsv");
      Names : constant Vector :=
        Replay.Fields ("roots_mod_p;hensel_lift;simple_roots");
      Rows   : constant array (0 .. 2) of Natural := [91, 444, 223];
      Errors : constant array (0 .. 2) of Natural := [20, 269, 13];
   begin
      for Mode in 1 .. 2 loop
         for K in 0 .. 2 loop
            declare
               R : constant Replay.Report :=
                 Replay.Run (Tab, Names (K), Run_Hensel'Access);
            begin
               Assert (R.Failures.Is_Empty,
                       Names (K) & Mode'Image
                       & (if R.Failures.Is_Empty then "" else R.Failures (0)));
               Assert (R.Rows = Rows (K), "fixture row count");
               Assert (R.Error_Rows = Errors (K), "fixture error count");
            end;
         end loop;
      end loop;
   end Replay_All;

   function Representative (X : Padic) return Long_Long_Integer is
      V : Long_Long_Integer := Long_Long_Integer (X.Unit);
   begin
      for K in 1 .. X.Valuation loop
         V := V * Long_Long_Integer (X.Prime);
      end loop;
      return V;
   end Representative;

   function Power (P : U64; N : Natural) return Long_Long_Integer is
      V : Long_Long_Integer := 1;
   begin
      for K in 1 .. N loop
         V := V * Long_Long_Integer (P);
      end loop;
      return V;
   end Power;

   --  Port of polynomial_roots_and_precision: each lift is a root mod p^6
   --  with precision 6, and lifts of precision 3 and 8 agree mod p^3.
   procedure Roots_And_Precision (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      type Case_Row is record
         P : U64;
         C : Coefficient_Array (0 .. 3);
         N : Natural;
      end record;
      Cases : constant array (1 .. 5) of Case_Row :=
        [(7, [-2, 0, 1, 0], 3), (17, [-2, 0, 1, 0], 3),
         (5, [1, 0, 1, 0], 3), (13, [1, 0, 1, 0], 3),
         (5, [-1, -1, 0, 1], 4)];
   begin
      for Row of Cases loop
         declare
            Poly_C : constant Coefficient_Array :=
              Row.C (0 .. Row.N - 1);
            Out_A  : Expansion.Padic_Array (0 .. 2);
            S      : Expansion.Count_Result;
            M      : constant Long_Long_Integer := Power (Row.P, 6);
         begin
            Simple_Roots (Row.P, Poly_C, 6, Out_A, S);
            Assert (S.Kind = Ok and then S.Count > 0, "has roots");
            for K in 0 .. S.Count - 1 loop
               declare
                  X : constant Padic := Out_A (K);
                  Rep : constant Long_Long_Integer := Representative (X);
                  V : Long_Long_Integer := 0;
                  A : constant U64 := U64 (Rep mod Long_Long_Integer (Row.P));
                  Lo : constant Arith.Result := Hensel_Lift (Row.P, Poly_C, A, 3);
                  Hi : constant Arith.Result := Hensel_Lift (Row.P, Poly_C, A, 8);
               begin
                  for J in reverse Poly_C'Range loop
                     V := ((V * Rep + Long_Long_Integer (Poly_C (J))) mod M + M) mod M;
                  end loop;
                  Assert (V = 0, "root modulo p^6");
                  Assert (Natural (X.Precision) + Natural (X.Valuation) = 6,
                          "absolute precision 6");
                  Assert (Lo.Kind = Ok and then Hi.Kind = Ok, "lifts");
                  Assert (Representative (Lo.Value)
                          = Representative (Hi.Value) mod Power (Row.P, 3),
                          "lifts agree");
               end;
            end loop;
         end;
      end loop;
   end Roots_And_Precision;

   --  Roots_In_Zp: the Rust doc example (x^2-17 at p=2 has two roots in Z_2),
   --  x^2-2 at p=7 (two roots, 3 and 4 mod 7), and the rejections of p, out.
   procedure Roots_In_Zp_Cases (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Out_A : Expansion.Padic_Array (0 .. 1);
      Out_B : Expansion.Padic_Array (0 .. 0);
      S     : Expansion.Count_Result;
   begin
      Roots_In_Zp (2, [-17, 0, 1], 8, Out_A, S);
      Assert (S.Kind = Ok and then S.Count = 2, "x^2-17 at p=2: two roots");
      Roots_In_Zp (7, [-2, 0, 1], 3, Out_A, S);
      Assert (S.Kind = Ok and then S.Count = 2, "x^2-2 at p=7: two roots");
      Roots_In_Zp (4, [-1, 0, 1], 3, Out_A, S);
      Assert (S.Kind = Invalid_Input, "p not prime: Invalid_Input");
      Roots_In_Zp (7, [-2, 0, 1], 3, Out_B, S);
      Assert (S.Kind = Invalid_Input, "out too short: Invalid_Input");
   end Roots_In_Zp_Cases;

   --  Port of unity_and_rejections.
   procedure Unity_And_Rejections (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Out_A : Expansion.Padic_Array (0 .. 5);
      One   : Root_Array (0 .. 0);
      S     : Expansion.Count_Result;
   begin
      Simple_Roots (7, [-1, 0, 0, 0, 0, 0, 1], 5, Out_A, S);
      Assert (S.Kind = Ok and then S.Count = 6, "sixth roots of unity");
      Assert (Hensel_Lift (7, [1, -2, 1], 1, 5).Kind = No_Value, "double root");
      Roots_Mod_P (1_048_583, [-1, 1], One, S);
      Assert (S.Kind = Invalid_Input and then S.Name = "p", "p above 2^20");
      Roots_Mod_P (7, [-1, 1, 1], One, S);
      Assert (S.Kind = Invalid_Input and then S.Name = "out", "short out");
      Roots_Mod_P (7, [7, 14], One, S);
      Assert (S.Kind = No_Value, "all zero");
   end Unity_And_Rejections;

   --  Given the rows of tests/data/general_hensel.tsv, when each is lifted,
   --  then the residue, the absolute precision or the error name equals the
   --  stored value, and one invalid input names its argument.
   procedure General_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab  : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/data/general_hensel.tsv");
      Rows : Natural := 0;
   begin
      for Row of Tab.Rows loop
         declare
            C : constant Coefficient_Array := Poly (Replay.Fields (Row (3)), 0);
            R : constant Arith.Result :=
              Hensel_Lift_General
                (U64'Value (Row (2)), C, U64'Value (Row (4)),
                 Interfaces.Unsigned_32'Value (Row (5)),
                 Interfaces.Unsigned_32'Value (Row (6)));
            Line : constant String := Row (1) & " " & Row (3);
         begin
            Rows := Rows + 1;
            if Row (7) = "-" then
               Assert (R.Kind = Ok, "value expected, case " & Line);
               Assert
                 (Long_Long_Integer'Value (Row (8)) = Representative (R.Value),
                  "residue, case " & Line);
               Assert
                 (Long_Long_Integer (R.Value.Valuation)
                  + Long_Long_Integer (R.Value.Precision)
                  = Long_Long_Integer'Value (Row (6)),
                  "precision, case " & Line);
            elsif Row (7) = "NoValue" then
               Assert (R.Kind = No_Value, "no value expected, case " & Line);
            else
               Assert (R.Kind = Invalid_Input
                       and then "InvalidInput:" & R.Name = Row (7),
                       "error name, case " & Line);
            end if;
         end;
      end loop;
      Assert (Rows >= 250, "row count" & Rows'Image);
      Assert (Hensel_Lift_General (4, [1, 1], 0, 1, 1).Name = "p", "p");
      Assert (Hensel_Lift_General (3, [1, 1], 3, 1, 1).Name = "a0", "a0");
      Assert (Hensel_Lift_General (3, [1, 1], 0, 1, 0).Name = "prec", "prec");
   end General_Replay;

   procedure Register (T : in out AUnit.Test_Cases.Test_Case'Class) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Replay_All'Access, "Hensel fixture replay");
      Register_Routine (T, General_Replay'Access, "Hensel general data replay");
      Register_Routine (T, Roots_And_Precision'Access, "Hensel roots and precision");
      Register_Routine (T, Roots_In_Zp_Cases'Access, "Hensel roots in Z_p");
      Register_Routine (T, Unity_And_Rejections'Access, "Hensel rejections");
   end Register;
end Hensel_Tests;
