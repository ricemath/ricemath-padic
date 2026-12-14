with Ada.Containers.Indefinite_Vectors;

--  Reader for the .tsv files of tests/fixtures/ (as go/internal/fixture).
--  A bad file raises Fixture_Error with a text that names file and line.

package Fixture_Reader is

   Fixture_Error : exception;

   package String_Vectors is new
     Ada.Containers.Indefinite_Vectors (Natural, String);

   package Row_Vectors is new
     Ada.Containers.Indefinite_Vectors
       (Natural, String_Vectors.Vector, String_Vectors."=");

   type Table is record
      Columns : String_Vectors.Vector;
      Rows    : Row_Vectors.Vector;
   end record;

   function Split (Line : String; Sep : Character := Character'Val (9))
     return String_Vectors.Vector;
   --  The fields of a line, split at Sep. An empty field stays.

   function Read (Path : String) return Table;
   --  Reads a file. Comment lines (#) are skipped.

   function Parse (Text : String; Name : String) return Table;
   --  Reads the text of a file. Name is used in the error text.

   function Col (T : Table; Name : String) return Integer;
   --  The index of a column, or -1.

   type Number_Kind is (Absent, Not_A_Number, Pos_Infinity, Neg_Infinity, Finite);

   type Number is record
      Kind  : Number_Kind := Absent;
      Value : Long_Float := 0.0;
   end record;

   function Number_Field (Field : String) return Number;
   --  "-" is absent. Accepts nan, inf, +inf, -inf. Else Fixture_Error.

end Fixture_Reader;
