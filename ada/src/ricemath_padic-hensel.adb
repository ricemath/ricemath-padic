pragma Ada_2022;

package body Ricemath_Padic.Hensel
  with SPARK_Mode => Off
is
   use type Interfaces.Unsigned_32;
   use type Interfaces.Integer_64;
   use Arith;
   subtype U64 is Interfaces.Unsigned_64;
   subtype U32 is Interfaces.Unsigned_32;
   type Reduced_Array is array (0 .. Max_Coefficients - 1) of U64;
   type Pair is record
      Value, Derivative : U64;
   end record;

   function Inv_Mod (A, M : U64) return U64;
   function Evaluate (C : Reduced_Array; X, M : U64) return Pair;
   function Is_Prime (N : U64) return Boolean;
   function Lift
     (P : U64; C : Reduced_Array; A0 : U64; Prec : U32; M : U64) return Result;
   function Reduce (Coeffs : Coefficient_Array; M : U64) return Reduced_Array;
   function Residue (C : Interfaces.Integer_64; M : U64) return U64;

   function No_Val (Reason : String) return Result
   is (No_Value, 0, Reason'Length, (others => <>), "", Reason);

   function Fail
     (Kind : Status_Kind; Name, Reason : String) return Count_Result
   is (Kind, Name'Length, Reason'Length, 0, Name, Reason);

   function Residue (C : Interfaces.Integer_64; M : U64) return U64
   is (if C >= 0
       then U64 (C) mod M
       else (M - (U64 (-(C + 1)) + 1) mod M) mod M);

   --  Simultaneous Horner recurrences for f(x) and f'(x) modulo M.
   function All_Zero (C : Reduced_Array; P : U64) return Boolean
   is (for all V of C => V mod P = 0);

   function Check_Trial (P : U64) return Count_Result
   is (if not Is_Prime (P)
       then Fail (Invalid_Input, "p", "must be a prime")
       elsif P > Max_Trial_Prime
       then Fail (Invalid_Input, "p", "must be at most 2^20")
       else Count_Result'(Kind => Ok, others => <>));

   function Check_Coeffs (Coeffs : Coefficient_Array) return Count_Result
   is (if Coeffs'Length < 1 or else Coeffs'Length > Max_Coefficients
       then Fail (Invalid_Input, "coeffs", "must contain 1 to 33 coefficients")
       else Count_Result'(Kind => Ok, others => <>));

   Out_Text : constant String := "must have room for the degree";

   function Bad_Prec return Result
   is (Arith.Bad ("prec", "must be at least 1 with p^prec <= 2^62"));
   procedure Check_Zp_Input
     (P          : U64;
      Coeffs     : Coefficient_Array;
      Prec       : U32;
      Out_Length : Natural;
      M          : out U64;
      Status     : out Count_Result)
   is
   begin
      M := 0;
      goto Skip;
      <<Skip>> null;
      Status := Check_Trial (P);
      if Status.Kind /= Ok then
         return;
      end if;
      Status := Check_Coeffs (Coeffs);
      if Status.Kind /= Ok then
         return;
      end if;
      M := Modulus (P, Prec);
      if Prec = 0 or else M = 0 then
         Status :=
           Fail
             (Invalid_Input, "prec", "must be at least 1 with p^prec <= 2^62");
         return;
      end if;
      if Out_Length < Coeffs'Length - 1 then
         Status := Fail (Invalid_Input, "out", Out_Text);
         return;
      end if;
      if All_Zero (Reduce (Coeffs, P), P) then
         Status := Fail (No_Value, "", "every residue is a root");
         return;
      end if;
      Status := (Ok, 0, 0, 0, "", "");
   end Check_Zp_Input;

   --  Valuation d of f'(a0): modulo the largest p^n <= 2^62, else exact.
   procedure Derivative_Valuation
     (P      : U64;
      Coeffs : Coefficient_Array;
      A0     : U64;
      D      : out U32;
      Ok     : out Boolean)
   is
      type Wide is new Long_Long_Long_Integer;
      Limit : constant U64 := 2**62;
      Big   : U64 := 1;
   begin
      D := 0;
      Ok := False;
      while Big <= Limit / P loop
         Big := Big * P;
      end loop;
      declare
         Der : U64 :=
           Evaluate (Reduce (Coeffs, Big), A0 mod Big, Big).Derivative;
      begin
         if Der /= 0 then
            while Der mod P = 0 loop
               Der := Der / P;
               D := D + 1;
            end loop;
            Ok := True;
            return;
         end if;
      end;
      declare
         Value, Der : Wide := 0;
         Count      : Natural := 0;
      begin
         for C of reverse Coeffs loop
            Der := Der * Wide (A0) + Value;
            Value := Value * Wide (A0) + Wide (C);
         end loop;
         if Der = 0 then
            return;
         end if;
         Der := abs Der;
         while Der mod Wide (P) = 0 loop
            Der := Der / Wide (P);
            Count := Count + 1;
         end loop;
         D := U32 (Count);
         Ok := True;
      exception
         when Constraint_Error =>
            Ok := False;
      end;
   end Derivative_Valuation;

   --  True when p^n divides v (v = 0 is divisible), by repeated division.
   function Divisible_By_Power (V, P : U64; N : Natural) return Boolean is
      Rest : U64 := V;
   begin
      if Rest = 0 then
         return True;
      end if;
      for I in 1 .. N loop
         if Rest mod P /= 0 then
            return False;
         end if;
         Rest := Rest / P;
      end loop;
      return True;
   end Divisible_By_Power;

   --  Newton lift of the simple root A0 modulo M = p^prec.
   function Evaluate (C : Reduced_Array; X, M : U64) return Pair is
      Value, Derivative : U64 := 0;
   begin
      for K in reverse C'Range loop
         Derivative := (Mulmod (Derivative, X, M) + Value) mod M;
         Value := (Mulmod (Value, X, M) + C (K)) mod M;
      end loop;
      return (Value, Derivative);
   end Evaluate;

   function Hensel_Lift
     (P : U64; Coeffs : Coefficient_Array; A0 : U64; Prec : U32) return Result
   is
      M : U64;
   begin
      if not Is_Prime (P) then
         return Arith.Bad ("p", "must be a prime");
      elsif Coeffs'Length < 1 or else Coeffs'Length > Max_Coefficients then
         return Arith.Bad ("coeffs", "must contain 1 to 33 coefficients");
      elsif A0 >= P then
         return Arith.Bad ("a0", "must be below p");
      end if;
      M := Modulus (P, Prec);
      if Prec = 0 or else M = 0 then
         return Bad_Prec;
      end if;
      return Lift (P, Reduce (Coeffs, M), A0, Prec, M);
   end Hensel_Lift;

   function Hensel_Lift_General
     (P : U64; Coeffs : Coefficient_Array; A0 : U64; K : U32; Prec : U32)
      return Result
   is
      Bound, Out_M, M, Divisor, Quot, Root : U64;
      D, Digits_Done                       : U32;
      Found                                : Boolean;
   begin
      if not Is_Prime (P) then
         return Arith.Bad ("p", "must be a prime");
      elsif Coeffs'Length < 1 or else Coeffs'Length > Max_Coefficients then
         return Arith.Bad ("coeffs", "must contain 1 to 33 coefficients");
      end if;
      Bound := Modulus (P, K);
      if Bound = 0 then
         return Arith.Bad ("k", "p^k must be at most 2^62");
      elsif A0 >= Bound then
         return Arith.Bad ("a0", "must be below p^k");
      end if;
      Out_M := Modulus (P, Prec);
      if Prec = 0 or else Out_M = 0 then
         return Bad_Prec;
      end if;
      Derivative_Valuation (P, Coeffs, A0, D, Found);
      if not Found then
         return No_Val ("derivative valuation is not available");
      end if;
      M := (if D > 62 then 0 else Modulus (P, Prec + 2 * D));
      if M = 0 then
         return Bad_Prec;
      end if;
      Divisor := Modulus (P, D);
      if Divisor = 0 then
         return No_Val ("valuation overflow");
      end if;
      declare
         C : constant Reduced_Array := Reduce (Coeffs, M);
      begin
         if Evaluate (C, A0 mod M, M).Value mod (Divisor * Divisor * P) /= 0
         then
            return No_Val ("general Hensel condition e > 2d is not satisfied");
         end if;
         Quot := M / Divisor;
         Root := A0 mod Quot;
         Digits_Done := D + 1;
         while Digits_Done < Prec + D loop
            declare
               E   : constant Pair := Evaluate (C, Root, M);
               Inv : constant U64 := Inv_Mod (E.Derivative / Divisor, Quot);
            begin
               if Inv = 0 then
                  return No_Val ("divided derivative is not invertible");
               end if;
               Root :=
                 (Root + Quot - Mulmod (E.Value / Divisor, Inv, Quot))
                 mod Quot;
               Digits_Done := 2 * Digits_Done - D;
            end;
         end loop;
      end;
      return Normalize (P, 0, Root mod Out_M, Prec);
   end Hensel_Lift_General;

   function Inv_Mod (A, M : U64) return U64 is
      --  Extended Euclid; 0 when A has no inverse modulo M.
      R0 : U64 := M;
      R1 : U64 := A mod M;
      T0 : U64 := 0;
      T1 : U64 := 1 mod M;
   begin
      while R1 /= 0 loop
         declare
            Next : constant U64 := (T0 + M - Mulmod (R0 / R1, T1, M)) mod M;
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

   function Lift
     (P : U64; C : Reduced_Array; A0 : U64; Prec : U32; M : U64) return Result
   is
      Start       : constant Pair := Evaluate (C, A0, P);
      Root        : U64 := A0;
      Digits_Done : U32 := 1;
   begin
      if Start.Value /= 0 or else Start.Derivative = 0 then
         return No_Val ("a0 must be a simple root modulo p");
      end if;
      while Digits_Done < Prec loop
         declare
            E   : constant Pair := Evaluate (C, Root, M);
            Inv : constant U64 := Inv_Mod (E.Derivative, M);
         begin
            if Inv = 0 then
               return No_Val ("derivative is not invertible");
            end if;
            Root := (Root + M - Mulmod (E.Value, Inv, M)) mod M;
            Digits_Done :=
              (if Digits_Done > U32'Last / 2 then Prec else Digits_Done * 2);
         end;
      end loop;
      return Normalize (P, 0, Root, Prec);
   end Lift;

   procedure Newton_Polygon
     (P      : U64;
      Coeffs : Coefficient_Array;
      Output : in out Vertex_Array;
      Status : out Count_Result)
   is
      Count : Natural := 0;
      Index : U32 := 0;

      function Turn (A, B, C : Vertex) return Interfaces.Integer_64
      is ((Interfaces.Integer_64 (B.Index) - Interfaces.Integer_64 (A.Index))
          * (Interfaces.Integer_64 (C.Valuation)
             - Interfaces.Integer_64 (A.Valuation))
          - (Interfaces.Integer_64 (B.Valuation)
             - Interfaces.Integer_64 (A.Valuation))
            * (Interfaces.Integer_64 (C.Index)
               - Interfaces.Integer_64 (A.Index)));
   begin
      if not Is_Prime (P) then
         Status := Fail (Invalid_Input, "p", "must be a prime");
         return;
      end if;
      Status := Check_Coeffs (Coeffs);
      if Status.Kind /= Ok then
         return;
      elsif (for all C of Coeffs => C = 0) then
         Status :=
           Fail (Invalid_Input, "coeffs", "must not be identically zero");
         return;
      elsif Output'Length < Coeffs'Length then
         Status :=
           Fail (Invalid_Input, "out", "must have room for every coefficient");
         return;
      end if;
      for C of Coeffs loop
         if C /= 0 then
            declare
               Mag   : U64 := (if C < 0 then U64 (-(C + 1)) + 1 else U64 (C));
               V     : U32 := 0;
               Point : Vertex;
            begin
               while Mag mod P = 0 loop
                  Mag := Mag / P;
                  V := V + 1;
               end loop;
               Point := (Index, V);
               while Count >= 2
                 and then Turn
                            (Output (Output'First + Count - 2),
                             Output (Output'First + Count - 1),
                             Point)
                          <= 0
               loop
                  Count := Count - 1;
               end loop;
               Output (Output'First + Count) := Point;
               Count := Count + 1;
            end;
         end if;
         Index := Index + 1;
      end loop;
      Status := (Ok, 0, 0, Count, "", "");
   end Newton_Polygon;

   function Reduce (Coeffs : Coefficient_Array; M : U64) return Reduced_Array
   is
      R : Reduced_Array := [others => 0];
      K : Natural := 0;
   begin
      for C of Coeffs loop
         R (K) := Residue (C, M);
         K := K + 1;
      end loop;
      return R;
   end Reduce;

   procedure Root_Valuations
     (P      : U64;
      Coeffs : Coefficient_Array;
      Output : in out Root_Valuation_Array;
      Status : out Count_Result)
   is
      --  The capacity check of Newton_Polygon sees the caller's capacity.
      Hull  :
        Vertex_Array (0 .. Natural'Min (Output'Length, Max_Coefficients) - 1);
      Size  : Count_Result;
      Count : Natural := 0;
   begin
      Newton_Polygon (P, Coeffs, Hull, Size);
      if Size.Kind /= Ok then
         Status := Size;
         return;
      end if;
      for K in reverse 0 .. Size.Count - 2 loop
         declare
            Num     : constant Interfaces.Integer_64 :=
              Interfaces.Integer_64 (Hull (K).Valuation)
              - Interfaces.Integer_64 (Hull (K + 1).Valuation);
            Width   : constant U64 :=
              U64 (Hull (K + 1).Index - Hull (K).Index);
            Divisor : U64 := U64 (abs Num);
            Rest    : U64 := Width;
         begin
            while Rest /= 0 loop
               declare
                  T : constant U64 := Divisor mod Rest;
               begin
                  Divisor := Rest;
                  Rest := T;
               end;
            end loop;
            Output (Output'First + Count) :=
              (Num / Interfaces.Integer_64 (Divisor),
               Width / Divisor,
               U32 (Width));
            Count := Count + 1;
         end;
      end loop;
      Status := (Ok, 0, 0, Count, "", "");
   end Root_Valuations;

   procedure Roots_In_Zp
     (P      : U64;
      Coeffs : Coefficient_Array;
      Prec   : U32;
      Output : in out Expansion.Padic_Array;
      Status : out Count_Result)
   is
      type Frame is record
         Parent, Step, Digit : U64;
      end record;
      type Frame_Array is array (0 .. 188) of Frame;

      Limit   : constant U64 := 2**62;
      Big     : U64 := 1;
      Reduced : Reduced_Array;
      Stack   : Frame_Array := [others => (0, 1, 0)];
      Depth   : Natural := 0;
      Count   : Natural := 0;
      M       : U64;
   begin
      Check_Zp_Input (P, Coeffs, Prec, Output'Length, M, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      --  The largest power of p not above 2^62 is the search modulus.
      while Big <= Limit / P loop
         Big := Big * P;
      end loop;
      Reduced := Reduce (Coeffs, Big);
      loop
         if Stack (Depth).Digit = P then
            exit when Depth = 0;
            Depth := Depth - 1;
         else
            declare
               Parent : constant U64 := Stack (Depth).Parent;
               Step   : constant U64 := Stack (Depth).Step;
               Digit  : constant U64 := Stack (Depth).Digit;
               A      : constant U64 := Parent + Digit * Step;
               E      : constant Pair := Evaluate (Reduced, A, Big);
               J      : constant Natural := Depth + 1;
               D      : U32 := 0;
               Ok_D   : Boolean := False;
            begin
               Stack (Depth).Digit := Digit + 1;
               if Step > Big / P then
                  Status :=
                    Fail
                      (No_Value,
                       "",
                       "unresolved class exceeds arithmetic capacity");
                  return;
               end if;
               if E.Value mod (Step * P) = 0 then
                  if E.Derivative = 0 and then E.Value /= 0 then
                     D := 64;
                     Ok_D := True;
                  else
                     Derivative_Valuation (P, Coeffs, A, D, Ok_D);
                     if not Ok_D then
                        Status :=
                          Fail (No_Value, "", "derivative is zero at a0");
                        return;
                     end if;
                  end if;
                  if J > Natural (D) then
                     --  With d < j the derivative valuation is constant on
                     --  the class: a root lies here when e >= j + d.
                     if not Divisible_By_Power (E.Value, P, J + Natural (D))
                     then
                        null;
                     else
                        if Count >= Output'Length then
                           Status := Fail (Invalid_Input, "out", "too short");
                           return;
                        end if;
                        declare
                           L : constant Result :=
                             Hensel_Lift_General (P, Coeffs, A, U32 (J), Prec);
                        begin
                           if L.Kind /= Ok then
                              Status := Fail (L.Kind, L.Name, L.Reason);
                              return;
                           end if;
                           Output (Output'First + Count) := L.Value;
                        end;
                        Count := Count + 1;
                     end if;
                  else
                     if U64 (J) >= 2 * U64 (Prec) + 64 then
                        Status :=
                          Fail
                            (No_Value, "", "class unresolved at depth limit");
                        return;
                     end if;
                     if Depth + 1 > 188 then
                        Status := Fail (No_Value, "", "depth limit");
                        return;
                     end if;
                     Depth := Depth + 1;
                     Stack (Depth) := (A, Step * P, 0);
                  end if;
               end if;
            end;
         end if;
      end loop;
      Status := (Ok, 0, 0, Count, "", "");
   end Roots_In_Zp;

   procedure Roots_Mod_P
     (P      : U64;
      Coeffs : Coefficient_Array;
      Output : in out Root_Array;
      Status : out Count_Result)
   is
      Reduced : Reduced_Array;
      Count   : Natural := 0;
   begin
      Status := Check_Trial (P);
      if Status.Kind /= Ok then
         return;
      end if;
      Status := Check_Coeffs (Coeffs);
      if Status.Kind /= Ok then
         return;
      end if;
      if Output'Length < Coeffs'Length - 1 then
         Status := Fail (Invalid_Input, "out", Out_Text);
         return;
      end if;
      Reduced := Reduce (Coeffs, P);
      if All_Zero (Reduced, P) then
         Status := Fail (No_Value, "", "every residue is a root");
         return;
      end if;
      for T in 0 .. P - 1 loop
         if Evaluate (Reduced, T, P).Value = 0 then
            if Count >= Output'Length then
               Status := Fail (Invalid_Input, "out", "too short");
               return;
            end if;
            Output (Output'First + Count) := T;
            Count := Count + 1;
         end if;
      end loop;
      Status := (Ok, 0, 0, Count, "", "");
   end Roots_Mod_P;

   procedure Simple_Roots
     (P      : U64;
      Coeffs : Coefficient_Array;
      Prec   : U32;
      Output : in out Expansion.Padic_Array;
      Status : out Count_Result)
   is
      Reduced : Reduced_Array;
      Count   : Natural := 0;
      M       : U64;
   begin
      Status := Check_Trial (P);
      if Status.Kind /= Ok then
         return;
      end if;
      Status := Check_Coeffs (Coeffs);
      if Status.Kind /= Ok then
         return;
      end if;
      M := Modulus (P, Prec);
      if Prec = 0 or else M = 0 then
         Status :=
           Fail
             (Invalid_Input, "prec", "must be at least 1 with p^prec <= 2^62");
         return;
      end if;
      if Output'Length < Coeffs'Length - 1 then
         Status := Fail (Invalid_Input, "out", Out_Text);
         return;
      end if;
      Reduced := Reduce (Coeffs, M);
      if All_Zero (Reduced, P) then
         Status := Fail (No_Value, "", "every residue is a root");
         return;
      end if;
      for T in 0 .. P - 1 loop
         declare
            E : constant Pair := Evaluate (Reduced, T, P);
         begin
            if E.Value = 0 and then E.Derivative /= 0 then
               if Count >= Output'Length then
                  Status := Fail (Invalid_Input, "out", "too short");
                  return;
               end if;
               declare
                  L : constant Result := Lift (P, Reduced, T, Prec, M);
               begin
                  if L.Kind /= Ok then
                     Status := Fail (L.Kind, L.Name, L.Reason);
                     return;
                  end if;
                  Output (Output'First + Count) := L.Value;
               end;
               Count := Count + 1;
            end if;
         end;
      end loop;
      Status := (Ok, 0, 0, Count, "", "");
   end Simple_Roots;

end Ricemath_Padic.Hensel;
