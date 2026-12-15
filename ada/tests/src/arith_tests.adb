with AUnit.Assertions;
with AUnit.Test_Cases;
with Ada.Strings.Unbounded;
with Fixture_Reader;
with Interfaces;
with Replay;
with Ricemath_Padic.Arith;

package body Arith_Tests is

   use AUnit.Assertions;
   use Ricemath_Padic;
   use type Interfaces.Integer_32;
   use type Interfaces.Integer_64;
   use type Interfaces.Unsigned_32;
   use type Interfaces.Unsigned_64;
   use type Ricemath_Padic.Arith.Result;

   subtype Vector is Fixture_Reader.String_Vectors.Vector;

   type Case_Type is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Case_Type) return AUnit.Message_String
   is (AUnit.Format ("Ricemath_Padic.Arith"));

   overriding
   procedure Register_Tests (T : in out Case_Type);

   function Parse (P : Interfaces.Unsigned_64; Text : String) return Padic is
      Parts : constant Vector := Fixture_Reader.Split (Text, ':');
   begin
      return
        (Prime     => P,
         Valuation => Interfaces.Integer_32'Value (Parts (0)),
         Unit      => Interfaces.Unsigned_64'Value (Parts (1)),
         Precision => Interfaces.Unsigned_32'Value (Parts (2)));
   end Parse;

   function Show (X : Padic) return String
   is (Interfaces.Integer_32'Image (X.Valuation) (2 .. 
         Interfaces.Integer_32'Image (X.Valuation)'Last)
       & ":"
       & Interfaces.Unsigned_64'Image (X.Unit) (2 ..
         Interfaces.Unsigned_64'Image (X.Unit)'Last)
       & ":"
       & Interfaces.Unsigned_32'Image (X.Precision) (2 ..
         Interfaces.Unsigned_32'Image (X.Precision)'Last));

   function Neg_Show (X : Padic) return String
   is (if X.Valuation < 0
       then "-" & Interfaces.Integer_32'Image (-X.Valuation) (2 ..
         Interfaces.Integer_32'Image (-X.Valuation)'Last)
         & Show (X) (Show (X)'First + Interfaces.Integer_32'Image (X.Valuation)'Length - 1 .. Show (X)'Last)
       else Show (X));

end Arith_Tests;
