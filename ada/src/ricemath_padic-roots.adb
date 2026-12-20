pragma Ada_2022;

package body Ricemath_Padic.Roots
  with SPARK_Mode => Off
is
   use type Interfaces.Unsigned_32;
   use type Convert.Integer_128;
   use Arith;
   subtype U64 is Interfaces.Unsigned_64;
   subtype U32 is Interfaces.Unsigned_32;
   subtype I128 is Convert.Integer_128;

   function No_Val (Reason : String) return Result
   is (No_Value, 0, Reason'Length, (others => <>), "", Reason);
   function B_No (Reason : String) return Bool_Result
   is (No_Value, 0, Reason'Length, False, "", Reason);
   function B_Ok (V : Boolean) return Bool_Result
   is (Ok, 0, 0, V, "", "");
   function I_No (Reason : String) return Int_Result
   is (No_Value, 0, Reason'Length, 0, "", Reason);
   function I_Ok (V : I128) return Int_Result
   is (Ok, 0, 0, V, "", "");
   function I_Bad (Name, Reason : String) return Int_Result
   is (Invalid_Input, Name'Length, Reason'Length, 0, Name, Reason);
   function To_Int (R : Result) return Int_Result
   is (R.Kind, R.Name_Length, R.Reason_Length, 0, R.Name, R.Reason);
   function To_Bool (R : Int_Result) return Bool_Result
   is (R.Kind, R.Name_Length, R.Reason_Length, False, R.Name, R.Reason);

   function Check_Form (Diag : Expansion.Padic_Array) return Int_Result;
   function Isotropic_3 (First : Padic; D, Eps : I128) return Bool_Result;
   function Least_Non_Residue (P : U64) return U64;
   function Sqrt_Odd (X : Padic) return Result;
   function Tonelli (U, P : U64) return U64;

   Low_Precision : constant String := "binary precision must be at least 3";

   function Is_Prime (P : U64) return Boolean
   is (Convert.From_Integer (P, 0, 1).Kind = Ok);

   function Odd_Residue (U, P : U64) return Boolean
   is (Powmod (U mod P, (P - 1) / 2, P) = 1);
   --  Euler's criterion of u mod p for odd p.

   function Pow2 (N : Natural) return U64
   is (Interfaces.Shift_Left (1, N));

   --  Tonelli-Shanks for a nonzero square u modulo an odd prime p.

   function Bit (B : Boolean) return U32
   is (if B then 1 else 0);

   function Check_Form (Diag : Expansion.Padic_Array) return Int_Result is
   begin
      if Diag'Length < 1 or else Diag'Length > 8 then
         return I_Bad ("diag", "must contain 1 to 8 entries");
      end if;
      for A of Diag loop
         if A.Prime /= Diag (Diag'First).Prime then
            return I_Bad ("diag", "entries must have one prime");
         end if;
      end loop;
      for A of Diag loop
         declare
            C : constant Int_Result := Square_Class (A);
         begin
            if C.Kind /= Ok then
               return C;
            end if;
         end;
      end loop;
      return I_Ok (0);
   end Check_Form;

   function Form_Discriminant (Diag : Expansion.Padic_Array) return Int_Result
   is
      Check : constant Int_Result := Check_Form (Diag);
      Det   : Padic;
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      Det := Diag (Diag'First);
      for K in Diag'First + 1 .. Diag'Last loop
         declare
            M : constant Result := Mul (Det, Diag (K));
         begin
            if M.Kind /= Ok then
               return To_Int (M);
            end if;
            Det := M.Value;
         end;
      end loop;
      return Square_Class (Det);
   end Form_Discriminant;

   function Hasse_Invariant (Diag : Expansion.Padic_Array) return Int_Result is
      Check     : constant Int_Result := Check_Form (Diag);
      Invariant : I128 := 1;
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      for I in Diag'Range loop
         for J in I + 1 .. Diag'Last loop
            declare
               H : constant Int_Result := Hilbert_Symbol (Diag (I), Diag (J));
            begin
               if H.Kind /= Ok then
                  return H;
               end if;
               Invariant := Invariant * H.Value;
            end;
         end loop;
      end loop;
      return I_Ok (Invariant);
   end Hasse_Invariant;

   function Hilbert_Symbol (A, B : Padic) return Int_Result is
      P   : constant U64 := A.Prime;
      Al  : constant U32 := U32 (abs (A.Valuation) mod 2);
      Be  : constant U32 := U32 (abs (B.Valuation) mod 2);
      U   : constant U64 := A.Unit;
      V   : constant U64 := B.Unit;
      Sum : U32;
   begin
      if B.Prime /= P then
         return I_Bad ("b", "must have the same prime as a");
      elsif A.Unit = 0 or else B.Unit = 0 then
         return I_No ("the Hilbert symbol of a zero is undefined");
      end if;
      if P = 2 then
         if A.Precision < 3 or else B.Precision < 3 then
            return I_No (Low_Precision);
         end if;
         Sum :=
           U32 ((U mod 4) / 2 * ((V mod 4) / 2))
           + Al * Bit (V mod 8 in 3 | 5)
           + Be * Bit (U mod 8 in 3 | 5);
      else
         Sum :=
           Al
           * Be
           * U32 (((P - 1) / 2) mod 2)
           + Be * Bit (not Odd_Residue (U, P))
           + Al * Bit (not Odd_Residue (V, P));
      end if;
      return I_Ok (if Sum mod 2 = 1 then -1 else 1);
   end Hilbert_Symbol;

   function Is_Isotropic (Diag : Expansion.Padic_Array) return Bool_Result is
      Check     : constant Int_Result := Check_Form (Diag);
      First     : Padic;
      Minus_One : Padic;
   begin
      if Check.Kind /= Ok then
         return To_Bool (Check);
      elsif Diag'Length = 1 or else Diag'Length >= 5 then
         return B_Ok (Diag'Length >= 5);
      end if;
      First := Diag (Diag'First);
      Minus_One := Neg ((First.Prime, 0, 1, First.Precision));
      declare
         D : constant Int_Result := Form_Discriminant (Diag);
         E : constant Int_Result := Hasse_Invariant (Diag);
         C : constant Int_Result := Square_Class (Minus_One);
         H : constant Int_Result := Hilbert_Symbol (Minus_One, Minus_One);
      begin
         if D.Kind /= Ok then
            return To_Bool (D);
         elsif E.Kind /= Ok then
            return To_Bool (E);
         elsif Diag'Length = 2 then
            return
              (if C.Kind /= Ok then To_Bool (C) else B_Ok (D.Value = C.Value));
         elsif Diag'Length = 3 then
            return Isotropic_3 (First, D.Value, E.Value);
         end if;
         return
           (if H.Kind /= Ok
            then To_Bool (H)
            else B_Ok (D.Value /= 1 or else E.Value = H.Value));
      end;
   end Is_Isotropic;

   function Is_Square (X : Padic) return Bool_Result is
   begin
      if X.Unit = 0 then
         return B_Ok (True);
      elsif X.Valuation mod 2 /= 0 then
         return B_Ok (False);
      elsif X.Prime = 2 then
         if X.Precision < 3 then
            return B_No (Low_Precision);
         end if;
         return B_Ok (X.Unit mod 8 = 1);
      end if;
      return B_Ok (Odd_Residue (X.Unit, X.Prime));
   end Is_Square;

   --  Dimension 3: -1 and -d give Hilbert symbol eps.
   function Isotropic_3 (First : Padic; D, Eps : I128) return Bool_Result is
      Minus_One : constant Padic := Neg ((First.Prime, 0, 1, First.Precision));
      Back      : constant Result :=
        Convert.From_Rational (First.Prime, -D, 1, First.Precision);
   begin
      if Back.Kind /= Ok then
         return To_Bool (To_Int (Back));
      end if;
      declare
         H : constant Int_Result := Hilbert_Symbol (Minus_One, Back.Value);
      begin
         return (if H.Kind /= Ok then To_Bool (H) else B_Ok (H.Value = Eps));
      end;
   end Isotropic_3;

   function Least_Non_Residue (P : U64) return U64 is
      N : U64 := 2;
   begin
      while Odd_Residue (N, P) loop
         N := N + 1;
      end loop;
      return N;
   end Least_Non_Residue;

   function Sqrt (X : Padic) return Result is
      Sq : constant Bool_Result := Is_Square (X);
      A  : constant Interfaces.Integer_32 := X.Valuation;
      Y  : U64 := 1;
      M  : U64;
   begin
      if Sq.Kind /= Ok then
         return No_Val (Sq.Reason);
      elsif X.Unit = 0 then
         return
           (Ok, 0, 0, (X.Prime, (A - A mod 2) / 2 + A mod 2, 0, 0), "", "");
      elsif not Sq.Value then
         return No_Val ("the value is not a square");
      elsif X.Prime /= 2 then
         return Sqrt_Odd (X);
      end if;
      for K in 3 .. X.Precision - 1 loop
         M := Pow2 (Natural (K) + 1);
         if Mulmod (Y, Y, M) /= X.Unit mod M then
            Y := Y + Pow2 (Natural (K) - 1);
         end if;
      end loop;
      return Normalize (2, Interfaces.Integer_64 (A / 2), Y, X.Precision - 1);
   end Sqrt;

   --  Newton y <- (y + u / y) / 2 modulo p^r, then the root choice.
   function Sqrt_Odd (X : Padic) return Result is
      P     : constant U64 := X.Prime;
      R     : constant U32 := X.Precision;
      M     : constant U64 := Modulus (P, R);
      Y     : U64 := Tonelli (X.Unit mod P, P);
      Known : U32 := 1;
   begin
      if M = 0 then
         return No_Val ("modulus exceeds the limit");
      end if;
      while Known < R loop
         declare
            Inv : constant Result := Inverse ((P, 0, Y, R));
         begin
            if Inv.Kind /= Ok then
               return No_Val ("root is not a unit");
            end if;
            Y :=
              Mulmod
                ((Y + Mulmod (X.Unit, Inv.Value.Unit, M)) mod M, M / 2 + 1, M);
            Known := Known * 2;
         end;
      end loop;
      if Y mod P > (P - 1) / 2 then
         Y := M - Y;
      end if;
      return Normalize (P, Interfaces.Integer_64 (X.Valuation / 2), Y, R);
   end Sqrt_Odd;

   function Square_Class (X : Padic) return Int_Result is
      P      : constant U64 := X.Prime;
      Class  : I128;
      Factor : I128 := I128 (P);
   begin
      if X.Unit = 0 then
         return I_No ("a zero has no square class");
      elsif P = 2 then
         if X.Precision < 3 then
            return I_No (Low_Precision);
         end if;
         Factor := 2;
         Class :=
           (case X.Unit mod 8 is
              when 1      => 1,
              when 3      => -5,
              when 5      => 5,
              when others => -1);
      else
         Class :=
           (if Odd_Residue (X.Unit, P)
            then 1
            else I128 (Least_Non_Residue (P)));
      end if;
      return I_Ok (if X.Valuation mod 2 /= 0 then Class * Factor else Class);
   end Square_Class;

   function Teichmuller (P, A : U64; Prec : U32) return Result is
      M : U64;
      T : U64 := A;
   begin
      if not Is_Prime (P) then
         return Bad ("p", "must be a prime");
      elsif A >= P then
         return Bad ("a", "must be below p");
      end if;
      M := Modulus (P, Prec);
      if Prec = 0 or else M = 0 then
         return Bad ("prec", "must be at least 1 with p^prec <= 2^62");
      end if;
      for K in 2 .. Prec loop
         T := Powmod (T, P, M);
      end loop;
      return Normalize (P, 0, T, Prec);
   end Teichmuller;

   --  Tonelli-Shanks for a nonzero square u modulo an odd prime p.
   function Tonelli (U, P : U64) return U64 is
      S                 : Natural := 0;
      Q                 : U64 := P - 1;
      Z                 : U64 := 2;
      C, Y, T, B, Power : U64;
      I                 : Natural;
   begin
      while Q mod 2 = 0 loop
         Q := Q / 2;
         S := S + 1;
      end loop;
      while Powmod (Z, (P - 1) / 2, P) /= P - 1 loop
         Z := Z + 1;
      end loop;
      C := Powmod (Z, Q, P);
      Y := Powmod (U, (Q + 1) / 2, P);
      T := Powmod (U, Q, P);
      while T /= 1 loop
         I := 0;
         Power := T;
         while Power /= 1 loop
            Power := Mulmod (Power, Power, P);
            I := I + 1;
         end loop;
         B := Powmod (C, Pow2 (S - I - 1), P);
         Y := Mulmod (Y, B, P);
         C := Mulmod (B, B, P);
         T := Mulmod (T, C, P);
         S := I;
      end loop;
      return Y;
   end Tonelli;

end Ricemath_Padic.Roots;
