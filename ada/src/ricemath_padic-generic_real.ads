pragma Ada_2022;

--  Base of the float units. A constant that Rust builds from an f64
--  is built here as Real (C64) from a Long_Float constant.

generic
   type Real is digits <>;
package Ricemath_Padic.Generic_Real with
    SPARK_Mode => Off
    --  Reason: float arithmetic is outside the SPARK subset used here.
is

   function From_C64 (C64 : Long_Float) return Real
   is (Real (C64));
   --  A Real from a Long_Float constant.

   function Digits_Of_Real return Positive
   is (Real'Digits);
   --  The decimal digits of the instance.

end Ricemath_Padic.Generic_Real;
