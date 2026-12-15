with Ricemath_Padic.Convert;
with Ricemath_Padic.Expansion;
with AUnit.Assertions;
with AUnit.Test_Cases;
with Ada.Strings.Fixed;
with Ricemath_Padic.Arith;
with Ada.Exceptions;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with Fixture_Reader;
with Replay;
with Interfaces;
with Ricemath_Padic;
with Ricemath_Padic.Generic_Real;

package body Padic_Suite is

   use AUnit.Assertions;
   use type Interfaces.Unsigned_64;
   use type Interfaces.Integer_32;

   package Float_Ops is new Ricemath_Padic.Generic_Real (Float);
   package Long_Float_Ops is new Ricemath_Padic.Generic_Real (Long_Float);

   type Case_Type is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Case_Type) return AUnit.Message_String
   is (AUnit.Format ("Ricemath_Padic"));

   overriding
   procedure Register_Tests (T : in out Case_Type);

   --  The first line of Cargo.toml that starts with `version = "`.
   function Cargo_Version return String is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line   : constant String := Ada.Text_IO.Get_Line (File);
            Prefix : constant String := "version = """;
         begin
            if Line'Length > Prefix'Length
              and then Line (Line'First .. Line'First + Prefix'Length - 1)
                       = Prefix
            then
               Ada.Text_IO.Close (File);
               return
                 Ada.Strings.Fixed.Trim
                   (Line (Line'First + Prefix'Length .. Line'Last - 1),
                    Ada.Strings.Both);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return "";
   end Cargo_Version;

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Ricemath_Padic.Version = Cargo_Version, "Version differs from Cargo.toml");
   end Test_Version;

   procedure Test_Error_Text (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Invalid : constant Ricemath_Padic.Error :=
        Ricemath_Padic.Invalid ("p", "must be a prime");
      No_Val  : constant Ricemath_Padic.Error :=
        Ricemath_Padic.No_Value_Error ("valuation of zero");
   begin
      Assert
        (Ricemath_Padic.Error_Text (Invalid) = "invalid input p: must be a prime",
         "Invalid_Input text");
      Assert
        (Ricemath_Padic.Error_Text (No_Val) = "no value: valuation of zero",
         "No_Value text");
      Assert (Ricemath_Padic.Error_Text (Ricemath_Padic.Ok_Value) = "", "Ok text");
   end Test_Error_Text;

   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      pragma Warnings (Off, "condition is always True");
      --  Reason: the test compares two constants on purpose.
   begin
      Assert (Ricemath_Padic.Max_Modulus = 4_611_686_018_427_387_904, "Max_Modulus");
      Assert (Ricemath_Padic.Max_Valuation = 1_073_741_824, "Max_Valuation");
   end Test_Constants;

   procedure Test_Real (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      C64 : constant Long_Float := 0.1;
   begin
      Assert (Long_Float_Ops.From_C64 (C64) = C64, "Long_Float constant");
      Assert (Float_Ops.From_C64 (C64) = Float (C64), "Float constant");
      Assert (Float_Ops.Digits_Of_Real = Float'Digits, "Float digits");
      Assert (Long_Float_Ops.Digits_Of_Real = Long_Float'Digits, "Long_Float digits");
   end Test_Real;

   Fixture_Path : constant String := "tests/fixtures/exact.tsv";
   HT : constant Character := Character'Val (9);
   LF : constant Character := Character'Val (10);

   --  Counts the lines that are not comments, with no use of the reader.
   function Plain_Line_Count return Natural is
      File  : Ada.Text_IO.File_Type;
      Count : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Fixture_Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            Count := Count + Boolean'Pos (Line = "" or else Line (1) /= '#');
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return Count;
   end Plain_Line_Count;

   procedure Test_Row_Count (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab : constant Fixture_Reader.Table := Fixture_Reader.Read (Fixture_Path);
   begin
      --  The Go reader gives the data lines: all plain lines but the header.
      Assert (Natural (Tab.Rows.Length) = Plain_Line_Count - 1, "row count");
      Assert (Fixture_Reader.Col (Tab, "function") = 0, "column function");
      Assert (Fixture_Reader.Col (Tab, "nope") = -1, "absent column");
   end Test_Row_Count;

   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      declare
         Bad : constant Fixture_Reader.Table :=
           Fixture_Reader.Parse
             ("# c" & LF & "a" & HT & "b" & LF & "1" & HT & "2" & LF & "3" & LF,
              "t.tsv");
      begin
         Assert (False, "bad row accepted" & Bad.Rows.Length'Image);
      end;
   exception
      when E : Fixture_Reader.Fixture_Error =>
         Assert
           (Ada.Exceptions.Exception_Message (E)
            = "fixture t.tsv line 4: got 1 fields, want 2",
            "error text: " & Ada.Exceptions.Exception_Message (E));
   end Test_Bad_Row;

   procedure Test_Numbers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Fixture_Reader;
      Caught : Boolean := False;
   begin
      Assert (Number_Field ("-").Kind = Absent, "absent");
      Assert (Number_Field ("NaN").Kind = Not_A_Number, "nan");
      Assert (Number_Field ("inf").Kind = Pos_Infinity, "inf");
      Assert (Number_Field ("-Inf").Kind = Neg_Infinity, "-inf");
      Assert (Number_Field ("2.5").Value = 2.5, "finite");
      begin
         Caught := Number_Field ("").Kind = Absent;
      exception
         when Fixture_Error =>
            Caught := True;
      end;
      Assert (Caught, "empty field is an error");
   end Test_Numbers;

   function Echo
     (Name : String; P : Interfaces.Unsigned_64; Args : Fixture_Reader.String_Vectors.Vector)
      return Replay.Outcome
   is
      pragma Unreferenced (Name, P);
   begin
      if Args.Is_Empty then
         return (Failed => True, Error_Value => Ricemath_Padic.No_Value,
                 Error_Name => Ada.Strings.Unbounded.Null_Unbounded_String);
      end if;
      return (Failed => False, Fields => Args);
   end Echo;

   --  A table of two rows of function f: a value row and an error row.
   function Two_Rows (O, X, Err : String) return Fixture_Reader.Table
   is (Fixture_Reader.Parse
         ("function" & HT & "case" & HT & "p" & HT & "args" & HT & "error"
          & HT & "o" & HT & "x" & LF
          & "f" & HT & "a" & HT & "3" & HT & "1;2" & HT & "-" & HT & O & HT
          & X & LF
          & "f" & HT & "b" & HT & "3" & HT & "-" & HT & Err & HT & "-" & HT
          & "-" & LF,
          "g"));

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Good : constant Fixture_Reader.Table := Two_Rows ("1;2", "1;2", "NoValue");
      Bad  : constant Fixture_Reader.Table :=
        Two_Rows ("1;3", "-", "InvalidInput:p");
      R1   : constant Replay.Report := Replay.Run (Good, "f", Echo'Access);
      R2   : constant Replay.Report := Replay.Run (Bad, "f", Echo'Access);
      R3   : constant Replay.Report := Replay.Run (Good, "h", Echo'Access);
   begin
      Assert (R1.Rows = 2 and R1.Error_Rows = 1 and R1.X_Rows = 1, "counts");
      Assert (R1.Failures.Is_Empty, "good rows pass");
      Assert (Natural (R2.Failures.Length) = 2, "wrong results are found");
      Assert (Natural (R3.Failures.Length) = 1, "no rows is a failure");
   end Test_Replay;

   use Ricemath_Padic;
   use Ricemath_Padic.Arith;
   subtype I64 is Interfaces.Integer_64;
   subtype U64 is Interfaces.Unsigned_64;
   subtype Vector is Fixture_Reader.String_Vectors.Vector;
   function Parse (P : U64; Text : String) return Padic is
      Parts : constant Vector := Fixture_Reader.Split (Text, '@');
      V : constant Vector := Fixture_Reader.Split (Parts (0), ':');
   begin
      return (Prime => (if Natural (Parts.Length) = 1 then P else U64'Value (Parts (1))),
              Valuation => Interfaces.Integer_32'Value (V (0)),
              Unit => U64'Value (V (1)),
              Precision => Interfaces.Unsigned_32'Value (V (2)));
   end Parse;
   function Trim (Text : String) return String
   is (Ada.Strings.Fixed.Trim (Text, Ada.Strings.Both));
   function Show (X : Padic) return String
   is (Trim (X.Valuation'Image) & ":" & Trim (X.Unit'Image) & ":"
       & Trim (X.Precision'Image));
   function Outcome_Of (R : Result) return Replay.Outcome
   is (if R.Kind /= Ok
       then (True, R.Kind, Ada.Strings.Unbounded.To_Unbounded_String (R.Name))
       else (False, Replay.Fields (Show (R.Value))));
   function Value_Of (R : Result) return Padic is
   begin
      Assert (R.Kind = Ok, "expected a value: " & R.Reason);
      return R.Value;
   end Value_Of;
   function Run_Op (Op : String; P : U64; Args : Vector) return Replay.Outcome is
      A : constant Padic := Parse (P, Args (0));
      B : constant Padic :=
        (if Natural (Args.Length) > 1 and then Op /= "pow" then Parse (P, Args (1)) else A);
   begin
      return Outcome_Of
        (if Op = "neg" then (Ok, 0, 0, Neg (A), "", "")
         elsif Op = "add" then Add (A, B) elsif Op = "sub" then Sub (A, B)
         elsif Op = "mul" then Mul (A, B) elsif Op = "div" then Div (A, B)
         elsif Op = "pow" then Pow (A, I64'Value (Args (1)))
         else Inverse (A));
   end Run_Op;
   use Ricemath_Padic.Convert;
   use Ricemath_Padic.Expansion;
   subtype Result is Ricemath_Padic.Arith.Result;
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
      use Ada.Strings.Unbounded;
      Tab : constant Fixture_Reader.Table := Fixture_Reader.Read ("tests/data/mahler.tsv");
      Text : Unbounded_String := To_Unbounded_String
        ("function" & ASCII.HT & "case" & ASCII.HT & "p" & ASCII.HT & "args"
         & ASCII.HT & "error" & ASCII.HT & "o" & ASCII.HT & "x" & ASCII.LF);
   begin
      for Row of Tab.Rows loop
         declare
            A : constant Vector := Replay.Fields (Row (4)); Args : constant String := Trim (A.Length'Image)
              & (if A.Is_Empty then "" else ";" & Row (4)) & ";" & Row (3);
         begin
            Append (Text, Row (0) & ASCII.HT & Row (1) & ASCII.HT & Row (2)
                    & ASCII.HT & Args & ASCII.HT & Row (5) & ASCII.HT & Row (6)
                    & ASCII.HT & "-" & ASCII.LF); end; end loop;
      return Fixture_Reader.Parse (To_String (Text), "mahler replay");
   end Mahler_Table;
   --  Given every fixture, when replayed in both modes, then exact values and errors agree.
   procedure Replay_All (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab : constant Fixture_Reader.Table := Fixture_Reader.Read ("tests/fixtures/exact.tsv");
      Mahler : constant Fixture_Reader.Table := Mahler_Table; Names : constant Vector := Replay.Fields
        ("from_integer;from_rational;digits;from_digits;to_rational;mahler_coefficients;mahler_values");
      Rows : constant array (0 .. 6) of Natural := [286, 281, 121, 107, 128, 0, 0];
   begin
      for Mode in 1 .. 2 loop
         for K in 0 .. 6 loop
            declare
               R : constant Replay.Report := Replay.Run ((if K < 5 then Tab else Mahler), Names (K), Run_Expansion'Access);
            begin
               Assert (R.Failures.Is_Empty, Names (K) & Mode'Image &
                       (if R.Failures.Is_Empty then "" else R.Failures (0)));
               Assert (Rows (K) = 0 or else R.Rows = Rows (K), "fixture counts"); end; end loop;
      end loop;
   end Replay_All;
   --  Given all arithmetic fixtures, replay each result and error kind/name.
   procedure Test_Arith_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab : constant Fixture_Reader.Table := Fixture_Reader.Read (Fixture_Path);
      Names : constant Vector := Replay.Fields ("add;sub;neg;mul;div;inverse;pow");
      Rows : constant array (0 .. 6) of Natural := [140, 140, 112, 140, 140, 112, 672];
      Errors : constant array (0 .. 6) of Natural := [1, 1, 0, 3, 16, 16, 264];
   begin
      for K in 0 .. 6 loop
         declare
            R : constant Replay.Report := Replay.Run (Tab, Names (K), Run_Op'Access);
         begin
            Assert (R.Failures.Is_Empty,
                    Names (K) & (if R.Failures.Is_Empty then "" else R.Failures (0)));
            Assert (R.Rows = Rows (K) and then R.Error_Rows = Errors (K), "row counts");
         end;
      end loop;
   end Test_Arith_Replay;
   --  Port of field_identities on exact residues, including zero and unequal r.
   procedure Test_Field_Identities (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Primes : constant array (1 .. 3) of U64 := [2, 3, 5];
   begin
      for P of Primes loop
         for N in 0 .. 19 loop
            declare
               A : constant Padic :=
                 (if N = 0 then (P, 7, 0, 0) else (P, -1, 1 + P * U64 (N), 7));
               Z : constant Padic := Value_Of (Add (A, Neg (A)));
               Want : constant Padic :=
                 (if N = 0 then A else (P, -1, (1 + P * U64 (N)) mod P**5, 5));
            begin
               Assert (Z.Unit = 0 and then Z.Valuation = A.Valuation
                       + Interfaces.Integer_32 (A.Precision), "cancel precision");
               for K in 1 .. 4 loop
                  declare
                     B : constant Padic := (P, 1, 1 + P * U64 (K), 5);
                  begin
                     Assert (Value_Of (Add (A, B)) = Value_Of (Add (A => B, B => A)), "commute");
                     Assert (Value_Of (Mul (Value_Of (Div (A, B)), B)) = Want,
                             "quotient precision");
                  end;
               end loop;
               if N /= 0 then
                  Assert (Value_Of (Inverse (Value_Of (Inverse (A)))) = A, "inverse");
                  for M in -3 .. 3 loop
                     for K in -3 .. 3 loop
                        Assert (Value_Of (Mul (Value_Of (Pow (A, I64 (M))),
                                              Value_Of (Pow (A, I64 (K)))))
                                = Value_Of (Pow (A, I64 (M + K))), "power law");
                     end loop;
                  end loop;
               end if;
            end;
         end loop;
      end loop;
   end Test_Field_Identities;
   --  Port of bounds_and_prime_checks.
   procedure Test_Bounds (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      A : constant Padic := (3, 2**30 - 1, 1, 2);
      B : constant Padic := (5, 0, 0, 0);
      R : constant Result := Mul (A, A);
      One : constant Padic := (2, 0, 1, 62);
      X : constant Padic := (3, -2, 2, 4);
      Zero : constant Padic := (3, -1, 0, 0);
      procedure Prime_Error (E : Result) is
      begin
         Assert (E.Kind = Invalid_Input and then E.Name = "b", "prime check order");
      end Prime_Error;
   begin
      Assert (R.Kind = No_Value, "valuation bound");
      Assert (R.Reason = "the valuation is outside +-MAX_VALUATION", "error text");
      Prime_Error (Add (A, B));
      Prime_Error (Sub (A, B));
      Prime_Error (Mul (A, B));
      Prime_Error (Div (A, B));
      Prime_Error (Sub (A, (1, 0, 1, 1)));
      Assert (Value_Of (Pow (One, I64'First)) = One, "min exponent");
      Assert (Value_Of (Pow (One, 1_000_000_000_000)) = One, "large exponent");
      Assert (Value_Of (Add (X, Zero)) = Padic'(3, -2, 2, 1), "add zero");
      Assert (Value_Of (Add (X, Neg (X))) = Padic'(3, 2, 0, 0), "cancel");
      Assert (Pow (Zero, 0).Kind = No_Value, "zero^0");
      Assert (Pow (X, I64'First).Kind = No_Value, "bound of min exponent");
   end Test_Bounds;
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
   begin
      for M in 0 .. 11 loop
         for J in A'Range loop
            V := 1;
            for I in 0 .. M - 1 loop V := V * Integer_128 (J - I) / Integer_128 (I + 1); end loop;
            A (J) := Value_Of (From_Integer (7, V, 9));
         end loop;
         Mahler_Coefficients (A, AA, R); Assert (R.Kind = Ok, "binomial transform");
         for K in AA'Range loop
            Assert ((AA (K).Unit /= 0) = (K = M), "binomial basis");
            Assert (K /= M or else (AA (K).Valuation = 0 and then AA (K).Unit = 1), "basis unit");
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
   overriding
   procedure Register_Tests (T : in out Case_Type) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Replay_All'Access, "Conversion expansion replay");
      Register_Routine (T, Test_Expansion_Identities'Access, "Conversion expansion identities");
      Register_Routine (T, Test_Arith_Replay'Access, "Arith fixture replay");
      Register_Routine (T, Test_Field_Identities'Access, "Arith field identities");
      Register_Routine (T, Test_Bounds'Access, "Arith bounds and primes");
      Register_Routine (T, Test_Row_Count'Access, "Fixture row count equals the line count");
      Register_Routine (T, Test_Bad_Row'Access, "A bad row names its line");
      Register_Routine (T, Test_Numbers'Access, "Number fields");
      Register_Routine (T, Test_Replay'Access, "Replay rules");
      Register_Routine (T, Test_Version'Access, "Version equals Cargo.toml");
      Register_Routine (T, Test_Error_Text'Access, "Error texts equal the Rust text");
      Register_Routine (T, Test_Constants'Access, "Public constants equal the Rust values");
      Register_Routine (T, Test_Real'Access, "Float and Long_Float instances");
   end Register_Tests;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
      Test     : constant AUnit.Test_Cases.Test_Case_Access :=
        new Case_Type;
   begin
      Result.Add_Test (Test);
      return Result;
   end Suite;

end Padic_Suite;
