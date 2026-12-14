with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;

package body Replay is

   use type Ricemath_Padic.Status_Kind;


   function Fields (Text : String) return String_Vectors.Vector is
      Result : String_Vectors.Vector;
      Start  : Positive := Text'First;
   begin
      if Text = "-" then
         return Result;
      end if;
      for I in Text'Range loop
         if Text (I) = ';' then
            Result.Append (Text (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (Text (Start .. Text'Last));
      return Result;
   end Fields;

   function Join (V : String_Vectors.Vector) return String is
      Result : Unbounded_String;
   begin
      for I in 0 .. Integer (V.Length) - 1 loop
         if I > 0 then
            Append (Result, ";");
         end if;
         Append (Result, V (I));
      end loop;
      return To_String (Result);
   end Join;

   function Error_Ok (Want : String; Got : Outcome) return Boolean is
      Prefix : constant String := "InvalidInput:";
   begin
      if not Got.Failed then
         return False;
      elsif Want'Length > Prefix'Length
        and then Want (Want'First .. Want'First + Prefix'Length - 1) = Prefix
      then
         return Got.Error_Value = Ricemath_Padic.Invalid_Input
           and then To_String (Got.Error_Name)
                    = Want (Want'First + Prefix'Length .. Want'Last);
      end if;
      return Want = "NoValue" and then Got.Error_Value = Ricemath_Padic.No_Value;
   end Error_Ok;

   function Run
     (T : Table; Name : String; F : Function_Under_Test) return Report
   is
      Result : Report;
      CF     : constant Integer := Col (T, "function");
      CC     : constant Integer := Col (T, "case");
      CP     : constant Integer := Col (T, "p");
      CA     : constant Integer := Col (T, "args");
      CE     : constant Integer := Col (T, "error");
      CO     : constant Integer := Col (T, "o");
      CX     : constant Integer := Col (T, "x");
   begin
      if Integer'Min (CF, Integer'Min (CC, Integer'Min (CP, CA))) < 0
        or else Integer'Min (CE, Integer'Min (CO, CX)) < 0
      then
         raise Fixture_Error with "exact.tsv: missing column";
      end if;
      for R of T.Rows loop
         if R (CF) = Name then
            Result.Rows := Result.Rows + 1;
            declare
               At_Row : constant String :=
                 Name & " case=" & R (CC) & " p=" & R (CP) & " args=" & R (CA);
               Got    : constant Outcome :=
                 F (Interfaces.Unsigned_64'Value (R (CP)), Fields (R (CA)));
            begin
               if R (CE) /= "-" then
                  Result.Error_Rows := Result.Error_Rows + 1;
                  if not Error_Ok (R (CE), Got) then
                     Result.Failures.Append (At_Row & ": expected " & R (CE));
                  end if;
               elsif Got.Failed then
                  Result.Failures.Append (At_Row & ": expected a value, got an error");
               else
                  if not String_Vectors."=" (Got.Fields, Fields (R (CO))) then
                     Result.Failures.Append
                       (At_Row & ": route O: got " & Join (Got.Fields)
                        & ", oracle " & R (CO));
                  end if;
                  if R (CX) /= "-" then
                     Result.X_Rows := Result.X_Rows + 1;
                     if not String_Vectors."=" (Got.Fields, Fields (R (CX))) then
                        Result.Failures.Append
                          (At_Row & ": route X: got " & Join (Got.Fields)
                           & ", x " & R (CX));
                     end if;
                  end if;
               end if;
            end;
         end if;
      end loop;
      if Result.Rows = 0 then
         Result.Failures.Append ("exact.tsv: no rows of " & Name);
      end if;
      return Result;
   end Run;

end Replay;
