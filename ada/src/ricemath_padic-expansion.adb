with Ricemath_Padic.Arith;

package body Ricemath_Padic.Expansion
  with SPARK_Mode => On
is
   use type Convert.Integer_128;
   use type Interfaces.Unsigned_32;
   subtype U64 is Interfaces.Unsigned_64;
   subtype I64 is Interfaces.Integer_64;
   use type I64;
   function Bad (Name, Reason : String) return Result;
   function Fail (Reason : String) return Rational_Result;
   function Sqrt (N : U64) return U64;
   function Scale (X : Padic; R, T : Integer_128) return Rational_Result;
   procedure Transform
     (Input   : Padic_Array;
      Output  : in out Padic_Array;
      Inverse : Boolean;
      Name    : String;
      Status  : out Count_Result);
   function Bad (Name, Reason : String) return Result
   is (Invalid_Input,
       Name'Length,
       Reason'Length,
       (others => <>),
       Name,
       Reason);

   procedure Digits_Of
     (X : Padic; Output : in out Digit_Array; Status : out Count_Result)
   is
      Count : constant Natural := Natural (X.Precision);
      U     : U64 := X.Unit;
   begin
      if Output'Length < Count then
         Status :=
           (Invalid_Input, 3, 26, 0, "out", "must hold all known digits");
         return;
      end if;
      for K in 1 .. Count loop
         Output (Output'First + (K - 1)) := U mod X.Prime;
         U := U / X.Prime;
      end loop;
      Status := (Ok, 0, 0, Count, "", "");
      return;
   end Digits_Of;

   function Fail (Reason : String) return Rational_Result
   is (No_Value, 0, Reason'Length, 0, 1, "", Reason);

   function From_Digits
     (P : U64; Val : Interfaces.Integer_32; D : Digit_Array) return Result
   is
      Check  : constant Result := Convert.From_Integer (P, 0, 1);
      M      : U64 := 1;
      U      : U64 := 0;
      Reason : constant String :=
        "must be nonempty, below p, with p^len <= 2^62";
   begin
      if Check.Kind = Invalid_Input and then Check.Name = "p" then
         return Check;
      elsif Val < -Max_Valuation or else Val > Max_Valuation then
         return Bad ("val", "must be within +-MAX_VALUATION");
      elsif D'Length = 0 then
         return Bad ("digits", Reason);
      end if;
      for Digit of D loop
         if Digit >= P or else P > Max_Modulus / M then
            return Bad ("digits", Reason);
         end if;
         M := M * P;
      end loop;
      for K in reverse D'Range loop
         U := U * P + D (K);
      end loop;
      declare
         R : constant Result :=
           Convert.From_Integer
             (P, Integer_128 (U), Interfaces.Unsigned_32 (D'Length));
         V : constant I64 := I64 (Val) + I64 (R.Value.Valuation);
      begin
         if abs V > I64 (Max_Valuation) then
            return
              (No_Value,
               0,
               40,
               (others => <>),
               "",
               "the valuation is outside +-MAX_VALUATION");
         end if;
         return
           (Ok,
            0,
            0,
            (R.Value
             with delta
               Valuation => Interfaces.Integer_32 (V),
               Precision =>
                 (if U = 0
                  then 0
                  else
                    Interfaces.Unsigned_32 (D'Length)
                    - Interfaces.Unsigned_32 (R.Value.Valuation))),
            "",
            "");
      end;
   end From_Digits;

   procedure Mahler_Coefficients
     (Values : Padic_Array;
      Output : in out Padic_Array;
      Status : out Count_Result) is
   begin
      Transform (Values, Output, False, "values", Status);
   end Mahler_Coefficients;

   procedure Mahler_Values
     (Coeffs : Padic_Array;
      Output : in out Padic_Array;
      Status : out Count_Result) is
   begin
      Transform (Coeffs, Output, True, "coeffs", Status);
   end Mahler_Values;

   function Scale (X : Padic; R, T : Integer_128) return Rational_Result is
      Factor : Integer_128 := 1;
      P      : constant Integer_128 := Integer_128 (X.Prime);
      Target : constant Integer_128 := (if X.Valuation >= 0 then R else T);
   begin
      for K in 1 .. abs I64 (X.Valuation) loop
         if Factor > Integer_128'Last / P then
            return Fail ("prime power does not fit i128");
         end if;
         Factor := Factor * P;
      end loop;
      if (Target > 0 and then Target > Integer_128'Last / Factor)
        or else (Target < 0 and then Target < Integer_128'First / Factor)
      then
         return
           Fail
             (if X.Valuation >= 0
              then "numerator does not fit i128"
              else "denominator does not fit i128");
      end if;
      return
        (Ok,
         0,
         0,
         (if X.Valuation >= 0 then R * Factor else R),
         (if X.Valuation < 0 then T * Factor else T),
         "",
         "");
   end Scale;

   function Sqrt (N : U64) return U64 is
      Root : U64 := N;
      Next : U64;
   begin
      if N = 0 then
         return 0;
      end if;
      loop
         Next := (Root + N / Root) / 2;
         exit when Next >= Root;
         Root := Next;
      end loop;
      return Root;
   end Sqrt;

   function To_Rational (X : Padic) return Rational_Result is
      M                                        : U64 := 1;
      Bound, Old_R, R, Old_T, T, Q, Next, A, B : Integer_128;
   begin
      if X.Unit = 0 then
         return (Ok, 0, 0, 0, 1, "", "");
      end if;
      for K in 1 .. X.Precision loop
         if X.Prime > Max_Modulus / M then
            return Fail ("modulus exceeds the supported range");
         end if;
         M := M * X.Prime;
      end loop;
      Bound := Integer_128 (Sqrt ((M - 1) / 2));
      Old_R := Integer_128 (M);
      R := Integer_128 (X.Unit);
      Old_T := 0;
      T := 1;
      while R > Bound loop
         Q := Old_R / R;
         Next := Old_R - Q * R;
         Old_R := R;
         R := Next;
         Next := Old_T - Q * T;
         Old_T := T;
         T := Next;
      end loop;
      if T < 0 then
         R := -R;
         T := -T;
      end if;
      A := abs R;
      B := T;
      while B /= 0 loop
         Next := A rem B;
         A := B;
         B := Next;
      end loop;
      if T = 0 or else T > Bound or else A /= 1 then
         return Fail ("no reduced fraction within the reconstruction bound");
      end if;
      return Scale (X, R, T);
   end To_Rational;

   procedure Transform
     (Input   : Padic_Array;
      Output  : in out Padic_Array;
      Inverse : Boolean;
      Name    : String;
      Status  : out Count_Result)
   is
      N      : constant Natural := Input'Length;
      Reason : constant String := "needs 1 to 64 values of one prime";
      J      : Natural;
   begin
      if N = 0 then
         Status :=
           (Invalid_Input, Name'Length, 20, 0, Name, "needs 1 to 64 values");
         return;
      elsif N > 64 then
         Status :=
           (Invalid_Input, Name'Length, Reason'Length, 0, Name, Reason);
         return;
      end if;
      for X of Input loop
         if X.Prime /= Input (Input'First).Prime then
            Status :=
              (Invalid_Input, Name'Length, Reason'Length, 0, Name, Reason);
            return;
         end if;
      end loop;
      if Output'Length < N then
         Status :=
           (Invalid_Input,
            3,
            35,
            0,
            "out",
            "must hold one entry per input value");
         return;
      end if;
      for K in 0 .. N - 1 loop
         Output (Output'First + K) := Input (Input'First + K);
      end loop;
      for Step in 1 .. N - 1 loop
         for Offset in 0 .. (if Inverse then Step - 1 else N - Step - 1) loop
            J :=
              Output'First
              + (if Inverse then N - Step + Offset else N - 1 - Offset);
            declare
               R : constant Result :=
                 (if Inverse
                  then Arith.Add (Output (J), Output (J - 1))
                  else Arith.Sub (Output (J), Output (J - 1)));
            begin
               if R.Kind /= Ok then
                  Status :=
                    (R.Kind,
                     R.Name_Length,
                     R.Reason_Length,
                     0,
                     R.Name,
                     R.Reason);
                  return;
               end if;
               Output (J) := R.Value;
            end;
         end loop;
      end loop;
      Status := (Ok, 0, 0, N, "", "");
      return;
   end Transform;
end Ricemath_Padic.Expansion;
