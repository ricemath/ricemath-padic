with AUnit.Assertions; use AUnit.Assertions;
with Ada.Strings.Unbounded;
with Fixture_Reader;
with Interfaces;
with Replay;
with Ricemath_Padic.Gamma;

package body Gamma_Tests is
   subtype U64 is Interfaces.Unsigned_64;
   subtype U32 is Interfaces.Unsigned_32;
   use type Ricemath_Padic.Status_Kind;

   --  Given the rows of factorial_unit, factorial_padic and binomial_padic
   --  in tests/data/factorial.tsv, when replayed, then every row gives the
   --  stored value or the stored error (exact equality, no tolerance).
   procedure Replay_Factorial
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Path : constant String := "tests/data/factorial.tsv";
      Tab  : constant Fixture_Reader.Table := Fixture_Reader.Read (Path);
      C_F  : constant Natural := Natural (Fixture_Reader.Col (Tab, "function"));
      C_P  : constant Natural := Natural (Fixture_Reader.Col (Tab, "p"));
      C_N  : constant Natural := Natural (Fixture_Reader.Col (Tab, "n"));
      C_K  : constant Natural := Natural (Fixture_Reader.Col (Tab, "k"));
      C_R  : constant Natural := Natural (Fixture_Reader.Col (Tab, "prec"));
      C_E  : constant Natural := Natural (Fixture_Reader.Col (Tab, "error"));
      C_O  : constant Natural := Natural (Fixture_Reader.Col (Tab, "o"));
      Rows : Natural := 0;
   begin
      for R of Tab.Rows loop
         declare
            Name : constant String := R (C_F);
            P    : constant U64 := U64'Value (R (C_P));
            N    : constant U64 := U64'Value (R (C_N));
            K    : constant U64 := U64'Value (R (C_K));
            Prec : constant U32 := U32'Value (R (C_R));
            Got  : Replay.Outcome;
         begin
            if Name = "factorial_unit" then
               Got := Replay.Outcome_Of
                 (Ricemath_Padic.Gamma.Factorial_Unit (P, N, Prec));
            elsif Name = "factorial_padic" then
               Got := Replay.Outcome_Of
                 (Ricemath_Padic.Gamma.Factorial_Padic (P, N, Prec));
            elsif Name = "binomial_padic" then
               Got := Replay.Outcome_Of
                 (Ricemath_Padic.Gamma.Binomial_Padic (P, N, K, Prec));
            else
               raise Program_Error with "unexpected function " & Name;
            end if;

            Rows := Rows + 1;
            if R (C_E) /= "-" then
               Assert (Got.Failed, Name & " row expected " & R (C_E));
               Assert (R (C_E) = "NoValue"
                       or else R (C_E)
                          = "InvalidInput:"
                            & Ada.Strings.Unbounded.To_String (Got.Error_Name),
                       Name & " error " & R (C_E));
            else
               Assert (not Got.Failed, Name & " row " & R (C_N));
               Assert (Got.Fields.First_Element = R (C_O),
                       Name & " n=" & R (C_N) & " want " & R (C_O)
                       & " got " & Got.Fields.First_Element);
            end if;
         end;
      end loop;
      Assert (Rows = 617, "factorial row count" & Rows'Image);
   end Replay_Factorial;

   --  Given invalid inputs, when the gamma functions are called, then the
   --  error names the argument, as the Rust functions do.
   procedure Invalid_Inputs (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Ricemath_Padic.Gamma.Factorial_Unit (4, 5, 3).Kind
              = Ricemath_Padic.Invalid_Input,
              "factorial_unit: p not prime");
      Assert (Ricemath_Padic.Gamma.Factorial_Unit (3, 5, 0).Kind
              = Ricemath_Padic.Invalid_Input,
              "factorial_unit: zero precision");
      Assert (Ricemath_Padic.Gamma.Binomial_Padic (3, 2, 5, 3).Name = "k",
              "binomial_padic: k above n");
   end Invalid_Inputs;

   procedure Register (T : in out AUnit.Test_Cases.Test_Case'Class) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Replay_Factorial'Access,
                        "Gamma factorial and binomial fixture replay");
      Register_Routine (T, Invalid_Inputs'Access, "Gamma invalid inputs");
   end Register;
end Gamma_Tests;
