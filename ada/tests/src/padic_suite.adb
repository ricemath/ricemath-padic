with AUnit.Assertions;
with AUnit.Test_Cases;
with Ada.Strings.Fixed;
with Ada.Text_IO;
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

   overriding
   procedure Register_Tests (T : in out Case_Type) is
      use AUnit.Test_Cases.Registration;
   begin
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
