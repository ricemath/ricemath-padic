with Interfaces;
--  Exact p-adic field arithmetic (src/arith.rs), shared by both float modes.
--  Inputs are valid Padic values. All precisions count base-p digits.
--  Binary operations reject different primes with Invalid_Input named "b".
--  Each result with |v| > Max_Valuation gives No_Value.

package Ricemath_Padic.Arith
  with SPARK_Mode => On
is
   type Result
     (Kind                       : Status_Kind;
      Name_Length, Reason_Length : Natural)
   is record
      Value  : Padic;
      Name   : String (1 .. Name_Length);
      Reason : String (1 .. Reason_Length);
   end record;
   function Error_Of (R : Result) return Error
   is (case R.Kind is
         when Ok            => Ok_Value,
         when Invalid_Input => Invalid (R.Name, R.Reason),
         when No_Value      => No_Value_Error (R.Reason));
   function Add (A, B : Padic) return Result;
   --  Sum of u_t p^(v_t-w) mod p^(min(v+r)-w), w=min(v); normalize.
   --  Keeps min(v+r) absolute digits. Errors: prime mismatch, valuation bound.
   function Sub (A, B : Padic) return Result;
   --  Add(A, Neg(B)); same absolute digits and errors as Add.
   function Neg (X : Padic) return Padic;
   --  u -> p^r-u; zero stays. Keeps r relative digits. No errors.
   function Mul (A, B : Padic) return Result;
   --  v=v_a+v_b, u=u_a*u_b mod p^r; keeps r=min(r_a,r_b) relative digits.
   --  Zero gives O(p^(v_a+v_b)). Errors: prime mismatch, valuation bound.
   function Div (A, B : Padic) return Result;
   --  v=v_a-v_b, u=u_a/u_b mod p^r; keeps min(r_a,r_b) relative digits.
   --  Errors: prime mismatch; No_Value for zero divisor, bound, no inverse.
   function Inverse (X : Padic) return Result;
   --  v=-v, u=u^(-1) mod p^r; keeps r relative digits.
   --  Errors: No_Value for zero, modulus bound, no inverse.
   function Pow (X : Padic; E : Interfaces.Integer_64) return Result;
   --  v=e*v, u=u^e mod p^r; keeps r relative digits (negative e: inverse).
   --  Zero gives O(p^(e*v)). No_Value for zero with e<=0, bound, no inverse.
end Ricemath_Padic.Arith;
