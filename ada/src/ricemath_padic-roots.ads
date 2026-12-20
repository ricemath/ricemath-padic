pragma Ada_2022;

with Interfaces;
with Ricemath_Padic.Arith;
with Ricemath_Padic.Convert;
with Ricemath_Padic.Expansion;
--  Square roots, Teichmuller lifts and quadratic forms (src/roots.rs).
--  Exact integer arithmetic only; no float operations.

package Ricemath_Padic.Roots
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
   type Int_Result
     (Kind                       : Status_Kind;
      Name_Length, Reason_Length : Natural)
   is record
      Value  : Convert.Integer_128 := 0;
      Name   : String (1 .. Name_Length);
      Reason : String (1 .. Reason_Length);
   end record;

   function Sqrt (X : Padic) return Result;
   --  Root of p^v u, relative precision r. Zero O(p^a) gives O(p^ceil(a/2)).
   --  Odd p keeps r digits, root residue <= (p-1)/2; p = 2 keeps r-1 digits
   --  and the root is 1 mod 4. Errors: No_Value (odd v, nonsquare unit,
   --  p = 2 with r < 3).
   function Is_Square (X : Padic) return Bool_Result;
   --  Zero is a square; odd v is not; odd p: Euler's criterion; p = 2:
   --  u mod 8 = 1. Errors: No_Value for p = 2, even v and r < 3.
   function Teichmuller
     (P    : Interfaces.Unsigned_64;
      A    : Interfaces.Unsigned_64;
      Prec : Interfaces.Unsigned_32) return Result;
   --  The (p-1)-th root of unity congruent to a mod p, prec relative digits.
   --  Errors in order: Invalid_Input p (not prime), a (a >= p), prec.
   function Hilbert_Symbol (A, B : Padic) return Int_Result;
   --  The symbol (a,b)_p, 1 or -1 (formula in the Rust doc). Errors:
   --  Invalid_Input b (primes differ); No_Value (zero, or p = 2, r < 3).
   function Square_Class (X : Padic) return Int_Result;
   --  The class of a nonzero value: 1, n, p, n p (odd p) or +-1, +-5,
   --  +-2, +-10 (p = 2). Errors: No_Value (zero, or p = 2 with r < 3).
   function Form_Discriminant (Diag : Expansion.Padic_Array) return Int_Result;
   --  Square class of the product of 1 to 8 entries. Errors: Invalid_Input
   --  diag (length, prime); No_Value (zero, precision, valuation bound).
   function Hasse_Invariant (Diag : Expansion.Padic_Array) return Int_Result;
   --  Product of the Hilbert symbols of all pairs. Errors as above.
   function Is_Isotropic (Diag : Expansion.Padic_Array) return Bool_Result;
   --  Whether the form has a nonzero zero vector. Errors as above.
end Ricemath_Padic.Roots;
