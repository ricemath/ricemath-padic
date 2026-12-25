pragma Ada_2022;

with Interfaces;
with Ricemath_Padic.Arith;
with Ricemath_Padic.Expansion;
--  Roots of integer polynomials modulo p and Hensel lifting (src/hensel.rs).
--  Exact integer arithmetic only; no float operations.

package Ricemath_Padic.Hensel
  with SPARK_Mode => Off
is
   --  SPARK_Mode is Off: the wide integer loops are not proved in time.
   subtype Result is Arith.Result;
   subtype Count_Result is Expansion.Count_Result;
   type Coefficient_Array is array (Natural range <>) of Interfaces.Integer_64;
   type Root_Array is array (Natural range <>) of Interfaces.Unsigned_64;
   type Vertex is record
      Index     : Interfaces.Unsigned_32;
      Valuation : Interfaces.Unsigned_32;
   end record;
   --  A Newton polygon vertex (i, v_p(c_i)): both are exact integers.
   type Vertex_Array is array (Natural range <>) of Vertex;
   type Root_Valuation is record
      Numerator   : Interfaces.Integer_64;
      Denominator : Interfaces.Unsigned_64;
      Count       : Interfaces.Unsigned_32;
   end record;
   --  A root valuation Numerator/Denominator (reduced) of Count roots.
   type Root_Valuation_Array is array (Natural range <>) of Root_Valuation;
   Max_Trial_Prime  : constant := 2**20;
   Max_Coefficients : constant := 33;

   procedure Roots_Mod_P
     (P      : Interfaces.Unsigned_64;
      Coeffs : Coefficient_Array;
      Output : in out Root_Array;
      Status : out Count_Result);
   --  f(x)=sum c_i x^i, constant term first. Every t in 0..p-1 with
   --  f(t)=0 mod p, ascending, by Horner trial; Status.Count is the count.
   --  Errors in order: Invalid_Input p (not prime or above 2^20), coeffs
   --  (not 1 to 33 values), out (shorter than degree); No_Value when every
   --  coefficient is 0 mod p.

   function Hensel_Lift
     (P      : Interfaces.Unsigned_64;
      Coeffs : Coefficient_Array;
      A0     : Interfaces.Unsigned_64;
      Prec   : Interfaces.Unsigned_32) return Result;
   --  Newton t <- t - f(t)/f'(t) mod p^prec from t=a0; result is
   --  p^0 * (t mod p^prec) + O(p^prec), normalized (units: absolute digits).
   --  Errors in order: Invalid_Input p (not prime), coeffs, a0 (a0>=p), prec
   --  (zero or p^prec>2^62); No_Value when a0 is not a simple root mod p.

   function Hensel_Lift_General
     (P      : Interfaces.Unsigned_64;
      Coeffs : Coefficient_Array;
      A0     : Interfaces.Unsigned_64;
      K      : Interfaces.Unsigned_32;
      Prec   : Interfaces.Unsigned_32) return Result;
   --  Lift of a0 (a root modulo p^k) when v(f(a0)) > 2 v(f'(a0)), by Newton
   --  steps on the divided derivative; the result is the root modulo
   --  p^prec, normalized, with absolute precision prec. Units: p-adic digits.
   --  Errors in order: Invalid_Input p (not prime), coeffs, k (p^k>2^62),
   --  a0 (a0>=p^k), prec (zero or p^prec>2^62); No_Value when f'(a0)=0, the
   --  valuation exceeds the 128-bit range, or e>2d does not hold.

   procedure Simple_Roots
     (P      : Interfaces.Unsigned_64;
      Coeffs : Coefficient_Array;
      Prec   : Interfaces.Unsigned_32;
      Output : in out Expansion.Padic_Array;
      Status : out Count_Result);
   --  The lifts of every root t mod p with f'(t) /= 0 mod p, ascending by t.
   --  Errors in order: Invalid_Input p (prime, <=2^20), coeffs, prec, out;
   --  No_Value when every coefficient is 0 mod p.

   procedure Roots_In_Zp
     (P      : Interfaces.Unsigned_64;
      Coeffs : Coefficient_Array;
      Prec   : Interfaces.Unsigned_32;
      Output : in out Expansion.Padic_Array;
      Status : out Count_Result);
   --  Every root in Z_p of f (distinct, each with its lift modulo p^prec),
   --  found by a depth-first search of the residue classes modulo p^j
   --  (src/hensel.rs roots_in_zp). Errors in order: Invalid_Input p (prime,
   --  <=2^20), coeffs, prec, out; No_Value when every coefficient is 0 mod p,
   --  a class is unresolved at the depth limit, or the valuation exceeds the
   --  arithmetic capacity.

   procedure Newton_Polygon
     (P      : Interfaces.Unsigned_64;
      Coeffs : Coefficient_Array;
      Output : in out Vertex_Array;
      Status : out Count_Result);
   --  Lower Newton polygon vertices (i, v_p(c_i)), by increasing i; zero
   --  coefficients and collinear interior points are omitted. Units: exact
   --  integer valuations (powers of p). Status.Count vertices are written.
   --  Errors in order: Invalid_Input p (not prime), coeffs (not 1 to 33
   --  values, or all zero), out (shorter than coeffs).
   procedure Root_Valuations
     (P      : Interfaces.Unsigned_64;
      Coeffs : Coefficient_Array;
      Output : in out Root_Valuation_Array;
      Status : out Count_Result);
   --  Distinct valuations of the nonzero roots over the closure of Q_p, as
   --  reduced fractions with multiplicities, ascending. Units: valuation
   --  in powers of p. Errors as Newton_Polygon.
end Ricemath_Padic.Hensel;
