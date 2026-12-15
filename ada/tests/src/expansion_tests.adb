with AUnit.Assertions; use AUnit.Assertions;
with Ada.Strings.Unbounded;
with Fixture_Reader;
with Interfaces;
with Replay; use Replay;
with Ricemath_Padic; use Ricemath_Padic;
with Ricemath_Padic.Arith; use Ricemath_Padic.Arith;
with Ricemath_Padic.Convert;
with Ricemath_Padic.Expansion;

package body Expansion_Tests is
   subtype U64 is Interfaces.Unsigned_64;
   subtype Vector is Fixture_Reader.String_Vectors.Vector;
   use type Interfaces.Unsigned_64;
   use type Interfaces.Integer_32;
   use type Interfaces.Unsigned_32;
   use Ricemath_Padic.Convert;
   use Ricemath_Padic.Expansion;
   subtype Integer_128 is Ricemath_Padic.Convert.Integer_128;
   function Run_Expansion (Name : String; P : U64; Args : Vector) return Replay.Outcome is
      use Ada.Strings.Unbounded;
   begin
      if Name = "from_integer" then
         return Outcome_Of (From_Integer (P, Ricemath_Padic.Convert.Integer_128'Value (Args (0)), Interfaces.Unsigned_32'Value (Args (1))));
      elsif Name = "from_rational" then
         return Outcome_Of (From_Rational (P, Ricemath_Padic.Convert.Integer_128'Value (Args (0)), Ricemath_Padic.Convert.Integer_128'Value (Args (1)), Interfaces.Unsigned_32'Value (Args (2))));
      elsif Name = "from_digits" then
         declare
            D : Digit_Array (1 .. Natural (Args.Length) - 1);
         begin
            for K in D'Range loop
               D (K) := U64'Value (Args (K)); end loop;
            return Outcome_Of (From_Digits (P, Interfaces.Integer_32'Value (Args (0)), D)); end;
      elsif Name = "digits" then
         declare
            D : Digit_Array (1 .. Natural'Value (Args (1))); R : Count_Result; F : Vector;
         begin
            Digits_Of (Parse (P, Args (0)), D, R);
            if R.Kind /= Ok then
               return (True, R.Kind, To_Unbounded_String (R.Name)); end if;
            for K in 1 .. R.Count loop
               F.Append (Trim (D (K)'Image)); end loop;
            return (False, F); end;
      elsif Name = "to_rational" then
         declare
            R : constant Rational_Result := To_Rational (Parse (P, Args (0)));
         begin
            if R.Kind /= Ok then
               return (True, R.Kind, To_Unbounded_String (R.Name)); end if;
            return (False, Replay.Fields (Trim (R.Num'Image) & ";" & Trim (R.Den'Image))); end;
      else
         declare
            N : constant Natural := Natural'Value (Args (0)); A : Padic_Array (1 .. N);
            B : Padic_Array (1 .. Natural'Value (Args (N + 1))); F : Vector;
         begin
            for K in A'Range loop
               A (K) := Parse (P, Args (K)); end loop;
            declare
               R : Count_Result;
            begin
               if Name = "mahler_coefficients" then
                  Mahler_Coefficients (A, B, R);
               else
                  Mahler_Values (A, B, R); end if;
               if R.Kind /= Ok then
                  return (True, R.Kind, To_Unbounded_String (R.Name)); end if;
               for K in 1 .. R.Count loop
                  F.Append (Show (B (K))); end loop;
               return (False, F); end; end; end if;
   end Run_Expansion;
   function Mahler_Table return Fixture_Reader.Table is
      Tab : Fixture_Reader.Table := Fixture_Reader.Read ("tests/data/mahler.tsv");
   begin
      Tab.Columns := Replay.Fields ("function;case;p;args;error;o;x");
      for Row of Tab.Rows loop
         declare
            Args : constant String := Trim (Replay.Fields (Row (4)).Length'Image)
              & (if Row (4) = "-" then "" else ";" & Row (4)) & ";" & Row (3);
         begin
            Row.Replace_Element (3, Args);
            Row.Delete (4);
            Row.Append ("-");
         end;
      end loop;
      return Tab;
   end Mahler_Table;
   --  Given every fixture, when replayed in both modes, then exact values and errors agree.
   procedure Replay_All (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab : constant Fixture_Reader.Table := Fixture_Reader.Read ("tests/fixtures/exact.tsv");
      Mahler : constant Fixture_Reader.Table := Mahler_Table; Names : constant Vector := Replay.Fields
        ("from_integer;from_rational;digits;from_digits;to_rational;mahler_coefficients;mahler_values");
      Rows : constant array (0 .. 4) of Natural := [286, 281, 121, 107, 128];
      Errors : constant array (0 .. 4) of Natural := [38, 35, 51, 27, 22];
   begin
      --  Float and Long_Float share these exact integer operations.
      --  Neither mode rounds a result or uses a tolerance.
      for Mode in 1 .. 2 loop
         for K in 0 .. 6 loop
            declare
               R : constant Replay.Report := Replay.Run ((if K < 5 then Tab else Mahler), Names (K), Run_Expansion'Access);
            begin
               Assert (R.Failures.Is_Empty, Names (K) & Mode'Image &
                       (if R.Failures.Is_Empty then "" else R.Failures (0)));
               if K < 5 then
                  Assert (R.Rows = Rows (K), "fixture counts");
                  Assert (R.Error_Rows = Errors (K), "error fixture counts");
                  if K = 1 then
                     Assert (R.X_Rows = 246, "independent conversion route");
                  end if;
               else
                  Assert (R.Rows >= 100, "Mahler fixture coverage");
               end if;
            end;
         end loop;
      end loop;
   end Replay_All;
   function Gcd (A, B : Integer_128) return Integer_128 is
      X : Integer_128 := abs A; Y : Integer_128 := B; Z : Integer_128;
   begin
      while Y /= 0 loop
         Z := X rem Y; X := Y; Y := Z; end loop;
      return X;
   end Gcd;
   procedure Fractions is
      Primes : constant array (1 .. 3) of U64 := [3, 7, 101];
   begin
      for P of Primes loop
         for A in Integer_128 range -50 .. 50 loop
            for B in Integer_128 range 1 .. 50 loop
               if Gcd (A, B) = 1 and then B rem Integer_128 (P) /= 0 then
                  declare
                     X : constant Padic := Value_Of (From_Rational
                       (P, A, B, (if P = 101 then 4 else 10)));
                     R : constant Rational_Result := To_Rational (X);
                  begin
                     Assert (R.Kind = Ok and then R.Num = A and then R.Den = B, "reduced fraction roundtrip");
                     if X.Unit /= 0 then
                        Assert (Value_Of (From_Rational (P, R.Num, R.Den, X.Precision)) = X,
                                "reconstruction roundtrip"); end if; end; end if; end loop;
         end loop; end loop;
   end Fractions;
   procedure Relations is
      Primes : constant array (1 .. 5) of U64 := [2, 3, 5, 7, 101];
      Dens : constant array (1 .. 5) of Integer_128 := [1, 3, -4, 9, 10];
   begin
      for P of Primes loop
         for N in Integer_128 range -40 .. 39 loop
            for D of Dens loop
               declare
                  X : constant Padic := Value_Of (From_Rational (P, N, D, 6));
                  A : Integer_128 := N; B : Integer_128 := D; V : Interfaces.Integer_32 := 0;
               begin
                  if N = 0 then
                     Assert (X.Unit = 0 and then X.Valuation = 6, "zero precision");
                  else
                     while A rem Integer_128 (P) = 0 loop A := A / Integer_128 (P); V := V + 1; end loop;
                     while B rem Integer_128 (P) = 0 loop B := B / Integer_128 (P); V := V - 1; end loop;
                     Assert (X.Valuation = V and then
                             (A - B * Integer_128 (X.Unit)) rem Integer_128 (P)**6 = 0, "defining relation");
                  end if;
               end;
            end loop;
         end loop;
      end loop;
   end Relations;
   procedure Mahler_Identities is
      Primes : constant array (1 .. 5) of U64 := [2, 3, 5, 7, 101];
      Sizes : constant array (1 .. 6) of Positive := [1, 2, 5, 17, 40, 64];
   begin
      for P of Primes loop
         for N of Sizes loop
            declare
               A, B, C : Padic_Array (3 .. N + 2); R : Count_Result;
            begin
               for J in 0 .. N - 1 loop
                  A (J + 3) := Value_Of (From_Integer
                    (P, Integer_128 (7 * J * J + J - 11), 8));
               end loop;
               Mahler_Coefficients (A, B, R); Assert (R.Kind = Ok, "coefficients");
               if N > 3 then
                  for K in 6 .. B'Last loop Assert (B (K).Unit = 0, "degree bound"); end loop;
               end if;
               Mahler_Values (B, C, R); Assert (R.Kind = Ok, "values");
               for J in A'Range loop
                  Assert (Ricemath_Padic.Arith.Sub (A (J), C (J)).Value.Unit = 0, "Mahler roundtrip");
               end loop;
            end;
         end loop;
      end loop;
   end Mahler_Identities;
   procedure Basis_And_Linearity is
      A, B, C, AA, BB, CC : Padic_Array (0 .. 15); R : Count_Result; V : Integer_128;
      Primes : constant array (1 .. 2) of U64 := [2, 7];
   begin
      for P of Primes loop
      for M in 0 .. 11 loop
         for J in A'Range loop
            V := 1;
            for I in 0 .. M - 1 loop V := V * Integer_128 (J - I) / Integer_128 (I + 1); end loop;
            A (J) := Value_Of (From_Integer (P, V, 9));
         end loop;
         Mahler_Coefficients (A, AA, R); Assert (R.Kind = Ok, "binomial transform");
         for K in AA'Range loop
            Assert ((AA (K).Unit /= 0) = (K = M), "binomial basis");
            Assert (K /= M or else (AA (K).Valuation = 0 and then AA (K).Unit = 1), "basis unit");
         end loop;
      end loop;
      end loop;
      for J in A'Range loop
         A (J) := Value_Of (From_Integer (5, Integer_128 (J * J) - 3, 9));
         B (J) := Value_Of (From_Integer (5, Integer_128 (5 * J + 2), 9));
         C (J) := Value_Of (Ricemath_Padic.Arith.Add (A (J), B (J)));
      end loop;
      Mahler_Coefficients (A, AA, R); Mahler_Coefficients (B, BB, R);
      Mahler_Coefficients (C, CC, R);
      for K in AA'Range loop
         Assert (Value_Of (Ricemath_Padic.Arith.Add (AA (K), BB (K))) = CC (K), "linearity");
      end loop;
   end Basis_And_Linearity;
   --  Given small fractions and digits, when converted back, then identities hold.
   procedure Test_Expansion_Identities (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Primes : constant array (1 .. 4) of U64 := [2, 3, 7, 101];
   begin
      Fractions; Relations; Mahler_Identities; Basis_And_Linearity;
      declare
         D : Digit_Array (Natural'Last .. Natural'Last); R : Count_Result;
      begin
         Digits_Of ((2, 0, 1, 1), D, R);
         Assert (R.Kind = Ok and then D (Natural'Last) = 1, "last index buffer");
      end;
      for P of Primes loop
         for N in 1 .. 30 loop
            declare
               X : constant Padic := Value_Of (From_Integer (P, Integer_128 (N), 6));
               D : Digit_Array (3 .. 64) := [others => U64'Last]; R : Count_Result;
            begin
               Digits_Of (X, D, R);
               Assert (R.Kind = Ok and then R.Count = 6, "digit count");
               Assert (Value_Of (From_Digits (P, X.Valuation, D (3 .. 8))) = X, "digits roundtrip");
               Assert (D (9) = U64'Last, "tail unchanged");
            end;
         end loop;
      end loop;
      Assert (From_Rational (4, 1, 0, 0).Name = "p", "prime first");
      Assert (From_Rational (5, 1, 0, 0).Name = "den", "den first");
      Assert (To_Rational ((2, 130, 1, 10)).Kind = No_Value, "overflow");
   end Test_Expansion_Identities;
   --  Given signed boundary inputs, when converted, then signs and errors agree.
   procedure Test_Conversion_Bounds
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      X : constant Padic := Value_Of (From_Integer (2, Integer_128'First, 62));
      R : constant Rational_Result := To_Rational (X);
      Positive : constant Rational_Result := To_Rational ((2, 126, 3, 10));
      Negative : constant Rational_Result := To_Rational
        (Value_Of (From_Integer (2, -3 * 2**125, 10)));
   begin
      Assert (X.Valuation = 127, "minimum i128 valuation");
      Assert (X.Unit = 2**62 - 1, "minimum i128 sign");
      Assert (R.Kind = No_Value and then R.Reason = "prime power does not fit i128",
              "factor is checked before scaling");
      Assert (Positive.Kind = No_Value and then
              Positive.Reason = "numerator does not fit i128", "positive scaling overflow");
      Assert (Negative.Kind = Ok and then Negative.Num = -3 * 2**125 and then
              Negative.Den = 1, "negative scaling fits i128");
      Assert (From_Integer (5, 2, 3).Value.Unit = 2, "positive unit");
      Assert (From_Integer (5, -2, 3).Value.Unit = 123, "negative unit");
   end Test_Conversion_Bounds;
   --  Given integers below the modulus, when converted, then p^v*u=n.
   procedure Test_Integer_Relations
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Primes : constant array (1 .. 5) of U64 := [2, 3, 5, 7, 101];
      Prec : Interfaces.Unsigned_32;
      M : U64;
   begin
      for P of Primes loop
         Prec := 0;
         M := 1;
         while P <= Max_Modulus / M loop
            M := M * P;
            Prec := Prec + 1;
         end loop;
         Prec := Interfaces.Unsigned_32'Min (20, Prec);
         for N in Integer_128 range 1 .. 199 loop
            declare
               X : constant Padic := Value_Of (From_Integer (P, N, Prec));
            begin
               Assert (Integer_128 (P)**Natural (X.Valuation) *
                       Integer_128 (X.Unit) = N, "integer defining relation");
            end;
         end loop;
      end loop;
   end Test_Integer_Relations;
   --  Given invalid digit inputs, when checked, then the first error wins.
   procedure Test_Digit_Bounds
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      D : Digit_Array (9 .. 12) := [others => U64'Last];
      Empty : constant Digit_Array (1 .. 0) := [];
      Status : Count_Result;
      X : constant Padic := Value_Of (From_Integer (5, 7, 3));
   begin
      Assert (From_Digits (4, Max_Valuation + 1, Empty).Name = "p", "prime first");
      Assert (From_Digits (5, Max_Valuation + 1, Empty).Name = "val", "valuation next");
      Assert (From_Digits (5, 0, Empty).Name = "digits", "empty digits");
      Assert (From_Digits (5, 0, [5]).Name = "digits", "digit bound");
      Assert (From_Digits (2, Max_Valuation, [0, 1]).Kind = No_Value,
              "normalization bound");
      Assert (From_Digits (2, 0, [1 .. 63 => 1]).Name = "digits", "modulus bound");
      Digits_Of (X, D (9 .. 10), Status);
      Assert (Status.Kind = Invalid_Input and then Status.Name = "out" and then
              Status.Reason = "must hold all known digits", "short output");
      Assert ((for all V of D => V = U64'Last), "short output unchanged");
      Digits_Of ((5, 4, 0, 0), D, Status);
      Assert (Status.Kind = Ok and then Status.Count = 0, "zero has no digits");
      Assert ((for all V of D => V = U64'Last), "zero output unchanged");
      declare
         R : constant Rational_Result := To_Rational ((3, 4, 0, 0));
      begin
         Assert (R.Kind = Ok and then R.Num = 0 and then R.Den = 1, "zero fraction");
      end;
   end Test_Digit_Bounds;
   --  Given a polynomial of degree d, when differenced, then a_k=0 for k>d.
   procedure Test_Degree_Bounds
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Primes : constant array (1 .. 3) of U64 := [3, 5, 101];
      Coefficients : constant array (1 .. 4, 0 .. 5) of Integer_128 :=
        [[4, 0, 0, 0, 0, 0], [1, -2, 0, 0, 0, 0],
         [3, 0, 5, 0, 0, 0], [-1, 2, 3, 4, 5, -6]];
      Degrees : constant array (1 .. 4) of Natural := [0, 1, 2, 5];
      Values, Coeffs : Padic_Array (0 .. 19);
      V : Integer_128;
      Status : Count_Result;
   begin
      for P of Primes loop
         for Polynomial in Degrees'Range loop
            for J in Values'Range loop
               V := 0;
               for K in reverse 0 .. Degrees (Polynomial) loop
                  V := V * Integer_128 (J) + Coefficients (Polynomial, K);
               end loop;
               Values (J) := Value_Of (From_Integer (P, V, 9));
            end loop;
            Mahler_Coefficients (Values, Coeffs, Status);
            Assert (Status.Kind = Ok and then Status.Count = Values'Length,
                    "polynomial transform");
            for K in Degrees (Polynomial) + 1 .. Coeffs'Last loop
               Assert (Coeffs (K).Unit = 0, "higher differences vanish");
            end loop;
         end loop;
      end loop;
   end Test_Degree_Bounds;
   procedure Register (T : in out AUnit.Test_Cases.Test_Case'Class) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Degree_Bounds'Access, "Mahler polynomial degree bounds");
      Register_Routine (T, Test_Integer_Relations'Access, "Integer defining relations");
      Register_Routine (T, Test_Digit_Bounds'Access, "Digit bounds and output buffers");
      Register_Routine (T, Test_Conversion_Bounds'Access, "Conversion signed bounds");
      Register_Routine (T, Replay_All'Access, "Conversion expansion replay");
      Register_Routine (T, Test_Expansion_Identities'Access, "Conversion expansion identities");
   end Register;
end Expansion_Tests;
