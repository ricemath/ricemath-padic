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
   use type Interfaces.Integer_64;
   use type Interfaces.Unsigned_32;
   subtype I64 is Interfaces.Integer_64;
   subtype U64 is Interfaces.Unsigned_64;
   subtype Vector is Fixture_Reader.String_Vectors.Vector;
   function Parse (P : U64; Text : String) return Padic is
      At_Sign : constant Natural := Ada.Strings.Fixed.Index (Text, "@");
      Body_Text : constant String :=
        (if At_Sign = 0 then Text else Text (Text'First .. At_Sign - 1));
      Parts : constant Vector := Fixture_Reader.Split (Body_Text, ':');
   begin
      return
        (Prime     => (if At_Sign = 0 then P
                       else U64'Value (Text (At_Sign + 1 .. Text'Last))),
         Valuation => Interfaces.Integer_32'Value (Parts (0)),
         Unit      => U64'Value (Parts (1)),
         Precision => Interfaces.Unsigned_32'Value (Parts (2)));
   end Parse;

   function Trim (Text : String) return String
   is (Ada.Strings.Fixed.Trim (Text, Ada.Strings.Both));

   function Show (X : Padic) return String
   is (Trim (X.Valuation'Image) & ":" & Trim (X.Unit'Image) & ":"
       & Trim (X.Precision'Image));

   function Outcome_Of (R : Result) return Replay.Outcome is
      Fields : Vector;
   begin
      if R.Kind /= Ok then
         return
           (Failed      => True,
            Error_Value => R.Kind,
            Error_Name  => Ada.Strings.Unbounded.To_Unbounded_String (R.Name));
      end if;
      Fields.Append (Show (R.Value));
      return (Failed => False, Fields => Fields);
   end Outcome_Of;

   function Value_Of (R : Result) return Padic is
   begin
      Assert (R.Kind = Ok, "expected a value: " & Error_Text (Error_Of (R)));
      return R.Value;
   end Value_Of;

   function Run_Op (Op : String; P : U64; Args : Vector) return Replay.Outcome is
      A : constant Padic := Parse (P, Args (0));
      B : constant Padic :=
        (if Natural (Args.Length) > 1 and then Op /= "pow" then Parse (P, Args (1)) else A);
      Fields : Vector;
   begin
      if Op = "neg" then
         Fields.Append (Show (Neg (A)));
         return (Failed => False, Fields => Fields);
      end if;
      return Outcome_Of
        (if Op = "add" then Add (A, B) elsif Op = "sub" then Sub (A, B)
         elsif Op = "mul" then Mul (A, B) elsif Op = "div" then Div (A, B)
         elsif Op = "pow" then Pow (A, I64'Value (Args (1)))
         else Inverse (A));
   end Run_Op;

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

   --  Independent small-fraction construction for the Rust identity grid.
   --  Search the inverse residue instead of using the arithmetic package.
   function Fraction (P : U64; N, D : Integer; R : Positive) return Padic is
      Num : Integer := N;
      Den : Integer := D;
      V   : Interfaces.Integer_32 := 0;
      M   : constant Integer := Integer (P)**R;
   begin
      if Num = 0 then
         return (P, Interfaces.Integer_32 (R), 0, 0);
      end if;
      while Num mod Integer (P) = 0 loop
         Num := Num / Integer (P);
         V := V + 1;
      end loop;
      while Den mod Integer (P) = 0 loop
         Den := Den / Integer (P);
         V := V - 1;
      end loop;
      for U in 1 .. M - 1 loop
         if (U * Den - Num) mod M = 0 then
            return (P, V, U64 (U), Interfaces.Unsigned_32 (R));
         end if;
      end loop;
      raise Program_Error with "small fraction has no unit";
   end Fraction;

   --  Port of field_identities, including zero and unequal precisions.
   procedure Test_Field_Identities
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Primes : constant array (1 .. 3) of U64 := [2, 3, 5];
   begin
      for P of Primes loop
         for N in -10 .. 9 loop
            declare
               A : constant Padic := Fraction (P, N, 6, 7);
               Z : constant Padic := Value_Of (Add (A, Neg (A)));
            begin
               Assert (Z.Unit = 0 and then Z.Valuation = A.Valuation
                       + Interfaces.Integer_32 (A.Precision), "cancellation precision");
               for K in 1 .. 4 loop
                  declare
                     B : constant Padic := Fraction (P, K, 10, 5);
                     Want : constant Padic :=
                       (if A.Unit = 0 then A else Fraction (P, N, 6, 5));
                  begin
                     Assert (Value_Of (Add (A, B)) = Value_Of (Add (A => B, B => A)),
                             "addition commutes");
                     Assert (Value_Of (Mul (Value_Of (Div (A, B)), B)) = Want,
                             "quotient round trip keeps common precision");
                  end;
               end loop;
               if A.Unit /= 0 then
                  Assert (Value_Of (Inverse (Value_Of (Inverse (A)))) = A,
                          "inverse of inverse");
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
   begin
      Assert (R.Kind = No_Value, "valuation bound");
      Assert (Error_Text (Error_Of (R))
              = "no value: the valuation is outside +-MAX_VALUATION", "text");
      for Op in 1 .. 4 loop
         declare
            E : constant Result :=
              (case Op is when 1 => Add (A, B), when 2 => Sub (A, B),
               when 3 => Mul (A, B), when others => Div (A, B));
         begin
            Assert (E.Kind = Invalid_Input and then E.Name = "b",
                    "prime mismatch names b");
         end;
      end loop;
      --  Given a mismatched prime, check it before inspecting B's fields.
      declare
         E : constant Result := Sub (A, (1, 0, 1, 1));
      begin
         Assert (E.Kind = Invalid_Input and then E.Name = "b",
                 "sub checks primes before negating b");
      end;
   end Test_Bounds;

   --  Port of extreme_powers_and_precision.
   procedure Test_Extreme (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      One  : constant Padic := (2, 0, 1, 62);
      X    : constant Padic := (3, -2, 2, 4);
      Zero : constant Padic := (3, -1, 0, 0);
   begin
      Assert (Value_Of (Pow (One, I64'First)) = One, "min exponent");
      Assert (Value_Of (Pow (One, 1_000_000_000_000)) = One, "large exponent");
      Assert (Value_Of (Add (X, Zero)) = Padic'(3, -2, 2, 1), "add zero");
      Assert (Value_Of (Add (X, Neg (X))) = Padic'(3, 2, 0, 0), "cancel");
      Assert (Pow (Zero, 0).Kind = No_Value, "zero^0");
      Assert (Pow (X, I64'First).Kind = No_Value, "bound of min exponent");
   end Test_Extreme;

   overriding
   procedure Register_Tests (T : in out Case_Type) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Arith_Replay'Access, "Arith fixture replay");
      Register_Routine (T, Test_Field_Identities'Access, "Arith field identities");
      Register_Routine (T, Test_Bounds'Access, "Arith bounds and primes");
      Register_Routine (T, Test_Extreme'Access, "Arith extreme powers");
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
