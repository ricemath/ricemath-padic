with Ada.Strings.Fixed;
with Ricemath_Padic;         use Ricemath_Padic;
with Ricemath_Padic.Arith;
with Ricemath_Padic.Convert;
with Ricemath_Padic.Valuation;

package body Padic_Example is

   use Ada.Strings.Unbounded;

   function Img (N : Long_Long_Integer) return String
   is (Ada.Strings.Fixed.Trim (N'Image, Ada.Strings.Both));

   procedure Run (Output : in out Unbounded_String) is
      A : constant Convert.Result := Convert.From_Integer (2, 153, 10);
      B : constant Convert.Result := Convert.From_Integer (2, 5, 10);
      V : constant Valuation.Result := Valuation.Valuation (2, 0);
   begin
      if A.Kind = Ok and then B.Kind = Ok then
         declare
            S : constant Arith.Result := Arith.Add (A.Value, B.Value);
         begin
            Append
              (Output,
               "add: val="
               & Img (Long_Long_Integer (S.Value.Valuation))
               & " unit="
               & Img (Long_Long_Integer (S.Value.Unit))
               & " prec="
               & Img (Long_Long_Integer (S.Value.Precision))
               & ASCII.LF);
         end;
      end if;
      if V.Kind = No_Value then
         Append (Output, "no value: " & V.Reason & ASCII.LF);
      end if;
   end Run;

end Padic_Example;
