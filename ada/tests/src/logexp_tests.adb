with AUnit.Assertions; use AUnit.Assertions;
with Ada.Strings.Unbounded;
with Fixture_Reader;
with Interfaces;
with Replay;
with Ricemath_Padic; use Ricemath_Padic;
with Ricemath_Padic.Logexp; use Ricemath_Padic.Logexp;

package body Logexp_Tests is
   subtype U64 is Interfaces.Unsigned_64;
   subtype Vector is Fixture_Reader.String_Vectors.Vector;
   use type Interfaces.Unsigned_64;
   use type Interfaces.Integer_32;

   function Failed (K : Status_Kind; Name : String) return Replay.Outcome
   is (True, K, Ada.Strings.Unbounded.To_Unbounded_String (Name));

   function Run_Log (Name : String; P : U64; Args : Vector)
     return Replay.Outcome is
      pragma Unreferenced (Name);
   begin
      return Replay.Outcome_Of (Log (Replay.Parse (P, Args (0))));
   end Run_Log;

   --  Row of the data files: function case p x arg error o.
   function Run_Row (Name : String; P : U64; Args : Vector)
     return Replay.Outcome is
      X : constant Padic := Replay.Parse (P, Args (0));
   begin
      if Name = "exp" then
         return Replay.Outcome_Of (Exp (X));
      elsif Name = "unit_power" then
         return Replay.Outcome_Of (Unit_Power (X, Replay.Parse (P, Args (1))));
      elsif Name = "principal_unit" then
         return Replay.Outcome_Of (Principal_Unit (X));
      elsif Name = "principal_root" then
         return Replay.Outcome_Of (Principal_Root (X, U64'Value (Args (1))));
      elsif Name = "nth_root" then
         return Replay.Outcome_Of (Nth_Root (X, U64'Value (Args (1))));
      elsif Name = "nth_root_count" then
         declare
            R : constant Count_Result :=
              Nth_Root_Count (P, U64'Value (Args (1)));
         begin
            return (if R.Kind /= Ok then Failed (R.Kind, R.Name)
                    else (False, Replay.Fields (Replay.Trim (R.Value'Image))));
         end;
      else
         declare
            R : constant Bool_Result := Is_Nth_Power (X, U64'Value (Args (1)));
         begin
            return (if R.Kind /= Ok then Failed (R.Kind, R.Name)
                    else (False, Replay.Fields (if R.Value then "1" else "0")));
         end;
      end if;
   end Run_Row;

   --  Given the rows of a data file, when replayed, then every row of the
   --  function gives the stored value or error (exact equality).
   procedure Replay_Data
     (Path, Name : String; Rows : Natural; Errors : Natural)
   is
      Tab : constant Fixture_Reader.Table := Fixture_Reader.Read (Path);
      Got : Natural := 0;
      Bad : Natural := 0;
      C_F : constant Natural := Natural (Fixture_Reader.Col (Tab, "function"));
      C_P : constant Natural := Natural (Fixture_Reader.Col (Tab, "p"));
      C_X : constant Natural := Natural (Fixture_Reader.Col (Tab, "x"));
      C_A : constant Natural :=
        Natural (Integer'Max (Fixture_Reader.Col (Tab, "arg"),
                              Fixture_Reader.Col (Tab, "n")));
      C_E : constant Natural := Natural (Fixture_Reader.Col (Tab, "error"));
      C_O : constant Natural := Natural (Fixture_Reader.Col (Tab, "o"));
   begin
      for R of Tab.Rows loop
         if R (C_F) = Name then
            declare
               Args : Vector;
            begin
               Args.Append (R (C_X));
               Args.Append (R (C_A));
               Got := Got + 1;
               declare
                  Out_C : constant Replay.Outcome :=
                    Run_Row (Name, U64'Value (R (C_P)), Args);
               begin
                  if R (C_E) /= "-" then
                     Bad := Bad + 1;
                     Assert (Out_C.Failed, Name & " row expected " & R (C_E));
                     Assert (R (C_E) = "NoValue"
                             or else R (C_E)
                                = "InvalidInput:"
                                  & Ada.Strings.Unbounded.To_String
                                      (Out_C.Error_Name),
                             Name & " error " & R (C_E));
                  else
                     Assert (not Out_C.Failed, Name & " row " & R (C_X));
                     Assert (Out_C.Fields.First_Element = R (C_O),
                             Name & " " & R (C_X) & " want " & R (C_O)
                             & " got " & Out_C.Fields.First_Element);
                  end if;
               end;
            end;
         end if;
      end loop;
      Assert (Got = Rows, Name & " row count" & Got'Image);
      Assert (Bad = Errors, Name & " error count" & Bad'Image);
   end Replay_Data;

   --  Given the fixture rows of log in exact.tsv, when replayed, then all
   --  pass.
   procedure Replay_Log (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/fixtures/exact.tsv");
      R   : constant Replay.Report := Replay.Run (Tab, "log", Run_Log'Access);
   begin
      Assert (R.Failures.Is_Empty,
              "log" & (if R.Failures.Is_Empty then "" else R.Failures (0)));
      Assert (R.Rows = 99, "log row count");
   end Replay_Log;

   function Run_Exp (Name : String; P : U64; Args : Vector)
     return Replay.Outcome is
      pragma Unreferenced (Name);
   begin
      return Replay.Outcome_Of (Exp (Replay.Parse (P, Args (0))));
   end Run_Exp;

   --  Given the fixture rows of exp in exact.tsv, when replayed, then all
   --  112 rows pass (values and NoValue errors, exact equality).
   procedure Replay_Exp (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/fixtures/exact.tsv");
      R   : constant Replay.Report := Replay.Run (Tab, "exp", Run_Exp'Access);
   begin
      Assert (R.Failures.Is_Empty,
              "exp" & (if R.Failures.Is_Empty then "" else R.Failures (0)));
      Assert (R.Rows = 112, "exp row count");
   end Replay_Exp;

   --  Given the rows of unit_power.tsv and nth_root.tsv, when replayed, then
   --  the five functions match the stored values and errors.
   procedure Replay_Power (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Up : constant String := "tests/data/unit_power.tsv";
      Nr : constant String := "tests/data/nth_root.tsv";
   begin
      Replay_Data (Up, "unit_power", 245, 49);
      Replay_Data (Up, "principal_unit", 35, 7);
      Replay_Data (Up, "principal_root", 161, 65);
      Replay_Data (Nr, "nth_root", 43, 14);
      Replay_Data (Nr, "nth_root_count", 10, 1);
      Replay_Data (Nr, "is_nth_power", 10, 2);
   end Replay_Power;

   --  Given invalid inputs, when each function runs, then it returns the
   --  error of the Rust function (kind and argument name).
   procedure Invalid_Inputs (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      One : constant Padic := (5, 0, 1, 4);
      Z   : constant Padic := (5, 0, 0, 0);
   begin
      Assert (Log (Z).Kind = No_Value, "log of zero");
      Assert (Nth_Root_Count (4, 3).Name = "p", "p not prime");
      Assert (Nth_Root_Count (5, 5).Name = "n", "p divides n");
      Assert (Nth_Root_Count (5, 0).Name = "n", "n zero");
      Assert (Nth_Root_Count (5, 4).Value = 4, "gcd");
      Assert (Is_Nth_Power (Z, 2).Kind = No_Value, "zero");
      Assert (Principal_Root (One, 5).Name = "n", "n divisible by p");
      Assert (Principal_Root ((5, 0, 2, 4), 2).Kind = No_Value, "not principal");
      Assert (Unit_Power ((5, 0, 6, 4), (3, 0, 1, 2)).Name = "a", "prime");
      Assert (Unit_Power ((5, 0, 6, 4), Padic'(5, -1, 1, 2)).Kind = No_Value,
              "a not integral");
      Assert (Principal_Unit (Z).Kind = No_Value, "principal unit of zero");
   end Invalid_Inputs;

   procedure Register (T : in out AUnit.Test_Cases.Test_Case'Class) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Replay_Log'Access, "Log fixture replay");
      Register_Routine (T, Replay_Exp'Access, "Exp fixture replay");
      Register_Routine (T, Replay_Power'Access,
                        "Unit power and n-th root data replay");
      Register_Routine (T, Invalid_Inputs'Access,
                        "Logexp invalid inputs");
   end Register;
end Logexp_Tests;
