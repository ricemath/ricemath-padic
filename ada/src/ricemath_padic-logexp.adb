pragma Ada_2022;

with Ricemath_Padic.Convert;
with Ricemath_Padic.Roots;

package body Ricemath_Padic.Logexp
  with SPARK_Mode => Off
is
   subtype U64 is Interfaces.Unsigned_64;
   subtype I64 is Interfaces.Integer_64;
   subtype U32 is Interfaces.Unsigned_32;
   use type Interfaces.Unsigned_32;
   use type Interfaces.Integer_64;

   Inverse_Text : constant String := "the series denominator is not a unit";
   Modulus_Text : constant String := "the modulus exceeds 2^62";

   function No_Val (Reason : String) return Result;
   function Bad_Count (Name, Reason : String) return Count_Result;
   function Inv_Mod (A, M : U64) return U64;
   procedure Split (P, K : U64; V : out U32; Unit : out U64);
   function Log1p (P, T : U64; R : U32; M : U64) return U64;
   function Principal_Check (X : Padic) return Boolean;

   function Bad_Count (Name, Reason : String) return Count_Result
   is (Invalid_Input, Name'Length, Reason'Length, 0, Name, Reason);

   --  Exponential series, mirroring src/logexp.rs exp.
   function Exp (X : Padic) return Result is
      P      : constant U64 := X.Prime;
      Lowest : constant I64 := (if P = 2 then 2 else 1);
      Top    : U32 := 0;
      Abs_P  : I64;
      B      : U32;
      M      : U64;
      Power  : U64 := 1;
      Fu     : U64 := 1;
      Fv     : I64 := 0;
      Sum    : U64 := 1;
      V      : U32;
      Unit   : U64;
      Expo   : I64;
      Inv    : U64;
   begin
      if I64 (X.Valuation) < Lowest then
         return
           No_Val ("the input is outside the exponential convergence disc");
      end if;
      while Arith.Modulus (P, Top + 1) /= 0 loop
         Top := Top + 1;
      end loop;
      Abs_P := I64 (X.Valuation) + I64 (X.Precision);
      if Abs_P < 0 then
         return No_Val ("the absolute precision is negative");
      end if;
      B := U32 (I64'Min (Abs_P, I64 (Top)));
      M := Arith.Modulus (P, B);
      if M = 0 then
         return No_Val (Modulus_Text);
      end if;
      if X.Unit = 0 then
         return Arith.Normalize (P, 0, 1, B);
      end if;
      for K in 1 .. 2 * B + 1 loop
         Power := Arith.Mulmod (Power, X.Unit, M);
         Split (P, U64 (K), V, Unit);
         Fu := Arith.Mulmod (Fu, Unit, M);
         Fv := Fv + I64 (V);
         Expo := I64 (K) * I64 (X.Valuation) - Fv;
         if Expo < I64 (B) then
            if Expo < 0 then
               return No_Val ("the series term has negative valuation");
            end if;
            Inv := Inv_Mod (Fu, M);
            if Inv = 0 then
               return No_Val (Inverse_Text);
            end if;
            Sum :=
              (Sum
               + Arith.Mulmod
                   (Arith.Mulmod (Power, Inv, M),
                    Arith.Modulus (P, U32 (Expo)),
                    M))
              mod M;
         end if;
      end loop;
      return Arith.Normalize (P, 0, Sum, B);
   end Exp;

   --  Inverse of A modulo M (0 when none), extended Euclid.
   function Inv_Mod (A, M : U64) return U64 is
      R0 : U64 := M;
      R1 : U64 := A mod M;
      T0 : U64 := 0;
      T1 : U64 := 1 mod M;
   begin
      while R1 /= 0 loop
         declare
            Next : constant U64 :=
              (T0 + M - Arith.Mulmod (R0 / R1, T1, M)) mod M;
            R2   : constant U64 := R0 mod R1;
         begin
            R0 := R1;
            R1 := R2;
            T0 := T1;
            T1 := Next;
         end;
      end loop;
      return (if R0 = 1 then T0 else 0);
   end Inv_Mod;

   function Is_Nth_Power (X : Padic; N : U64) return Bool_Result is
   begin
      if X.Unit = 0 then
         return (No_Value, 0, 24, False, "", "zero has no nonzero root");
      end if;
      declare
         G : constant Count_Result := Nth_Root_Count (X.Prime, N);
      begin
         if G.Kind /= Ok then
            return
              (G.Kind,
               G.Name_Length,
               G.Reason_Length,
               False,
               G.Name,
               G.Reason);
         end if;
         return
           (Ok,
            0,
            0,
            U64 (abs I64 (X.Valuation)) mod N = 0
            and then Arith.Powmod
                       (X.Unit mod X.Prime, (X.Prime - 1) / G.Value, X.Prime)
                     = 1,
            "",
            "");
      end;
   end Is_Nth_Power;

   function Log (X : Padic) return Result is
      P : constant U64 := X.Prime;
      R : constant U32 := X.Precision;
      M : constant U64 := Arith.Modulus (P, R);
      W : U64;
   begin
      if X.Unit = 0 then
         return No_Val ("the logarithm of zero is not defined");
      elsif M = 0 then
         return No_Val (Modulus_Text);
      end if;
      if P = 2 then
         W := (if R = 1 or else X.Unit mod 4 = 1 then X.Unit else M - X.Unit);
         if R = 1 then
            W := 1;
         end if;
         return Arith.Normalize (P, 0, Log1p (P, W - 1, R, M), R);
      end if;
      W := Arith.Powmod (X.Unit, P - 1, M);
      return
        Arith.Normalize
          (P,
           0,
           Arith.Mulmod (Log1p (P, W - 1, R, M), Inv_Mod (P - 1, M), M),
           R);
   end Log;

   --  sum (-1)^(k+1) t^k / k modulo p^R; T < p^R.
   function Log1p (P, T : U64; R : U32; M : U64) return U64 is
      S, V        : U32;
      Unit, Denom : U64;
      Power       : U64 := 1;
      Sum         : U64 := 0;
   begin
      if T = 0 then
         return 0;
      end if;
      Split (P, T, S, Unit);
      for K in 1 .. 2 * R + 70 loop
         Power := Arith.Mulmod (Power, Unit, M);
         Split (P, U64 (K), V, Denom);
         declare
            Exponent : constant I64 := I64 (K) * I64 (S) - I64 (V);
         begin
            if Exponent < I64 (R) then
               declare
                  Term : constant U64 :=
                    Arith.Mulmod
                      (Arith.Mulmod (Power, Inv_Mod (Denom, M), M),
                       Arith.Modulus (P, U32 (Exponent)),
                       M);
               begin
                  Sum :=
                    (if K mod 2 = 1
                     then (Sum + Term) mod M
                     else (Sum + M - Term) mod M);
               end;
            end if;
         end;
      end loop;
      return Sum;
   end Log1p;

   function No_Val (Reason : String) return Result
   is (No_Value, 0, Reason'Length, (2, 0, 0, 0), "", Reason);

   function Nth_Root (X : Padic; N : U64) return Result is
      Pow : constant Bool_Result := Is_Nth_Power (X, N);
   begin
      if Pow.Kind /= Ok then
         return
           (Pow.Kind,
            Pow.Name_Length,
            Pow.Reason_Length,
            (2, 0, 0, 0),
            Pow.Name,
            Pow.Reason);
      elsif not Pow.Value then
         return No_Val ("x is not an n-th power");
      end if;
      declare
         P       : constant U64 := X.Prime;
         R       : constant U32 := X.Precision;
         M       : constant U64 := Arith.Modulus (P, R);
         Princ   : constant Result := Principal_Unit (X);
         Torsion : U64;
      begin
         if Princ.Kind /= Ok then
            return Princ;
         end if;
         if P = 2 then
            Torsion := (if R = 1 or else X.Unit mod 4 = 1 then 1 else M - 1);
         else
            declare
               B : U64 := 1;
            begin
               while B < P and then Arith.Powmod (B, N, P) /= X.Unit mod P loop
                  B := B + 1;
               end loop;
               if B = P then
                  return No_Val ("no root residue exists");
               end if;
               declare
                  T : constant Result := Roots.Teichmuller (P, B, R);
               begin
                  if T.Kind /= Ok then
                     return T;
                  end if;
                  Torsion := T.Value.Unit;
               end;
            end;
         end if;
         declare
            Root : constant Result := Principal_Root (Princ.Value, N);
         begin
            if Root.Kind /= Ok then
               return Root;
            end if;
            return
              Arith.Normalize
                (P,
                 (if X.Valuation = 0 then 0 else I64 (X.Valuation) / I64 (N)),
                 Arith.Mulmod (Torsion, Root.Value.Unit, M),
                 R);
         end;
      end;
   end Nth_Root;

   function Nth_Root_Count (P, N : U64) return Count_Result is
      A : U64 := N;
      B : U64 := P - 1;
   begin
      if not Convert.Is_Prime (P) then
         return Bad_Count ("p", "must be a prime");
      elsif P > 2**20 then
         return Bad_Count ("p", "must be at most 2^20");
      elsif N = 0 or else N mod P = 0 then
         return Bad_Count ("n", "must be positive and coprime to p");
      end if;
      while B /= 0 loop
         declare
            T : constant U64 := A mod B;
         begin
            A := B;
            B := T;
         end;
      end loop;
      return (Ok, 0, 0, A, "", "");
   end Nth_Root_Count;

   function Principal_Check (X : Padic) return Boolean
   is (X.Unit /= 0
       and then X.Valuation = 0
       and then X.Unit mod (if X.Prime = 2 then 4 else X.Prime) = 1);

   function Principal_Root (X : Padic; N : U64) return Result is
      M : U64;
   begin
      if not Principal_Check (X) then
         return No_Val ("x must be a principal unit");
      elsif N = 0 or else N mod X.Prime = 0 then
         return Arith.Bad ("n", "must be positive and coprime to p");
      end if;
      M := Arith.Modulus (X.Prime, X.Precision);
      if M = 0 then
         return No_Val (Modulus_Text);
      end if;
      declare
         Inv : constant U64 := Inv_Mod (N, M);
      begin
         if Inv = 0 and then M > 1 then
            return No_Val (Inverse_Text);
         end if;
         return
           Arith.Normalize
             (X.Prime, 0, Arith.Powmod (X.Unit, Inv, M), X.Precision);
      end;
   end Principal_Root;

   function Principal_Unit (X : Padic) return Result is
      P : constant U64 := X.Prime;
      R : constant U32 := X.Precision;
      M : constant U64 := Arith.Modulus (P, R);
   begin
      if X.Unit = 0 then
         return No_Val ("zero has no principal unit");
      elsif M = 0 then
         return No_Val (Modulus_Text);
      elsif P = 2 then
         return
           Arith.Normalize
             (P,
              0,
              (if R = 1 or else X.Unit mod 4 = 1 then X.Unit else M - X.Unit),
              R);
      end if;
      declare
         T : constant Result := Roots.Teichmuller (P, X.Unit mod P, R);
      begin
         if T.Kind /= Ok then
            return T;
         end if;
         return
           Arith.Normalize
             (P, 0, Arith.Mulmod (X.Unit, Inv_Mod (T.Value.Unit, M), M), R);
      end;
   end Principal_Unit;

   --  Splits K = p^V * Unit.
   procedure Split (P, K : U64; V : out U32; Unit : out U64) is
   begin
      V := 0;
      Unit := K;
      while Unit mod P = 0 loop
         Unit := Unit / P;
         V := V + 1;
      end loop;
   end Split;

   function Unit_Power (X, A : Padic) return Result is
      P : constant U64 := X.Prime;
   begin
      if not Principal_Check (X) then
         return No_Val ("x must be a principal unit");
      elsif A.Prime /= P then
         return Arith.Bad ("a", "must have the same prime as x");
      elsif A.Valuation < 0 then
         return No_Val ("a must be integral");
      end if;
      declare
         S     : U32;
         Rest  : U64;
         Abs_A : constant I64 := I64 (A.Valuation) + I64 (A.Precision);
      begin
         if X.Unit = 1 then
            S := X.Precision;
         else
            Split (P, X.Unit - 1, S, Rest);
         end if;
         declare
            Bound : constant I64 :=
              I64'Min (I64 (X.Precision), Abs_A + I64 (S));
         begin
            if Bound < 0 then
               return No_Val ("the result precision is negative");
            end if;
            declare
               B : constant U32 := U32 (Bound);
               M : constant U64 := Arith.Modulus (P, B);
               E : U64 := 0;
            begin
               if M = 0 then
                  return No_Val (Modulus_Text);
               end if;
               if A.Unit /= 0 and then I64 (A.Valuation) < I64 (B) then
                  E :=
                    Arith.Mulmod
                      (A.Unit, Arith.Modulus (P, U32 (A.Valuation)), M);
               end if;
               return Arith.Normalize (P, 0, Arith.Powmod (X.Unit, E, M), B);
            end;
         end;
      end;
   end Unit_Power;

end Ricemath_Padic.Logexp;
