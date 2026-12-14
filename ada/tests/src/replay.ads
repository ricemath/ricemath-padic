with Ada.Strings.Unbounded;
with Fixture_Reader;
with Interfaces;
with Ricemath_Padic;

--  The replay helper. It has the rules of tests/common/mod.rs: for each row
--  of one function, an error row checks the error kind and the input name,
--  and a value row checks that the result fields equal the fields of
--  column o (and of column x where it is not "-"). The check is equality of
--  text, because every result is exact.

package Replay is

   use Fixture_Reader;

   type Outcome (Failed : Boolean := False) is record
      case Failed is
         when False =>
            Fields : String_Vectors.Vector;
         when True =>
            Error_Value : Ricemath_Padic.Status_Kind := Ricemath_Padic.Invalid_Input;
            Error_Name  : Ada.Strings.Unbounded.Unbounded_String;
      end case;
   end record;

   type Function_Under_Test is access function
     (P : Interfaces.Unsigned_64; Args : String_Vectors.Vector) return Outcome;

   type Report is record
      Rows       : Natural := 0;
      Error_Rows : Natural := 0;
      X_Rows     : Natural := 0;
      Failures   : String_Vectors.Vector;
   end record;

   function Fields (Text : String) return String_Vectors.Vector;
   --  The fields of a ';' list. "-" is the empty list.

   function Run
     (T : Table; Name : String; F : Function_Under_Test) return Report;
   --  Replays every row of the function Name. A row of other functions is
   --  skipped. No rows of Name is a failure in Failures.

end Replay;
