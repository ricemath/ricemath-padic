pragma Ada_2022;

with Ricemath_Padic.Convert;
--  Exact base-p digits, rational reconstruction and Mahler transforms.

package Ricemath_Padic.Expansion
  with SPARK_Mode => On
is
   subtype Result is Convert.Result;
   subtype Integer_128 is Convert.Integer_128;
   type Digit_Array is array (Natural range <>) of Interfaces.Unsigned_64;
   type Padic_Array is array (Natural range <>) of Padic;
   subtype Text_Length is Natural range 0 .. 128;
   type Count_Result
     (Kind                       : Status_Kind := Ok;
      Name_Length, Reason_Length : Text_Length := 0)
   is record
      Count  : Natural := 0;
      Name   : String (1 .. Name_Length);
      Reason : String (1 .. Reason_Length);
   end record;
   type Rational_Result
     (Kind                       : Status_Kind := Ok;
      Name_Length, Reason_Length : Text_Length := 0)
   is record
      Num, Den : Integer_128;
      Name     : String (1 .. Name_Length);
      Reason   : String (1 .. Reason_Length);
   end record;
   procedure Digits_Of
     (X : Padic; Output : in out Digit_Array; Status : out Count_Result);
   --  u=sum d_i*p^i, lowest first; returns r base-p digits, zero writes none.
   --  Invalid_Input out if too short. Unused output entries do not change.
   --  Ada reserves the word digits, so the Rust digits function is Digits_Of.
   function From_Digits
     (P : Interfaces.Unsigned_64; Val : Interfaces.Integer_32; D : Digit_Array)
      return Result;
   --  p^val*sum d_i*p^i, known modulo p^(val+length), in base-p digits.
   --  Invalid_Input in order p, val, digits; No_Value for normalized val
   --  bound.
   function To_Rational (X : Padic) return Rational_Result;
   --  Reconstruct a/b=u mod p^r, |a|,b<=floor(sqrt((p^r-1)/2)), scale by p^v.
   --  Units: exact fraction. No_Value for no reduced fraction or i128
   --  overflow.
   procedure Mahler_Coefficients
     (Values : Padic_Array;
      Output : in out Padic_Array;
      Status : out Count_Result);
   --  a_k=Delta^k f(0), for 1 to 64 samples of one prime.
   --  Differences keep min absolute precision, in base-p digits.
   --  Invalid_Input values then out; arithmetic No_Value is passed through.
   procedure Mahler_Values
     (Coeffs : Padic_Array;
      Output : in out Padic_Array;
      Status : out Count_Result);
   --  f(j)=sum C(j,k)*a_k, for 1 to 64 coefficients of one prime.
   --  Sums keep min absolute precision, in base-p digits.
   --  Invalid_Input coeffs then out; arithmetic No_Value is passed through.
end Ricemath_Padic.Expansion;
