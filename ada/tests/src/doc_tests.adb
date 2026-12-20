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
      pragma Unreferenced (T);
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
      pragma Unreferenced (T);
   begin
      Assert (First_Difference ("a" & LF & "b" & LF, "a" & LF & "c" & LF) = 2, "line 2");
      Assert (First_Difference ("a" & LF, "a" & LF) = 0, "equal");
      Assert (First_Difference ("a" & LF, "a" & LF & "b" & LF) = 2, "longer");
   end Changed_Line_Is_Named;

   --  Every public Ada function and procedure has a heading in the page.
   procedure Page_Names_Every_Function (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Text  : constant String := To_String (Read (Page));
      Names : constant array (Positive range <>) of Unbounded_String :=
        [To_Unbounded_String ("Add"),
         To_Unbounded_String ("Sub"),
         To_Unbounded_String ("Neg"),
         To_Unbounded_String ("Mul"),
         To_Unbounded_String ("Div"),
         To_Unbounded_String ("Inverse"),
         To_Unbounded_String ("Pow"),
         To_Unbounded_String ("From_Integer"),
         To_Unbounded_String ("From_Rational"),
         To_Unbounded_String ("Digits"),
         To_Unbounded_String ("From_Digits"),
         To_Unbounded_String ("To_Rational"),
         To_Unbounded_String ("Mahler_Coefficients"),
         To_Unbounded_String ("Mahler_Values"),
         To_Unbounded_String ("Roots_Mod_P"),
         To_Unbounded_String ("Hensel_Lift"),
         To_Unbounded_String ("Simple_Roots"),
         To_Unbounded_String ("Sqrt"),
         To_Unbounded_String ("Is_Square"),
         To_Unbounded_String ("Teichmuller"),
         To_Unbounded_String ("Hilbert_Symbol"),
         To_Unbounded_String ("Square_Class"),
         To_Unbounded_String ("Form_Discriminant"),
         To_Unbounded_String ("Hasse_Invariant"),
         To_Unbounded_String ("Is_Isotropic"),
         To_Unbounded_String ("Valuation"),
         To_Unbounded_String ("Rational_Valuation"),
         To_Unbounded_String ("Factorial_Valuation"),
         To_Unbounded_String ("Binomial_Valuation"),
         To_Unbounded_String ("Padic_Abs")];
   begin
      for N of Names loop
         Assert
           (Ada.Strings.Fixed.Index (Text, LF & "### " & To_String (N) & LF) > 0,
            "docs/ada.md has no section " & To_String (N));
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
