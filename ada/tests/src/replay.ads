with Ada.Strings.Unbounded;
with Fixture_Reader;
with Interfaces;
with Ricemath_Padic;
with Ricemath_Padic.Arith;

--  The replay rules of tests/common/mod.rs: an error row checks the error
--  kind and name; a value row checks the text of column o (and x if set).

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
     (Name : String; P : Interfaces.Unsigned_64; Args : String_Vectors.Vector) return Outcome;
   type Report is record
      Rows       : Natural := 0;
      Error_Rows : Natural := 0;
      X_Rows     : Natural := 0;
      Failures   : String_Vectors.Vector;
   end record;
   function Fields (Text : String) return String_Vectors.Vector;
   --  The fields of a ';' list. "-" is the empty list.

   function Parse (P : Interfaces.Unsigned_64; Text : String) return Ricemath_Padic.Padic;
   function Trim (Text : String) return String;
   function Show (X : Ricemath_Padic.Padic) return String;
   function Outcome_Of (R : Ricemath_Padic.Arith.Result) return Outcome;
   function Value_Of (R : Ricemath_Padic.Arith.Result) return Ricemath_Padic.Padic;

   function Run
     (T : Table; Name : String; F : Function_Under_Test) return Report;
   --  Replays the rows of function Name. No rows is a failure.

end Replay;
