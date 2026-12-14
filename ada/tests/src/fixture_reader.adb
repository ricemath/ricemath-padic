with Ada.Characters.Handling;
with Ada.Containers;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;

package body Fixture_Reader is

   HT : constant Character := Character'Val (9);

   use type Ada.Containers.Count_Type;

   function Split (Line : String; Sep : Character := HT)
     return String_Vectors.Vector is
      Result : String_Vectors.Vector;
      Start  : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = Sep then
            Result.Append (Line (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (Line (Start .. Line'Last));
      return Result;
   end Split;

   function Img (N : Natural) return String
   is (Ada.Strings.Fixed.Trim (Natural'Image (N), Ada.Strings.Both));

   function Parse (Text : String; Name : String) return Table is
      Result  : Table;
      Have    : Boolean := False;
      Start   : Positive := Text'First;
      Line_No : Natural := 0;

      procedure Take (Raw : String) is
         Line : constant String :=
           (if Raw'Length > 0 and then Raw (Raw'Last) = Character'Val (13)
            then Raw (Raw'First .. Raw'Last - 1)
            else Raw);
      begin
         Line_No := Line_No + 1;
         if Line'Length > 0 and then Line (Line'First) = '#' then
            return;
         end if;
         if not Have then
            if Line'Length = 0 then
               raise Fixture_Error
                 with "fixture " & Name & " line " & Img (Line_No)
                      & ": empty header";
            end if;
            Result.Columns := Split (Line);
            Have := True;
            return;
         end if;
         declare
            Fields : constant String_Vectors.Vector := Split (Line);
         begin
            if Fields.Length /= Result.Columns.Length then
               raise Fixture_Error
                 with "fixture " & Name & " line " & Img (Line_No) & ": got "
                      & Img (Natural (Fields.Length)) & " fields, want "
                      & Img (Natural (Result.Columns.Length));
            end if;
            Result.Rows.Append (Fields);
         end;
      end Take;
   begin
      for I in Text'Range loop
         if Text (I) = Character'Val (10) then
            Take (Text (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      if Start <= Text'Last then
         Take (Text (Start .. Text'Last));
      end if;
      if not Have then
         raise Fixture_Error with "fixture " & Name & ": missing header";
      end if;
      return Result;
   end Parse;

   function Read (Path : String) return Table is
      use Ada.Strings.Unbounded;
      File : Ada.Text_IO.File_Type;
      Text : Unbounded_String;
   begin
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      exception
         when Ada.Text_IO.Name_Error | Ada.Text_IO.Use_Error =>
            raise Fixture_Error with "read fixture: " & Path;
      end;
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Text, Ada.Text_IO.Get_Line (File));
         Append (Text, Character'Val (10));
      end loop;
      Ada.Text_IO.Close (File);
      return Parse (To_String (Text), Path);
   end Read;

   function Col (T : Table; Name : String) return Integer is
   begin
      for I in T.Columns.First_Index .. T.Columns.Last_Index loop
         if T.Columns (I) = Name then
            return I;
         end if;
      end loop;
      return -1;
   end Col;

   function Number_Field (Field : String) return Number is
      Lower : constant String := Ada.Characters.Handling.To_Lower (Field);
   begin
      if Field = "-" then
         return (Kind => Absent, Value => 0.0);
      elsif Lower = "nan" then
         return (Kind => Not_A_Number, Value => 0.0);
      elsif Lower in "inf" | "+inf" | "infinity" | "+infinity" then
         return (Kind => Pos_Infinity, Value => 0.0);
      elsif Lower in "-inf" | "-infinity" then
         return (Kind => Neg_Infinity, Value => 0.0);
      end if;
      begin
         if Field'Length = 0 then
            raise Constraint_Error;
         end if;
         return (Kind => Finite, Value => Long_Float'Value (Field));
      exception
         when Constraint_Error =>
            raise Fixture_Error with "fixture number: bad field """ & Field & """";
      end;
   end Number_Field;

end Fixture_Reader;
