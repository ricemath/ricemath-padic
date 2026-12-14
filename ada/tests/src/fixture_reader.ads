with Ada.Containers.Indefinite_Vectors;

--  Reader for the tab-separated fixture files of tests/fixtures/.
--  It follows go/internal/fixture and tests/common/: lines that start with
--  '#' are skipped, the first other line holds the column names, and every
--  row has the same field count. A bad file raises Fixture_Error with a
--  text that names the file and the line.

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
   --  Reads a file. Raises Fixture_Error for a missing header, an empty
   --  header or a row with a wrong field count.

   function Parse (Text : String; Name : String) return Table;
   --  Reads the text of a file. Name is used in the error text.

   function Col (T : Table; Name : String) return Integer;
   --  The index of a column, or -1 if it is absent.

   type Number_Kind is (Absent, Not_A_Number, Pos_Infinity, Neg_Infinity, Finite);

   type Number is record
      Kind  : Number_Kind := Absent;
      Value : Long_Float := 0.0;
      --  Value is set only for Finite.
   end record;

   function Number_Field (Field : String) return Number;
   --  A numeric field. "-" is absent. Accepts nan, inf, +inf and -inf
   --  (any case). Raises Fixture_Error for other bad text.

end Fixture_Reader;
