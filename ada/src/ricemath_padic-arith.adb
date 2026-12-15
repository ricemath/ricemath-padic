package body Ricemath_Padic.Arith
  with SPARK_Mode => On
is
   use type Interfaces.Integer_64;
   use type Interfaces.Unsigned_32;

   subtype U64 is Interfaces.Unsigned_64;
   subtype I64 is Interfaces.Integer_64;
   subtype U32 is Interfaces.Unsigned_32;

   Bound_Text   : constant String :=
     "the valuation is outside +-MAX_VALUATION";
   Modulus_Text : constant String := "precision exceeds the modulus bound";

   type U128 is mod 2**128;
   type I128 is range -2**127 .. 2**127 - 1;
   function Bad_Prime return Result;
   function Fail (Reason : String) return Result;
   procedure Inv_Mod (A, M : U64; Found : out Boolean; Inv : out U64);
   function Mul_Mod (A, B, M : U64) return U64;
   function Normalized
     (P : U64; Val : I64; Residue : U64; Prec : U32) return Result;
   function Pow_Mod (B, E, M : U64) return U64;
   function Prime_Power (P : U64; N : U32) return U64;
   function Product (A, B : Padic; Quotient : Boolean) return Result;

   function Add (A, B : Padic) return Result is
      Absolute_Min : constant I64 :=
        I64'Min
          (I64 (A.Valuation) + I64 (A.Precision),
           I64 (B.Valuation) + I64 (B.Precision));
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
         R        : constant U32 := U32 (Absolute_Min - W);
         M        : constant U64 := Prime_Power (A.Prime, R);
         Sum      : U64 := 0;
         Operands : constant array (1 .. 2) of Padic := [A, B];
      begin
         if M = 0 then
            return Fail (Modulus_Text);
         end if;
         for T of Operands loop
            if T.Unit /= 0 and then I64 (T.Valuation) < Absolute_Min then
               Sum :=
                 (Sum
                  + Mul_Mod
                      (T.Unit,
                       Pow_Mod (A.Prime, U64 (I64 (T.Valuation) - W), M),
                       M))
                 mod M;
            end if;
         end loop;
         return Normalized (A.Prime, W, Sum, R);
      end;
   end Add;

   function Bad_Prime return Result
   is (Invalid_Input,
       1,
       29,
       (others => <>),
       "b",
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

   function Inverse (X : Padic) return Result
   is (if X.Unit = 0
       then Fail ("inverse of zero")
       else Div ((X.Prime, 0, 1, X.Precision), X));

   function Mul (A, B : Padic) return Result
   is (Product (A, B, False));

   function Mul_Mod (A, B, M : U64) return U64
   is (U64 ((U128 (A) * U128 (B)) mod U128 (M)));

   function Neg (X : Padic) return Padic is
      M : constant U64 := Prime_Power (X.Prime, X.Precision);
   begin
      if X.Unit = 0 or else M = 0 then
         return X;
      end if;
      return (X.Prime, X.Valuation, M - X.Unit, X.Precision);
   end Neg;

   function Normalized
     (P : U64; Val : I64; Residue : U64; Prec : U32) return Result
   is
      M : constant U64 := Prime_Power (P, Prec);
      V : I64 := Val;
      U : U64 := (if M = 0 then 0 else Residue mod M);
      R : U32 := Prec;
   begin
      if M = 0 then
         return Fail ("p^prec is above 2^62");
      elsif U = 0 then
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
      return (Ok, 0, 0, (P, Interfaces.Integer_32 (V), U, R), "", "");
   end Normalized;

   function Pow (X : Padic; E : Interfaces.Integer_64) return Result is
      V        : constant I128 := I128 (E) * I128 (X.Valuation);
      Exponent : constant U64 :=
        (if E < 0 then U64 (-(E + 1)) + 1 else U64 (E));
   begin
      if X.Unit = 0 and then E <= 0 then
         return Fail ("zero requires a positive exponent");
      elsif abs V > I128 (Max_Valuation) then
         return Fail (Bound_Text);
      elsif X.Unit = 0 then
         return Normalized (X.Prime, I64 (V), 0, 0);
      end if;
      declare
         Base : constant Result :=
           (if E < 0 then Inverse (X) else (Ok, 0, 0, X, "", ""));
         M    : constant U64 := Prime_Power (X.Prime, X.Precision);
      begin
         if Base.Kind /= Ok then
            return Base;
         elsif M = 0 then
            return Fail (Modulus_Text);
         end if;
         return
           Normalized
             (X.Prime,
              I64 (V),
              Pow_Mod (Base.Value.Unit, Exponent, M),
              X.Precision);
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
      BV    : constant I64 :=
        (if Quotient then -I64 (B.Valuation) else I64 (B.Valuation));
      V     : constant I64 := I64 (A.Valuation) + BV;
      R     : constant U32 := U32'Min (A.Precision, B.Precision);
      M     : U64;
      Unit  : U64;
      Found : Boolean;
   begin
      if A.Prime /= B.Prime then
         return Bad_Prime;
      end if;
      if Quotient and then B.Unit = 0 then
         return Fail ("division by zero");
      end if;
      if abs V > I64 (Max_Valuation) then
         return Fail (Bound_Text);
      end if;
      if A.Unit = 0 or else B.Unit = 0 then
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
end Ricemath_Padic.Arith;
