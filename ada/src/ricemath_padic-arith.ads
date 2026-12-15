with Interfaces;

--  Field arithmetic of p-adic values with precision tracking (src/arith.rs).
--  A value is p^v u with relative precision r and absolute precision v + r.
--  A zero O(p^a) has v = a, u = 0, r = 0. Errors are values, not exceptions.
--  The unit has no float arithmetic, so one unit serves Float and Long_Float.

package Ricemath_Padic.Arith
  with SPARK_Mode => On
is

   type Result
     (Kind          : Status_Kind;
      Name_Length   : Natural;
      Reason_Length : Natural)
   is record
      Value  : Padic;
      Name   : String (1 .. Name_Length);
      Reason : String (1 .. Reason_Length);
   end record;
   --  Kind is Ok for a value; else Name and Reason hold the error.

   function Error_Of (R : Result) return Error
   is (case R.Kind is
         when Ok            => Ok_Value,
         when Invalid_Input => Invalid (R.Name, R.Reason),
         when No_Value      => No_Value_Error (R.Reason));
   --  The Error of a result.

   function Add (A, B : Padic) return Result;
   --  Formula: A = min (A_a, A_b); the residue sum of u_t p^(v_t - w) modulo
   --  p^(A - w). Units: absolute precision v + r. Errors: Invalid_Input "b"
   --  (primes differ); No_Value (valuation outside +-Max_Valuation).

   function Sub (A, B : Padic) return Result;
   --  Formula: Add (A, Neg (B)). Units: base-p digits at the smaller
   --  absolute precision. Errors: as Add.

   function Neg (X : Padic) return Padic;
   --  Formula: u -> p^r - u, same v and r; a zero stays.
   --  Units: r relative base-p digits. No error.

   function Mul (A, B : Padic) return Result;
   --  Formula: v = v_a + v_b, r = min (r_a, r_b), u = u_a u_b mod p^r.
   --  Units: r relative base-p digits. A zero gives O(p^(v_a + v_b)).
   --  Errors: Invalid_Input "b"; No_Value (valuation bound).

   function Div (A, B : Padic) return Result;
   --  Formula: v = v_a - v_b, r = min (r_a, r_b), u = u_a / u_b mod p^r.
   --  Units: r relative base-p digits; a zero gives O(p^(v_a - v_b)).
   --  Errors: Invalid_Input "b"; No_Value (B zero, bound, no inverse).

   function Inverse (X : Padic) return Result;
   --  Formula: v = -v, same r, u^(-1) mod p^r.
   --  Units: r relative base-p digits.
   --  Errors: No_Value (X zero, modulus bound, no inverse).

   function Pow (X : Padic; E : Interfaces.Integer_64) return Result;
   --  Formula: v = e v, same r, u^e mod p^r (e < 0: inverse first).
   --  Units: r relative base-p digits; a zero with e > 0 gives O(p^(e v)).
   --  Errors: No_Value (zero with e <= 0, valuation bound, no inverse).

end Ricemath_Padic.Arith;
