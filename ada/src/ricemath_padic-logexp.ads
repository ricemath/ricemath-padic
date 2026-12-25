pragma Ada_2022;

with Interfaces;
with Ricemath_Padic.Arith;
--  The p-adic logarithm, unit powers and n-th roots (src/logexp.rs).
--  Exact integer arithmetic only; no float operations.

package Ricemath_Padic.Logexp
  with SPARK_Mode => Off
is
   --  SPARK_Mode is Off: the wide integer loops are not proved in time.
   subtype Result is Arith.Result;
   type Bool_Result
     (Kind                       : Status_Kind;
      Name_Length, Reason_Length : Natural)
   is record
      Value  : Boolean := False;
      Name   : String (1 .. Name_Length);
      Reason : String (1 .. Reason_Length);
   end record;
   type Count_Result
     (Kind                       : Status_Kind;
      Name_Length, Reason_Length : Natural)
   is record
      Value  : Interfaces.Unsigned_64 := 0;
      Name   : String (1 .. Name_Length);
      Reason : String (1 .. Reason_Length);
   end record;

   function Log (X : Padic) return Result;
   --  Iwasawa logarithm (log p = log(-1) = 0) of a nonzero value: uses the
   --  unit only; relative precision r in, r out (p^0 u, normalized).
   --  Errors: No_Value (zero, modulus above 2^62).
   function Exp (X : Padic) return Result;
   --  Exponential series sum x^k / k! on the disc v(x) >= 1 (v(x) >= 2 at
   --  p = 2), truncated at absolute precision min(v + r, top) where top is
   --  the largest k with p^k <= 2^62. exp(0) = 1. Errors: No_Value (x
   --  outside the disc, negative absolute precision, a series term of
   --  negative valuation, a modulus above 2^62, a denominator not a unit).
   function Principal_Unit (X : Padic) return Result;
   --  The part of the unit u that is 1 mod p (1 mod 4 for p = 2), at the
   --  same relative precision. Errors: No_Value for zero.
   function Unit_Power (X, A : Padic) return Result;
   --  x^a for a principal unit x and an integral exponent a. Errors:
   --  No_Value (x not a principal unit, a not integral); Invalid_Input a
   --  (primes differ).
   function Principal_Root
     (X : Padic; N : Interfaces.Unsigned_64) return Result;
   --  The one n-th root of a principal unit that is a principal unit.
   --  Errors: No_Value (x not a principal unit); Invalid_Input n (zero or
   --  divisible by p).
   function Nth_Root_Count (P, N : Interfaces.Unsigned_64) return Count_Result;
   --  gcd(n, p-1): the number of n-th roots of unity in Q_p. Errors in
   --  order: Invalid_Input p (not prime, above 2^20), n (zero or p | n).
   function Is_Nth_Power
     (X : Padic; N : Interfaces.Unsigned_64) return Bool_Result;
   --  Whether x is an n-th power. Errors: No_Value for zero; Invalid_Input
   --  p or n as in Nth_Root_Count.
   function Nth_Root (X : Padic; N : Interfaces.Unsigned_64) return Result;
   --  The n-th root with the smallest residue; relative precision r.
   --  Errors: those of Is_Nth_Power; No_Value when x is not an n-th power.
end Ricemath_Padic.Logexp;
