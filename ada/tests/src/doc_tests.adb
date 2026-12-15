with AUnit.Assertions; use AUnit.Assertions;
with Ada.Characters.Latin_1;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;
with Padic_Example;

package body Doc_Tests is
   LF : constant Character := Ada.Characters.Latin_1.LF;

   Page : constant String := "docs/ada.md";

   --  The whole text of a file, with a line feed after each line.
   function Read (Path : String) return Unbounded_String is
      File   : Ada.Text_IO.File_Type;
      Result : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Result, Ada.Text_IO.Get_Line (File) & LF);
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read;

   --  The lines after the first line that starts with Marker, up to the
   --  next line that starts with the three backticks.
   function Block (Text, Marker : String) return String is
      Pos    : Natural := Ada.Strings.Fixed.Index (Text, Marker);
      Result : Unbounded_String;
      Skip   : Boolean := True;
   begin
      Assert (Pos > 0, "docs/ada.md has no line " & Marker);
      Pos := Pos + Marker'Length;
      Pos := Ada.Strings.Fixed.Index (Text (Pos .. Text'Last), "" & LF) + 1;
      Pos := Ada.Strings.Fixed.Index (Text (Pos .. Text'Last), "" & LF) + 1;
      while Pos <= Text'Last loop
         declare
            Stop : constant Natural :=
              Ada.Strings.Fixed.Index (Text (Pos .. Text'Last), "" & LF);
            Line : constant String := Text (Pos .. Stop - 1);
         begin
            exit when Line'Length >= 3 and then Line (Line'First .. Line'First + 2) = "```";
            Append (Result, Line & LF);
            Pos := Stop + 1;
         end;
      end loop;
      Skip := False;
      Assert (not Skip, "unreachable");
      return To_String (Result);
   end Block;

   --  The number of the first line that differs, or 0 when the texts are equal.
   function First_Difference (A, B : String) return Natural is
      Line : Natural := 1;
   begin
      for I in 1 .. Natural'Min (A'Length, B'Length) loop
         if A (A'First + I - 1) /= B (B'First + I - 1) then
            return Line;
         elsif A (A'First + I - 1) = LF then
            Line := Line + 1;
         end if;
      end loop;
      return (if A'Length = B'Length then 0 else Line);
   end First_Difference;

   procedure Example_Equals_Page (T : in out AUnit.Test_Cases.Test_Case'Class) is
      Text   : constant String := To_String (Read (Page));
      Code   : constant String :=
        Block (Text, "<!-- code of ada/examples/padic_example.adb -->");
      Want   : constant String :=
        Block (Text, "<!-- expected output of ada/examples/padic_example.adb -->");
      Output : Unbounded_String;
      Line   : Natural;
   begin
      Padic_Example.Run (Output);
      Line := First_Difference (Code, To_String (Read ("ada/examples/padic_example.adb")));
      Assert (Line = 0, "docs/ada.md code differs from the example at line" & Line'Image);
      Line := First_Difference (Want, To_String (Output));
      Assert (Line = 0, "docs/ada.md output differs at line" & Line'Image);
   end Example_Equals_Page;

   procedure Changed_Line_Is_Named (T : in out AUnit.Test_Cases.Test_Case'Class) is
   begin
      Assert (First_Difference ("a" & LF & "b" & LF, "a" & LF & "c" & LF) = 2, "line 2");
      Assert (First_Difference ("a" & LF, "a" & LF) = 0, "equal");
      Assert (First_Difference ("a" & LF, "a" & LF & "b" & LF) = 2, "longer");
   end Changed_Line_Is_Named;

   --  Every public Ada function and procedure has a heading in the page.
   procedure Page_Names_Every_Function (T : in out AUnit.Test_Cases.Test_Case'Class) is
      Text  : constant String := To_String (Read (Page));
      Names : constant array (Positive range <>) of access constant String :=
        [new String'("Add"), new String'("Sub"), new String'("Neg"),
         new String'("Mul"), new String'("Div"), new String'("Inverse"),
         new String'("Pow"), new String'("From_Integer"),
         new String'("From_Rational"), new String'("Digits_Of"),
         new String'("From_Digits"), new String'("To_Rational"),
         new String'("Mahler_Coefficients"), new String'("Mahler_Values"),
         new String'("Roots_Mod_P"), new String'("Hensel_Lift"),
         new String'("Simple_Roots"), new String'("Sqrt"),
         new String'("Is_Square"), new String'("Teichmuller"),
         new String'("Hilbert_Symbol"), new String'("Square_Class"),
         new String'("Form_Discriminant"), new String'("Hasse_Invariant"),
         new String'("Is_Isotropic"), new String'("Valuation"),
         new String'("Rational_Valuation"), new String'("Factorial_Valuation"),
         new String'("Binomial_Valuation"), new String'("Padic_Abs")];
   begin
      for N of Names loop
         Assert
           (Ada.Strings.Fixed.Index (Text, LF & "### " & N.all & LF) > 0,
            "docs/ada.md has no section " & N.all);
      end loop;
   end Page_Names_Every_Function;

   procedure Register (T : in out AUnit.Test_Cases.Test_Case'Class) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Example_Equals_Page'Access, "Doc example equals docs/ada.md");
      Register_Routine (T, Changed_Line_Is_Named'Access, "Doc check names the changed line");
      Register_Routine (T, Page_Names_Every_Function'Access, "Doc page names every function");
   end Register;
end Doc_Tests;
