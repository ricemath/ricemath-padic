with AUnit.Assertions; use AUnit.Assertions;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;

package body Replay is
   use Ricemath_Padic;
   use Ricemath_Padic.Arith;
   subtype U64 is Interfaces.Unsigned_64;
   subtype Vector is Fixture_Reader.String_Vectors.Vector;
   function Parse (P : U64; Text : String) return Padic is
      Parts : constant Vector := Fixture_Reader.Split (Text, '@');
      V : constant Vector := Fixture_Reader.Split (Parts (0), ':');
   begin
      return (Prime => (if Natural (Parts.Length) = 1 then P else U64'Value (Parts (1))),
              Valuation => Interfaces.Integer_32'Value (V (0)),
              Unit => U64'Value (V (1)),
              Precision => Interfaces.Unsigned_32'Value (V (2)));
   end Parse;
   function Trim (Text : String) return String
   is (Ada.Strings.Fixed.Trim (Text, Ada.Strings.Both));
   function Show (X : Padic) return String
   is (Trim (X.Valuation'Image) & ":" & Trim (X.Unit'Image) & ":"
       & Trim (X.Precision'Image));
   function Outcome_Of (R : Result) return Replay.Outcome
   is (if R.Kind /= Ok
       then (True, R.Kind, Ada.Strings.Unbounded.To_Unbounded_String (R.Name))
       else (False, Replay.Fields (Show (R.Value))));
   function Value_Of (R : Result) return Padic is
   begin
      Assert (R.Kind = Ok, "expected a value: " & R.Reason);
      return R.Value;
   end Value_Of;

   function Fields (Text : String) return String_Vectors.Vector
   is (if Text = "-" then String_Vectors.Empty_Vector else Split (Text, ';'));

   function Error_Ok (Want : String; Got : Outcome) return Boolean is
      Prefix : constant String := "InvalidInput:";
      Kind   : constant Ricemath_Padic.Status_Kind :=
        (if Want = "NoValue" then Ricemath_Padic.No_Value
         else Ricemath_Padic.Invalid_Input);
   begin
      return Got.Failed and then Got.Error_Value = Kind
        and then (Kind = Ricemath_Padic.No_Value
                  or else Prefix & To_String (Got.Error_Name) = Want);
   end Error_Ok;

   function Run
     (T : Table; Name : String; F : Function_Under_Test) return Report
   is
      Result : Report;
      function C (Column : String) return Natural is
      begin
         return Natural (Fixture_Reader.Col (T, Column));
      exception
         when Constraint_Error =>
            raise Fixture_Error with "exact.tsv: missing column " & Column;
      end C;
      CF : constant Natural := C ("function");
      CC : constant Natural := C ("case");
      CP : constant Natural := C ("p");
      CA : constant Natural := C ("args");
      CE : constant Natural := C ("error");
      CO : constant Natural := C ("o");
      CX : constant Natural := C ("x");
   begin
      for R of T.Rows loop
         if R (CF) = Name then
            Result.Rows := Result.Rows + 1;
            declare
               At_Row : constant String :=
                 Name & " case=" & R (CC) & " p=" & R (CP) & " args=" & R (CA);
               Got    : constant Outcome :=
                 F (Name, Interfaces.Unsigned_64'Value (R (CP)), Fields (R (CA)));
               procedure Check (Route, Want : String) is
               begin
                  if not String_Vectors."=" (Got.Fields, Fields (Want)) then
                     Result.Failures.Append
                       (At_Row & ": route " & Route & ": want " & Want);
                  end if;
               end Check;
            begin
               if R (CE) /= "-" then
                  Result.Error_Rows := Result.Error_Rows + 1;
                  if not Error_Ok (R (CE), Got) then
                     Result.Failures.Append (At_Row & ": expected " & R (CE));
                  end if;
               elsif Got.Failed then
                  Result.Failures.Append (At_Row & ": expected a value, got an error");
               else
                  Check ("O", R (CO));
                  if R (CX) /= "-" then
                     Result.X_Rows := Result.X_Rows + 1;
                     Check ("X", R (CX));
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
