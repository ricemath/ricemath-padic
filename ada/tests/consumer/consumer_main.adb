with Ada.Text_IO;
with Interfaces; use Interfaces;
with Ricemath_Padic; use Ricemath_Padic;
with Ricemath_Padic.Arith;
with Ricemath_Padic.Convert;
with Ricemath_Padic.Expansion;
with Ricemath_Padic.Generic_Real;
with Ricemath_Padic.Hensel;
with Ricemath_Padic.Roots;
with Ricemath_Padic.Valuation;

--  Calls every public package of the library, as a user program does.

procedure Consumer_Main is
   use type Convert.Integer_128;

   package Float_Units is new Ricemath_Padic.Generic_Real (Long_Float);

   procedure Check (Passed : Boolean; Name : String) is
   begin
      if not Passed then
         raise Program_Error with "wrong result: " & Name;
      end if;
   end Check;

   Two    : constant Convert.Result := Convert.From_Integer (7, 2, 10);
   Root   : constant Arith.Result := Roots.Sqrt (Two.Value);
   Square : constant Arith.Result := Arith.Mul (Root.Value, Root.Value);
   Lifted : constant Hensel.Result :=
     Hensel.Hensel_Lift (7, (-2, 0, 1), 3, 10);
   Back   : constant Expansion.Rational_Result :=
     Expansion.To_Rational (Two.Value);
   Power  : constant Valuation.Result := Valuation.Factorial_Valuation (7, 49);
begin
   Check (Two.Kind = Ok, "From_Integer");
   Check (Root.Kind = Ok, "Sqrt");
   Check (Square.Kind = Ok and then Square.Value.Unit = 2, "Mul");
   Check (Lifted.Kind = Ok and then Lifted.Value.Unit mod 7 = 3, "Lift");
   Check (Back.Kind = Ok and then Back.Num = 2 and then Back.Den = 1, "Back");
   Check (Power.Kind = Ok and then Power.Value = 8, "Factorial_Valuation");
   Check (Float_Units.Digits_Of_Real = 15, "Digits_Of_Real");
   Ada.Text_IO.Put_Line ("consumer: ok");
end Consumer_Main;
