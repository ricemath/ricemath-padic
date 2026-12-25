pragma Ada_2022;

with Interfaces;
with Ricemath_Padic.Arith;
--  Factorial and binomial units (src/gamma.rs). Exact integer arithmetic only.
--  Morita's gamma and the exponential are not in this package yet.

package Ricemath_Padic.Gamma
  with SPARK_Mode => Off
is
   --  SPARK_Mode is Off: the modular product loops are not proved in time.
   subtype Result is Arith.Result;

   function Factorial_Unit
     (P, N : Interfaces.Unsigned_64; Prec : Interfaces.Unsigned_32)
      return Result;
   --  The unit part of n! modulo p^prec, at valuation zero, relative
   --  precision prec. Errors in order: Invalid_Input p (not prime, above
   --  2^20), prec (zero or p^prec above 2^20).

   function Factorial_Padic
     (P, N : Interfaces.Unsigned_64; Prec : Interfaces.Unsigned_32)
      return Result;
   --  n! with its valuation v_p(n!) (Legendre). Errors as Factorial_Unit;
   --  No_Value when v_p(n!) exceeds 2^30.

   function Binomial_Padic
     (P, N, K : Interfaces.Unsigned_64; Prec : Interfaces.Unsigned_32)
      return Result;
   --  C(n, k) with relative precision prec. Errors in order: those of
   --  Factorial_Unit; Invalid_Input k (k > n); No_Value when the valuation
   --  exceeds 2^30.

   function Morita_Gamma (X : Padic) return Result;
   --  Morita's Gamma_p(n) for n = p^v u mod p^B, B = min(A, cap), cap the
   --  largest b with p^b <= 2^20, and B = 1 when p = 2 and B = 2. Result
   --  is a unit of relative precision B. Errors in order: Invalid_Input x
   --  (p above 2^20); No_Value (negative valuation or A < 1).
end Ricemath_Padic.Gamma;
