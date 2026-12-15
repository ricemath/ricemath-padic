package body Ricemath_Padic.Arith
  with SPARK_Mode => On
is
   use type Interfaces.Integer_64;
   use type Interfaces.Unsigned_32;

   subtype U64 is Interfaces.Unsigned_64;
   subtype I64 is Interfaces.Integer_64;
   subtype U32 is Interfaces.Unsigned_32;

   Bound_Text : constant String :=
     "the valuation is outside +-MAX_VALUATION";
   Modulus_Text : constant String := "precision exceeds the modulus bound";

   procedure Inv_Mod (A, M : U64; Found : out Boolean; Inv : out U64)
   with Pre => M >= 1 and then M <= Max_Modulus;
   --  The inverse of A modulo M by Euclid's steps, kept modulo M.

   function Mul_Mod (A, B, M : U64) return U64
   with Pre => M >= 1 and then M <= Max_Modulus;
   --  A * B mod M by doubling; no 128-bit type is needed as M <= 2**62.

   function Normalized
     (P : U64; Val : I64; Residue : U64; Prec : U32) return Result
   with Pre => P >= 2 and then Val in -2**40 .. 2**40;
   --  The normal form of p^Val * Residue known modulo p^(Val + Prec).

   function Pow_Mod (B, E, M : U64) return U64
   with Pre => M >= 1 and then M <= Max_Modulus;
   --  B^E mod M by squaring.

   function Prime_Power (P : U64; N : U32) return U64
   with Pre => P >= 2, Post => Prime_Power'Result <= Max_Modulus;
   --  P^N, or 0 when it is above Max_Modulus.

   function Fail (Reason : String) return Result
   with Pre => Reason'First = 1;
   --  The error No_Value.

   function Success (V : Padic) return Result;
   --  A value result.

   function Absolute (X : Padic) return I64;
   --  The absolute precision v + r.

   function Add_Mod (A, B, M : U64) return U64
   with Pre => M >= 1 and then M <= Max_Modulus and then A < M and then B < M;
   --  A + B mod M.

   function Bad_Prime return Result;
   --  The error of two different primes.

   function Is_Zero (X : Padic) return Boolean;
   --  True for a zero.

   function Product (A, B : Padic; Quotient : Boolean) return Result;
   --  The product, or the quotient when Quotient is True.
   --  A value result.

   function Unit_Power (X : Padic; V : I64; E : I64) return Result;
   --  The result of x with valuation V and unit u^E modulo p^r.

   function Absolute (X : Padic) return I64
   is (I64 (X.Valuation) + I64 (X.Precision));

   function Add (A, B : Padic) return Result is
      Absolute_Min : constant I64 := I64'Min (Absolute (A), Absolute (B));
      W            : constant I64 :=
        I64 (Interfaces.Integer_32'Min (A.Valuation, B.Valuation));
   begin
      if A.Prime /= B.Prime then
         return Bad_Prime;
      end if;
      if W >= Absolute_Min then
         return Normalized (A.Prime, Absolute_Min, 0, 0);
      end if;
      declare
         R   : constant U32 := U32 (Absolute_Min - W);
         M   : constant U64 := Prime_Power (A.Prime, R);
         Sum : U64 := 0;
         Operands : constant array (1 .. 2) of Padic := [A, B];
      begin
         if M = 0 then
            return Fail (Modulus_Text);
         end if;
         for T of Operands loop
            if not Is_Zero (T) and then I64 (T.Valuation) < Absolute_Min then
               Sum :=
                 Add_Mod
                   (Sum,
                    Mul_Mod
                      (T.Unit,
                       Pow_Mod
                         (A.Prime, U64 (I64 (T.Valuation) - W), M),
                       M),
                    M);
            end if;
         end loop;
         return Normalized (A.Prime, W, Sum, R);
      end;
   end Add;

   function Add_Mod (A, B, M : U64) return U64
   is ((A + B) mod M)
   with Pre => M >= 1 and then M <= Max_Modulus and then A < M and then B < M;

   function Bad_Prime return Result
   is (Invalid_Input, 1, 31, (others => <>), "b",
       "must have the same prime as a");

   function Div (A, B : Padic) return Result
   is (Product (A, B, True));

   function Fail (Reason : String) return Result
   is (No_Value, 0, Reason'Length, (others => <>), "", Reason);

   procedure Inv_Mod (A, M : U64; Found : out Boolean; Inv : out U64) is
      R0 : U64 := M;
      R1 : U64 := A mod M;
      T0 : U64 := 0;
      T1 : U64 := 1 mod M;
   begin
      while R1 /= 0 loop
         declare
            Q       : constant U64 := R0 / R1;
            Product : constant U64 := Mul_Mod (Q, T1, M);
            Next    : constant U64 :=
              (if T0 < Product then M - (Product - T0) else T0 - Product);
            R2      : constant U64 := R0 mod R1;
         begin
            R0 := R1;
            R1 := R2;
            T0 := T1;
            T1 := Next;
         end;
      end loop;
      Found := R0 = 1;
      Inv := (if Found then T0 else 0);
   end Inv_Mod;

   function Inverse (X : Padic) return Result is
   begin
      if Is_Zero (X) then
         return Fail ("inverse of zero");
      end if;
      return Unit_Power (X, -I64 (X.Valuation), -1);
   end Inverse;

   function Is_Zero (X : Padic) return Boolean
   is (X.Unit = 0);

   function Mul (A, B : Padic) return Result
   is (Product (A, B, False));

   function Mul_Mod (A, B, M : U64) return U64 is
      Acc : U64 := 0;
      X   : U64 := A mod M;
      Y   : U64 := B;
   begin
      while Y > 0 loop
         if Y mod 2 = 1 then
            Acc := Add_Mod (Acc, X, M);
         end if;
         X := Add_Mod (X, X, M);
         Y := Y / 2;
      end loop;
      return Acc;
   end Mul_Mod;

   function Neg (X : Padic) return Padic is
      M : constant U64 := Prime_Power (X.Prime, X.Precision);
   begin
      if Is_Zero (X) or else M = 0 then
         return X;
      end if;
      return (X.Prime, X.Valuation, M - X.Unit, X.Precision);
   end Neg;

   function Normalized
     (P : U64; Val : I64; Residue : U64; Prec : U32) return Result
   is
      M : constant U64 := Prime_Power (P, Prec);
   begin
      if M = 0 then
         return Fail ("p^prec is above 2^62");
      end if;
      declare
         V : I64 := Val;
         U : U64 := Residue mod M;
         R : U32 := Prec;
      begin
         if U = 0 then
            V := V + I64 (R);
            R := 0;
         else
            while U mod P = 0 loop
               U := U / P;
               V := V + 1;
               R := R - 1;
            end loop;
         end if;
         if abs V > I64 (Max_Valuation) then
            return Fail (Bound_Text);
         end if;
         return Success ((P, Interfaces.Integer_32 (V), U, R));
      end;
   end Normalized;

   function Pow (X : Padic; E : Interfaces.Integer_64) return Result is
      Magnitude : constant I64 := abs I64 (X.Valuation);
      Limit     : constant I64 :=
        (if Magnitude = 0 then 0 else I64 (Max_Valuation) / Magnitude);
   begin
      if Is_Zero (X) and then E <= 0 then
         return Fail ("zero requires a positive exponent");
      end if;
      if Magnitude /= 0 and then (E < -Limit or else E > Limit) then
         return Fail (Bound_Text);
      end if;
      declare
         V : constant I64 :=
           (if Magnitude = 0 then 0 else E * I64 (X.Valuation));
      begin
         if Is_Zero (X) then
            return Normalized (X.Prime, V, 0, 0);
         end if;
         return Unit_Power (X, V, E);
      end;
   end Pow;

   function Pow_Mod (B, E, M : U64) return U64 is
      Base : U64 := B mod M;
      Acc  : U64 := 1 mod M;
      Exp  : U64 := E;
   begin
      while Exp > 0 loop
         if Exp mod 2 = 1 then
            Acc := Mul_Mod (Acc, Base, M);
         end if;
         Base := Mul_Mod (Base, Base, M);
         Exp := Exp / 2;
      end loop;
      return Acc;
   end Pow_Mod;

   function Prime_Power (P : U64; N : U32) return U64 is
      Acc : U64 := 1;
   begin
      for K in 1 .. N loop
         pragma Loop_Invariant (Acc >= 1 and then Acc <= Max_Modulus);
         if P > Max_Modulus / Acc then
            return 0;
         end if;
         Acc := Acc * P;
      end loop;
      return Acc;
   end Prime_Power;

   function Product (A, B : Padic; Quotient : Boolean) return Result is
      BV : constant I64 :=
        (if Quotient then -I64 (B.Valuation) else I64 (B.Valuation));
      V  : constant I64 := I64 (A.Valuation) + BV;
      R  : constant U32 := U32'Min (A.Precision, B.Precision);
      M  : U64;
      Unit : U64;
      Found : Boolean;
   begin
      if A.Prime /= B.Prime then
         return Bad_Prime;
      end if;
      if Quotient and then Is_Zero (B) then
         return Fail ("division by zero");
      end if;
      if abs V > I64 (Max_Valuation) then
         return Fail (Bound_Text);
      end if;
      if Is_Zero (A) or else Is_Zero (B) then
         return Normalized (A.Prime, V, 0, 0);
      end if;
      M := Prime_Power (A.Prime, R);
      if M = 0 then
         return Fail (Modulus_Text);
      end if;
      Unit := B.Unit;
      if Quotient then
         Inv_Mod (Unit, M, Found, Unit);
         if not Found then
            return Fail ("unit has no inverse");
         end if;
      end if;
      return Normalized (A.Prime, V, Mul_Mod (A.Unit, Unit, M), R);
   end Product;

   function Sub (A, B : Padic) return Result is
   begin
      if A.Prime /= B.Prime then
         return Bad_Prime;
      end if;
      return Add (A, Neg (B));
   end Sub;

   function Success (V : Padic) return Result
   is (Ok, 0, 0, V, "", "");

   function Unit_Power (X : Padic; V : I64; E : I64) return Result is
      M        : constant U64 := Prime_Power (X.Prime, X.Precision);
      Unit     : U64 := X.Unit;
      Exponent : constant U64 :=
        (if E < 0 then U64 (-(E + 1)) + 1 else U64 (E));
      Found    : Boolean;
   begin
      if M = 0 then
         return Fail (Modulus_Text);
      end if;
      if E < 0 then
         Inv_Mod (Unit, M, Found, Unit);
         if not Found then
            return Fail ("unit has no inverse");
         end if;
      end if;
      return Normalized
        (X.Prime, V, Pow_Mod (Unit, Exponent, M), X.Precision);
   end Unit_Power;

end Ricemath_Padic.Arith;
