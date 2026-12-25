pragma Ada_2022;

with Ricemath_Padic.Convert;
with Ricemath_Padic.Valuation;

package body Ricemath_Padic.Gamma
  with SPARK_Mode => Off
is
   use type Interfaces.Unsigned_32;
   use type Valuation.Integer_128;

   subtype U64 is Interfaces.Unsigned_64;
   subtype U32 is Interfaces.Unsigned_32;

   Limit : constant U64 := 2**20;

   --  Helpers are declared first so that the public bodies can sort after
   --  them; each helper body is below the public bodies.
   function Modulus_Of (P : U64; Prec : U32) return U64;
   function No_Val (Reason : String) return Result;
   function Reject (Name, Reason : String) return Result;
   function Unit_Of (P, N, M : U64) return U64;

   function Binomial_Padic
     (P, N, K : U64; Prec : U32) return Result
   is
      Num : constant Result := Factorial_Unit (P, N, Prec);
   begin
      if Num.Kind /= Ok then
         return Num;
      end if;
      if K > N then
         return Reject ("k", "must be at most n");
      end if;
      declare
         M   : constant U64 := Modulus_Of (P, Prec);
         V   : constant Valuation.Result :=
           Valuation.Binomial_Valuation (P, N, K);
         FK  : constant Result := Factorial_Unit (P, K, Prec);
         FNK : constant Result := Factorial_Unit (P, N - K, Prec);
         Den : constant U64 :=
           Arith.Mulmod (FK.Value.Unit, FNK.Value.Unit, M);
         Inv : constant Result :=
           Arith.Inverse
             ((Prime => P, Valuation => 0, Unit => Den, Precision => Prec));
      begin
         if V.Kind /= Ok then
            return No_Val ("binomial valuation failed");
         end if;
         if V.Value > 2**30 then
            return No_Val ("binomial valuation exceeds 2^30");
         end if;
         if Inv.Kind /= Ok then
            return No_Val ("factorial unit has no inverse");
         end if;
         return Arith.Normalize
           (P,
            Interfaces.Integer_64 (V.Value),
            Arith.Mulmod (Num.Value.Unit, Inv.Value.Unit, M),
            Prec);
      end;
   end Binomial_Padic;

   function Factorial_Padic
     (P, N : U64; Prec : U32) return Result
   is
      U : constant Result := Factorial_Unit (P, N, Prec);
   begin
      if U.Kind /= Ok then
         return U;
      end if;
      declare
         V : constant Valuation.Result :=
           Valuation.Factorial_Valuation (P, N);
      begin
         if V.Kind /= Ok then
            return No_Val ("factorial valuation failed");
         end if;
         if V.Value > 2**30 then
            return No_Val ("factorial valuation exceeds 2^30");
         end if;
         return Arith.Normalize
           (P, Interfaces.Integer_64 (V.Value), U.Value.Unit, Prec);
      end;
   end Factorial_Padic;

   function Factorial_Unit
     (P, N : U64; Prec : U32) return Result
   is
      M : U64;
   begin
      if not Convert.Is_Prime (P) then
         return Reject ("p", "must be prime");
      end if;
      if P > Limit then
         return Reject ("p", "must be at most 2^20");
      end if;
      M := Modulus_Of (P, Prec);
      if M = 0 then
         return Reject ("prec", "must be positive with p^prec <= 2^20");
      end if;
      return Arith.Normalize (P, 0, Unit_Of (P, N, M), Prec);
   end Factorial_Unit;

   --  p^prec, or 0 when prec is zero or p^prec is above 2^20.
   function Modulus_Of (P : U64; Prec : U32) return U64 is
      M : U64 := 1;
   begin
      if Prec < 1 then
         return 0;
      end if;
      for I in 1 .. Prec loop
         if M > Limit / P then
            return 0;
         end if;
         M := M * P;
      end loop;
      return (if M <= Limit then M else 0);
   end Modulus_Of;

   function No_Val (Reason : String) return Result
   is (Kind          => No_Value,
       Name_Length   => 0,
       Reason_Length => Reason'Length,
       Value         =>
         (Prime => 2, Valuation => 0, Unit => 0, Precision => 1),
       Name          => "",
       Reason        => Reason);

   function Reject (Name, Reason : String) return Result
   is (Arith.Bad (Name, Reason));

   --  Unit part of n! modulo m, with m = p^prec (the rule of src/gamma.rs).
   --  Full blocks of m integers have product block mod m, so
   --  n! / p^v = prod over k of block^(n_k / m) * P(n_k mod m), where
   --  n_k = n / p^k and P(r) = prod of j <= r with p not dividing j.
   function Unit_Of (P, N, M : U64) return U64 is
      Block : constant U64 := (if P /= 2 or else M = 4 then M - 1 else 1);
      Unit  : U64 := 1;
      Rest  : U64 := N;
   begin
      while Rest > 0 loop
         declare
            R       : constant U64 := Rest mod M;
            Partial : U64 := 1;
         begin
            Unit := Arith.Mulmod (Unit, Arith.Powmod (Block, Rest / M, M), M);
            for J in 1 .. R loop
               if J mod P /= 0 then
                  Partial := Arith.Mulmod (Partial, J, M);
               end if;
            end loop;
            Unit := Arith.Mulmod (Unit, Partial, M);
         end;
         Rest := Rest / P;
      end loop;
      return Unit;
   end Unit_Of;

end Ricemath_Padic.Gamma;
