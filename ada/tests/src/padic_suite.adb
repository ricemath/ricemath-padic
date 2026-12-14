with AUnit.Assertions;
with AUnit.Test_Cases;
with Ada.Strings.Fixed;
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
            if Line'Length = 0 or else Line (Line'First) /= '#' then
               Count := Count + 1;
            end if;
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
      HT   : constant Character := Character'Val (9);
      LF   : constant Character := Character'Val (10);
      Text : constant String :=
        "# c" & LF & "a" & HT & "b" & LF & "1" & HT & "2" & LF & "3" & LF;
      Good : constant Fixture_Reader.Table :=
        Fixture_Reader.Parse ("a" & HT & "b" & LF & HT & "x", "t");
   begin
      Assert (Natural (Good.Rows.Length) = 1, "one row");
      Assert (Good.Rows (0) (0) = "", "empty field stays");
      declare
         Ignored : constant Fixture_Reader.Table :=
           Fixture_Reader.Parse (Text, "t.tsv");
      begin
         Assert (False, "bad row accepted" & Ignored.Rows.Length'Image);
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
         Assert (Number_Field ("").Kind = Absent, "empty field accepted");
      exception
         when Fixture_Error =>
            Caught := True;
      end;
      Assert (Caught, "empty field is an error");
   end Test_Numbers;

   function Echo
     (P : Interfaces.Unsigned_64; Args : Fixture_Reader.String_Vectors.Vector)
      return Replay.Outcome
   is
      pragma Unreferenced (P);
   begin
      if Args.Is_Empty then
         return
           (Failed      => True,
            Error_Value => Ricemath_Padic.No_Value,
            Error_Name  => Ada.Strings.Unbounded.Null_Unbounded_String);
      end if;
      return (Failed => False, Fields => Args);
   end Echo;

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      HT   : constant Character := Character'Val (9);
      LF   : constant Character := Character'Val (10);
      Head : constant String :=
        "function" & HT & "case" & HT & "p" & HT & "args" & HT & "error"
        & HT & "o" & HT & "x" & LF;
      Good : constant Fixture_Reader.Table :=
        Fixture_Reader.Parse
          (Head & "f" & HT & "a" & HT & "3" & HT & "1;2" & HT & "-" & HT
           & "1;2" & HT & "1;2" & LF
           & "f" & HT & "b" & HT & "3" & HT & "-" & HT & "NoValue" & HT
           & "-" & HT & "-" & LF,
           "g");
      Bad  : constant Fixture_Reader.Table :=
        Fixture_Reader.Parse
          (Head & "f" & HT & "a" & HT & "3" & HT & "1;2" & HT & "-" & HT
           & "1;3" & HT & "-" & LF
           & "f" & HT & "b" & HT & "3" & HT & "-" & HT & "InvalidInput:p"
           & HT & "-" & HT & "-" & LF,
           "b");
      R1   : constant Replay.Report := Replay.Run (Good, "f", Echo'Access);
      R2   : constant Replay.Report := Replay.Run (Bad, "f", Echo'Access);
      R3   : constant Replay.Report := Replay.Run (Good, "h", Echo'Access);
   begin
      Assert (R1.Rows = 2 and R1.Error_Rows = 1 and R1.X_Rows = 1, "counts");
      Assert (R1.Failures.Is_Empty, "good rows pass");
      Assert (Natural (R2.Failures.Length) = 2, "wrong results are found");
      Assert (Natural (R3.Failures.Length) = 1, "no rows is a failure");
   end Test_Replay;

   overriding
   procedure Register_Tests (T : in out Case_Type) is
      use AUnit.Test_Cases.Registration;
   begin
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
