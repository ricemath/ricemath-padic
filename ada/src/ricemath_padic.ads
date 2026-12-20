pragma Ada_2022;

with Interfaces;

--  p-adic arithmetic with exact results.
--  Port of the Rust crate ricemath-padic.
--  Errors are values, not exceptions.

package Ricemath_Padic
  with SPARK_Mode => On, Pure
is
   use type Interfaces.Unsigned_64;
   use type Interfaces.Integer_32;

   Version : constant String := "0.1.2";
   --  The version of Cargo.toml.

   Max_Modulus : constant Interfaces.Unsigned_64 := 2**62;
   --  The largest modulus p^prec.

   Max_Valuation : constant Interfaces.Integer_32 := 2**30;
   --  The largest valuation.

   type Padic is record
      Prime     : Interfaces.Unsigned_64 := 2;
      Valuation : Interfaces.Integer_32 := 0;
      Unit      : Interfaces.Unsigned_64 := 0;
      Precision : Interfaces.Unsigned_32 := 1;
   end record;
   --  A p-adic number: p^Valuation * Unit, known modulo p^Precision.

   type Status_Kind is (Ok, Invalid_Input, No_Value);
   --  Ok is no error. The other kinds are the variants of the Rust Error.

   subtype Text_Length is Natural range 0 .. 1_000;
   --  A bound for the texts of an error. It keeps the text sums in range.

   type Error
     (Kind          : Status_Kind;
      Name_Length   : Text_Length;
      Reason_Length : Text_Length)
   is record
      Name   : String (1 .. Name_Length);
      Reason : String (1 .. Reason_Length);
   end record;
   --  Name is empty for the kinds Ok and No_Value; Reason is empty for Ok.

   Ok_Value : constant Error := (Ok, 0, 0, "", "");

   function Invalid (Name : String; Reason : String) return Error
   is (Invalid_Input, Name'Length, Reason'Length, Name, Reason)
   with
     Pre =>
       Name'First = 1
       and then Reason'First = 1
       and then Name'Last <= 1_000
       and then Reason'Last <= 1_000;
   --  The error Invalid_Input of the argument Name.

   function No_Value_Error (Reason : String) return Error
   is (No_Value, 0, Reason'Length, "", Reason)
   with Pre => Reason'First = 1 and then Reason'Last <= 1_000;
   --  The error No_Value.

   function Error_Text (E : Error) return String
   is (case E.Kind is
         when Ok            => "",
         when Invalid_Input => "invalid input " & E.Name & ": " & E.Reason,
         when No_Value      => "no value: " & E.Reason)
   with Post => Error_Text'Result'First = 1;
   --  The Rust Display text of the error.

end Ricemath_Padic;
