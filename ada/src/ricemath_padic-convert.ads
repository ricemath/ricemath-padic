pragma Ada_2022;

with Ricemath_Padic.Arith;
--  Exact integer and rational conversion; no float operations.

package Ricemath_Padic.Convert
  with SPARK_Mode => On
is
   type Integer_128 is range -2**127 .. 2**127 - 1;
   subtype Result is Arith.Result;
   function Is_Prime (N : Interfaces.Unsigned_64) return Boolean
   with Post => (if Is_Prime'Result then N >= 2);
   --  Deterministic primality test for all u64 inputs, shared by valuation.
   function From_Integer
     (P    : Interfaces.Unsigned_64;
      N    : Integer_128;
      Prec : Interfaces.Unsigned_32) return Result;
   --  n = p^v*u + O(p^(v+prec)); prec counts relative base-p digits.
   --  Errors: Invalid_Input p (not prime), then prec (zero or p^prec>2^62).
   function From_Rational
     (P        : Interfaces.Unsigned_64;
      Num, Den : Integer_128;
      Prec     : Interfaces.Unsigned_32) return Result;
   --  num/den = p^(v_num-v_den)*u + O(p^(v+prec)); relative base-p digits.
   --  Errors in order: Invalid_Input p, den=0, prec. Zero gives O(p^prec).
end Ricemath_Padic.Convert;
