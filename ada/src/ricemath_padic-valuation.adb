pragma Ada_2022;

package body Ricemath_Padic.Valuation
  with SPARK_Mode => On
is
   subtype U64 is Interfaces.Unsigned_64;

   --  A value of 128 bits holds at most 127 factors of a number above 1.
   function Count (P : U64; N : Integer_128) return Integer_128
   with Pre => P >= 2, Post => Count'Result in 0 .. 128;
   --  Each of the at most 64 terms is at most 2**64 - 1.
   function Legendre (P, N : U64) return Integer_128
   with Pre => P >= 2, Post => Legendre'Result in 0 .. 2**70;
   function Magnitude (N : Integer_128) return Unsigned_128;

   function Bad (E : Error) return Result
   is (E.Kind, E.Name_Length, E.Reason_Length, 0, E.Name, E.Reason);

   function Binomial_Valuation (P, N, K : U64) return Result is
   begin
      if not Convert.Is_Prime (P) then
         return Bad (Invalid ("p", "must be a prime"));
      elsif K > N then
         return Bad (No_Value_Error ("C(n, k) = 0 for k > n"));
      end if;
      return
        (Ok,
         0,
         0,
         Legendre (P, N) - Legendre (P, K) - Legendre (P, N - K),
         "",
         "");
   end Binomial_Valuation;

   function Count (P : U64; N : Integer_128) return Integer_128 is
      Rest : Unsigned_128 := Magnitude (N);
   begin
      for V in Integer_128 range 0 .. 127 loop
         if Rest mod Unsigned_128 (P) /= 0 then
            return V;
         end if;
         Rest := Rest / Unsigned_128 (P);
      end loop;
      return 128;
   end Count;

   function Factorial_Valuation (P, N : U64) return Result is
   begin
      if not Convert.Is_Prime (P) then
         return Bad (Invalid ("p", "must be a prime"));
      end if;
      return (Ok, 0, 0, Legendre (P, N), "", "");
   end Factorial_Valuation;

   function Legendre (P, N : U64) return Integer_128 is
      Total : Integer_128 := 0;
      Rest  : U64 := N;
   begin
      --  floor (floor (n / p) / p) is floor (n / p**2), so no power is needed.
      for Term in Integer_128 range 1 .. 64 loop
         pragma Loop_Invariant (Total in 0 .. (Term - 1) * 2**64);
         Rest := Rest / P;
         exit when Rest = 0;
         Total := Total + Integer_128 (Rest);
      end loop;
      return Total;
   end Legendre;

   function Magnitude (N : Integer_128) return Unsigned_128
   is (if N < 0 then Unsigned_128 (-(N + 1)) + 1 else Unsigned_128 (N));

   function Padic_Abs (P : U64; Num, Den : Integer_128) return Fraction_Result
   is
      function Fail (E : Error) return Fraction_Result
      is (E.Kind, E.Name_Length, E.Reason_Length, 0, 0, E.Name, E.Reason);
      Power : Unsigned_128 := 1;
   begin
      if not Convert.Is_Prime (P) then
         return Fail (Invalid ("p", "must be a prime"));
      elsif Den = 0 then
         return Fail (Invalid ("den", "must not be 0"));
      elsif Num = 0 then
         return (Ok, 0, 0, 0, 1, "", "");
      end if;
      declare
         V : constant Result := Rational_Valuation (P, Num, Den);
      begin
         for K in Integer_128 range 1 .. abs V.Value loop
            if Power > Unsigned_128'Last / Unsigned_128 (P) then
               return Fail (No_Value_Error ("p^|v| does not fit u128"));
            end if;
            Power := Power * Unsigned_128 (P);
         end loop;
         return
           (Ok,
            0,
            0,
            (if V.Value >= 0 then 1 else Power),
            (if V.Value >= 0 then Power else 1),
            "",
            "");
      end;
   end Padic_Abs;
   function Rational_Valuation (P : U64; Num, Den : Integer_128) return Result
   is
   begin
      if not Convert.Is_Prime (P) then
         return Bad (Invalid ("p", "must be a prime"));
      elsif Den = 0 then
         return Bad (Invalid ("den", "must not be 0"));
      end if;
      declare
         V : constant Result := Valuation (P, Num);
      begin
         if V.Kind /= Ok then
            return V;
         end if;
         return (Ok, 0, 0, V.Value - Count (P, Den), "", "");
      end;
   end Rational_Valuation;

   function Valuation (P : U64; N : Integer_128) return Result is
   begin
      if not Convert.Is_Prime (P) then
         return Bad (Invalid ("p", "must be a prime"));
      elsif N = 0 then
         return Bad (No_Value_Error ("the valuation of 0 is infinite"));
      end if;
      return (Ok, 0, 0, Count (P, N), "", "");
   end Valuation;

end Ricemath_Padic.Valuation;
