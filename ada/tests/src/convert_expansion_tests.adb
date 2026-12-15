with AUnit.Assertions; use AUnit.Assertions;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Fixture_Reader;
with Replay;
with Interfaces;
with Ricemath_Padic.Convert;
with Ricemath_Padic.Expansion;
package body Convert_Expansion_Tests is
   use Ricemath_Padic;
   use Ricemath_Padic.Convert;
   use Ricemath_Padic.Expansion;
   use type Interfaces.Unsigned_64;
   use type Interfaces.Integer_32;
   subtype U64 is Interfaces.Unsigned_64;
   subtype U32 is Interfaces.Unsigned_32;
   subtype I32 is Interfaces.Integer_32;
   subtype Vector is Fixture_Reader.String_Vectors.Vector;
   function Trim (S : String) return String
   is (Ada.Strings.Fixed.Trim (S, Ada.Strings.Both));
   function Show (X : Padic) return String
   is (Trim (X.Valuation'Image) & ":" & Trim (X.Unit'Image) & ":"
       & Trim (X.Precision'Image));
   function Parse (P : U64; S : String) return Padic is
      Parts : constant Vector := Fixture_Reader.Split (S, '@');
      A : constant Vector := Fixture_Reader.Split (Parts (0), ':');
   begin
      return (Prime => (if Natural (Parts.Length) = 1 then P else U64'Value (Parts (1))),
              Valuation =>
              I32'Value (A (0)), Unit => U64'Value (A (1)), Precision => U32'Value (A (2)));
   end Parse;
   function Outcome_Of (R : Ricemath_Padic.Convert.Result) return Replay.Outcome
   is (if R.Kind = Ok then (False, Replay.Fields (Show (R.Value)))
       else (True, R.Kind, Ada.Strings.Unbounded.To_Unbounded_String (R.Name)));
   function Value (R : Ricemath_Padic.Convert.Result) return Padic is
   begin
      Assert (R.Kind = Ok, R.Reason);
      return R.Value;
   end Value;
   function Run (Name : String; P : U64; Args : Vector) return Replay.Outcome is
      use Ada.Strings.Unbounded;
   begin
      if Name = "from_integer" then
         return Outcome_Of (From_Integer (P, Ricemath_Padic.Convert.Integer_128'Value (Args (0)), U32'Value (Args (1))));
      elsif Name = "from_rational" then
         return Outcome_Of (From_Rational (P, Ricemath_Padic.Convert.Integer_128'Value (Args (0)),
                            Ricemath_Padic.Convert.Integer_128'Value (Args (1)), U32'Value (Args (2))));
      elsif Name = "from_digits" then
         declare
            D : Digit_Array (1 .. Natural (Args.Length) - 1);
         begin
            for K in D'Range loop
               D (K) := U64'Value (Args (K));
            end loop;
            return Outcome_Of (From_Digits (P, I32'Value (Args (0)), D));
         end;
      elsif Name = "digits" then
         declare
            D : Digit_Array (1 .. Natural'Value (Args (1)));
            R : Count_Result;
            F : Vector;
         begin
            Digits_Of (Parse (P, Args (0)), D, R);
            if R.Kind /= Ok then
               return (True, R.Kind, To_Unbounded_String (R.Name));
            end if;
            for K in 1 .. R.Count loop
               F.Append (Trim (D (K)'Image));
            end loop;
            return (False, F);
         end;
      elsif Name = "to_rational" then
         declare
            R : constant Rational_Result := To_Rational (Parse (P, Args (0)));
         begin
            if R.Kind /= Ok then
               return (True, R.Kind, To_Unbounded_String (R.Name));
            end if;
            return (False, Replay.Fields (Trim (R.Num'Image) & ";" & Trim (R.Den'Image)));
         end;
      else
         declare
            N : constant Natural := Natural'Value (Args (0));
            A : Padic_Array (1 .. N);
            B : Padic_Array (1 .. Natural'Value (Args (N + 1)));
            F : Vector;
         begin
            for K in A'Range loop
               A (K) := Parse (P, Args (K));
            end loop;
            declare
               R : Count_Result;
            begin
               if Name = "mahler_coefficients" then
                  Mahler_Coefficients (A, B, R);
               else
                  Mahler_Values (A, B, R);
               end if;
               if R.Kind /= Ok then
                  return (True, R.Kind, To_Unbounded_String (R.Name));
               end if;
               for K in 1 .. R.Count loop
                  F.Append (Show (B (K)));
               end loop;
               return (False, F);
            end;
         end;
      end if;
   end Run;
   function Mahler_Table return Fixture_Reader.Table is
      use Ada.Strings.Unbounded;
      Tab : constant Fixture_Reader.Table := Fixture_Reader.Read ("tests/data/mahler.tsv");
      Text : Unbounded_String := To_Unbounded_String
        ("function" & ASCII.HT & "case" & ASCII.HT & "p" & ASCII.HT & "args"
         & ASCII.HT & "error" & ASCII.HT & "o" & ASCII.HT & "x" & ASCII.LF);
   begin
      for Row of Tab.Rows loop
         declare
            A : constant Vector := Replay.Fields (Row (4));
            Args : constant String := Trim (A.Length'Image)
              & (if A.Is_Empty then "" else ";" & Row (4)) & ";" & Row (3);
         begin
            Append (Text, Row (0) & ASCII.HT & Row (1) & ASCII.HT & Row (2)
                    & ASCII.HT & Args & ASCII.HT & Row (5) & ASCII.HT & Row (6)
                    & ASCII.HT & "-" & ASCII.LF);
         end;
      end loop;
      return Fixture_Reader.Parse (To_String (Text), "mahler replay");
   end Mahler_Table;
   --  Given every fixture, when replayed in both modes, then exact values and errors agree.
   procedure Replay_All (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab : constant Fixture_Reader.Table := Fixture_Reader.Read ("tests/fixtures/exact.tsv");
      Mahler : constant Fixture_Reader.Table := Mahler_Table;
      Names : constant Vector := Replay.Fields
        ("from_integer;from_rational;digits;from_digits;to_rational;mahler_coefficients;mahler_values");
      Rows : constant array (0 .. 6) of Natural := [286, 281, 121, 107, 128, 0, 0];
   begin
      for Mode in 1 .. 2 loop
         for K in 0 .. 6 loop
            declare
               R : constant Replay.Report := Replay.Run ((if K < 5 then Tab else Mahler), Names (K), Run'Access);
            begin
               Assert (R.Failures.Is_Empty, Names (K) & Mode'Image &
                       (if R.Failures.Is_Empty then "" else R.Failures (0)));
               Assert (Rows (K) = 0 or else R.Rows = Rows (K), "fixture counts");
            end;
         end loop;
      end loop;
   end Replay_All;
   --  Given small fractions and digits, when converted back, then identities hold.
   procedure Identities (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Primes : constant array (1 .. 4) of U64 := [2, 3, 7, 101];
   begin
      for P of Primes loop
         for N in 1 .. 30 loop
            declare
               X : constant Padic := Value (From_Integer (P, Ricemath_Padic.Convert.Integer_128 (N), 6));
               D : Digit_Array (3 .. 64) := [others => U64'Last];
               R : Count_Result;
            begin
               Digits_Of (X, D, R);
               Assert (R.Kind = Ok and then R.Count = 6, "digit count");
               Assert (Value (From_Digits (P, X.Valuation, D (3 .. 8))) = X, "digits roundtrip");
               Assert (D (9) = U64'Last, "tail unchanged");
            end;
         end loop;
      end loop;
      Assert (From_Rational (4, 1, 0, 0).Name = "p", "prime first");
      Assert (From_Rational (5, 1, 0, 0).Name = "den", "den first");
      Assert (To_Rational ((2, 130, 1, 10)).Kind = No_Value, "overflow");
   end Identities;
end Convert_Expansion_Tests;
