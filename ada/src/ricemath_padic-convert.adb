package body Ricemath_Padic.Convert
  with SPARK_Mode => On
is
   use type Interfaces.Unsigned_32;
   subtype U64 is Interfaces.Unsigned_64;
   subtype U32 is Interfaces.Unsigned_32;
   subtype I32 is Interfaces.Integer_32;
   type U128 is mod 2**128;
   function Bad (Name, Reason : String) return Result;
   function Mulmod (A, B, M : U64) return U64;
   function Powmod (B, E, M : U64) return U64;
   function Is_Prime (N : U64) return Boolean;
   procedure Split
     (P : U64; N : Integer_128; M : U64; V : out I32; U : out U64);
   function Bad (Name, Reason : String) return Result
   is (Invalid_Input,
       Name'Length,
       Reason'Length,
       (others => <>),
       Name,
       Reason);

   function From_Integer (P : U64; N : Integer_128; Prec : U32) return Result
   is (From_Rational (P, N, 1, Prec));

   function From_Rational
     (P : U64; Num, Den : Integer_128; Prec : U32) return Result
   is
      M      : U64 := 1;
      A, B   : I32;
      UN, UD : U64;
   begin
      if not Is_Prime (P) then
         return Bad ("p", "must be a prime");
      elsif Den = 0 then
         return Bad ("den", "must not be 0");
      end if;
      for K in 1 .. Prec loop
         if P > Max_Modulus / M then
            M := 0;
            exit;
         end if;
         M := M * P;
      end loop;
      if Prec = 0 or else M = 0 then
         return Bad ("prec", "must be at least 1 with p^prec <= 2^62");
      elsif Num = 0 then
         return (Ok, 0, 0, (P, I32 (Prec), 0, 0), "", "");
      end if;
      Split (P, Num, M, A, UN);
      Split (P, Den, M, B, UD);
      declare
         Inv : constant Result := Arith.Inverse ((P, 0, UD, Prec));
      begin
         return
           (Ok,
            0,
            0,
            (P, A - B, Mulmod (UN, Inv.Value.Unit, M), Prec),
            "",
            "");
      end;
   end From_Rational;

   function Is_Prime (N : U64) return Boolean is
      Bases : constant array (1 .. 12) of U64 :=
        [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];
      D     : U64 := N - 1;
      S     : Natural := 0;
      Y     : U64;
   begin
      if N < 2 then
         return False;
      end if;
      for B of Bases loop
         if N mod B = 0 then
            return N = B;
         end if;
      end loop;
      while D mod 2 = 0 loop
         D := D / 2;
         S := S + 1;
      end loop;
      for B of Bases loop
         Y := Powmod (B, D, N);
         if Y /= 1 and then Y /= N - 1 then
            for K in 1 .. S - 1 loop
               Y := Mulmod (Y, Y, N);
               exit when Y = N - 1;
            end loop;
            if Y /= N - 1 then
               return False;
            end if;
         end if;
      end loop;
      return True;
   end Is_Prime;

   function Mulmod (A, B, M : U64) return U64
   is (U64 ((U128 (A) * U128 (B)) mod U128 (M)));

   function Powmod (B, E, M : U64) return U64 is
      Base : U64 := B mod M;
      Exp  : U64 := E;
      Acc  : U64 := 1;
   begin
      while Exp > 0 loop
         if Exp mod 2 = 1 then
            Acc := Mulmod (Acc, Base, M);
         end if;
         Base := Mulmod (Base, Base, M);
         Exp := Exp / 2;
      end loop;
      return Acc;
   end Powmod;

   procedure Split
     (P : U64; N : Integer_128; M : U64; V : out I32; U : out U64)
   is
      Rest : U128 := (if N < 0 then U128 (-(N + 1)) + 1 else U128 (N));
   begin
      V := 0;
      while Rest mod U128 (P) = 0 loop
         Rest := Rest / U128 (P);
         V := V + 1;
      end loop;
      U := U64 (Rest mod U128 (M));
      if N < 0 then
         U := (M - U) mod M;
      end if;
   end Split;
end Ricemath_Padic.Convert;
