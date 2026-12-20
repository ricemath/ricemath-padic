pragma Ada_2022;

with Ricemath_Padic.Convert;
--  Exact integer exponents and norms; shared by the gamma functions.

package Ricemath_Padic.Valuation
  with SPARK_Mode => On
is
   subtype Integer_128 is Convert.Integer_128;
   use type Integer_128;
   type Unsigned_128 is mod 2**128;
   type Result
     (Kind                       : Status_Kind;
      Name_Length, Reason_Length : Natural)
   is record
      Value  : Integer_128 := 0;
      Name   : String (1 .. Name_Length);
      Reason : String (1 .. Reason_Length);
   end record;
   type Fraction_Result
     (Kind                       : Status_Kind;
      Name_Length, Reason_Length : Natural)
   is record
      Num, Den : Unsigned_128 := 0;
      Name     : String (1 .. Name_Length);
      Reason   : String (1 .. Reason_Length);
   end record;
   function Valuation
     (P : Interfaces.Unsigned_64; N : Integer_128) return Result
   with Post => Valuation'Result.Value in 0 .. 128;
   --  v_p(n): count factors of p in |n|, in powers of p.
   --  Errors: Invalid_Input p (not prime), then No_Value for n = 0.
   function Rational_Valuation
     (P : Interfaces.Unsigned_64; Num, Den : Integer_128) return Result
   with Post => Rational_Valuation'Result.Value in -128 .. 128;
   --  v_p(num/den) = v_p(num)-v_p(den), in powers of p.
   --  Errors in order: Invalid_Input p, den = 0; No_Value num = 0.
   function Factorial_Valuation (P, N : Interfaces.Unsigned_64) return Result;
   --  Legendre sum floor(n/p^i), the exponent of p in n!.
   --  Errors: Invalid_Input p (not prime).
   function Binomial_Valuation
     (P, N, K : Interfaces.Unsigned_64) return Result;
   --  v_p(n!)-v_p(k!)-v_p((n-k)!), in powers of p.
   --  Errors: Invalid_Input p, then No_Value for k > n.
   function Padic_Abs
     (P : Interfaces.Unsigned_64; Num, Den : Integer_128)
      return Fraction_Result;
   --  |num/den|_p = p^(-v), an exact dimensionless fraction; zero is 0/1.
   --  Errors: Invalid_Input p, den = 0; No_Value if p^|v| exceeds u128.
end Ricemath_Padic.Valuation;
