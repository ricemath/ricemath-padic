with AUnit.Assertions;
with AUnit.Test_Cases;
with Ada.Strings;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Fixture_Reader;
with Interfaces;
with Replay;
with Ricemath_Padic.Arith;

package body Arith_Tests is

   use AUnit.Assertions;
   use Ricemath_Padic;
   use Ricemath_Padic.Arith;
   use type Interfaces.Integer_32;
   use type Interfaces.Integer_64;
   use type Interfaces.Unsigned_32;
   use type Interfaces.Unsigned_64;

   subtype I64 is Interfaces.Integer_64;
   subtype U64 is Interfaces.Unsigned_64;
   subtype Vector is Fixture_Reader.String_Vectors.Vector;

   type Case_Type is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Case_Type) return AUnit.Message_String
   is (AUnit.Format ("Ricemath_Padic.Arith"));

   overriding
   procedure Register_Tests (T : in out Case_Type);

   function Parse (P : U64; Text : String) return Padic is
      At_Sign : constant Natural := Ada.Strings.Fixed.Index (Text, "@");
      Body_Text : constant String :=
        (if At_Sign = 0 then Text else Text (Text'First .. At_Sign - 1));
      Parts : constant Vector := Fixture_Reader.Split (Body_Text, ':');
   begin
      return
        (Prime     => (if At_Sign = 0 then P
                       else U64'Value (Text (At_Sign + 1 .. Text'Last))),
         Valuation => Interfaces.Integer_32'Value (Parts (0)),
         Unit      => U64'Value (Parts (1)),
         Precision => Interfaces.Unsigned_32'Value (Parts (2)));
   end Parse;

   function Trim (Text : String) return String
   is (Ada.Strings.Fixed.Trim (Text, Ada.Strings.Both));

   function Show (X : Padic) return String
   is (Trim (X.Valuation'Image) & ":" & Trim (X.Unit'Image) & ":"
       & Trim (X.Precision'Image));

   function Outcome_Of (R : Result) return Replay.Outcome is
      Fields : Vector;
   begin
      if R.Kind /= Ok then
         return
           (Failed      => True,
            Error_Value => R.Kind,
            Error_Name  => Ada.Strings.Unbounded.To_Unbounded_String (R.Name));
      end if;
      Fields.Append (Show (R.Value));
      return (Failed => False, Fields => Fields);
   end Outcome_Of;

   function Value_Of (R : Result) return Padic is
   begin
      Assert (R.Kind = Ok, "expected a value: " & Error_Text (Error_Of (R)));
      return R.Value;
   end Value_Of;

   function Run_Op (Op : String; P : U64; Args : Vector) return Replay.Outcome is
      A : constant Padic := Parse (P, Args (0));
      B : constant Padic :=
        (if Natural (Args.Length) > 1 and then Op /= "pow" then Parse (P, Args (1)) else A);
      Fields : Vector;
   begin
      if Op = "neg" then
         Fields.Append (Show (Neg (A)));
         return (Failed => False, Fields => Fields);
      end if;
      return Outcome_Of
        (if Op = "add" then Add (A, B) elsif Op = "sub" then Sub (A, B)
         elsif Op = "mul" then Mul (A, B) elsif Op = "div" then Div (A, B)
         elsif Op = "pow" then Pow (A, I64'Value (Args (1)))
         else Inverse (A));
   end Run_Op;

   function Run_Add (P : U64; A : Vector) return Replay.Outcome
   is (Run_Op ("add", P, A));
   function Run_Sub (P : U64; A : Vector) return Replay.Outcome
   is (Run_Op ("sub", P, A));
   function Run_Neg (P : U64; A : Vector) return Replay.Outcome
   is (Run_Op ("neg", P, A));
   function Run_Mul (P : U64; A : Vector) return Replay.Outcome
   is (Run_Op ("mul", P, A));
   function Run_Div (P : U64; A : Vector) return Replay.Outcome
   is (Run_Op ("div", P, A));
   function Run_Inverse (P : U64; A : Vector) return Replay.Outcome
   is (Run_Op ("inverse", P, A));
   function Run_Pow (P : U64; A : Vector) return Replay.Outcome
   is (Run_Op ("pow", P, A));

   procedure Replay_Rows
     (Name : String; F : Replay.Function_Under_Test; Rows, Errors : Natural)
   is
      T : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/fixtures/exact.tsv");
      R : constant Replay.Report := Replay.Run (T, Name, F);
   begin
      Assert
        (R.Failures.Is_Empty,
         Name & ": " & (if R.Failures.Is_Empty then "" else R.Failures (0)));
      Assert
        (R.Rows = Rows and then R.Error_Rows = Errors,
         Name & ": row counts " & R.Rows'Image & R.Error_Rows'Image);
   end Replay_Rows;

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay_Rows ("add", Run_Add'Access, 140, 1);
      Replay_Rows ("sub", Run_Sub'Access, 140, 1);
      Replay_Rows ("neg", Run_Neg'Access, 112, 0);
      Replay_Rows ("mul", Run_Mul'Access, 140, 3);
      Replay_Rows ("div", Run_Div'Access, 140, 16);
      Replay_Rows ("inverse", Run_Inverse'Access, 112, 16);
      Replay_Rows ("pow", Run_Pow'Access, 672, 264);
   end Test_Replay;

   --  Independent small-fraction construction for the Rust identity grid.
   --  Search the inverse residue instead of using the arithmetic package.
   function Fraction (P : U64; N, D : Integer; R : Positive) return Padic is
      Num : Integer := N;
      Den : Integer := D;
      V   : Interfaces.Integer_32 := 0;
      M   : constant Integer := Integer (P)**R;
   begin
      if Num = 0 then
         return (P, Interfaces.Integer_32 (R), 0, 0);
      end if;
      while Num mod Integer (P) = 0 loop
         Num := Num / Integer (P);
         V := V + 1;
      end loop;
      while Den mod Integer (P) = 0 loop
         Den := Den / Integer (P);
         V := V - 1;
      end loop;
      for U in 1 .. M - 1 loop
         if (U * Den - Num) mod M = 0 then
            return (P, V, U64 (U), Interfaces.Unsigned_32 (R));
         end if;
      end loop;
      raise Program_Error with "small fraction has no unit";
   end Fraction;

   --  Port of field_identities, including zero and unequal precisions.
   procedure Test_Field_Identities
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Primes : constant array (1 .. 3) of U64 := [2, 3, 5];
   begin
      for P of Primes loop
         for N in -10 .. 9 loop
            declare
               A : constant Padic := Fraction (P, N, 6, 7);
               Z : constant Padic := Value_Of (Add (A, Neg (A)));
            begin
               Assert (Z.Unit = 0, "a + (-a) is zero");
               Assert (Z.Valuation = A.Valuation
                       + Interfaces.Integer_32 (A.Precision),
                       "zero keeps absolute precision");
               for K in 1 .. 4 loop
                  declare
                     B : constant Padic := Fraction (P, K, 10, 5);
                     Want : constant Padic :=
                       (if A.Unit = 0 then A else Fraction (P, N, 6, 5));
                  begin
                     Assert (Value_Of (Add (A, B)) = Value_Of (Add (A => B, B => A)),
                             "addition commutes");
                     Assert (Value_Of (Mul (Value_Of (Div (A, B)), B)) = Want,
                             "quotient round trip keeps common precision");
                  end;
               end loop;
               if A.Unit /= 0 then
                  Assert (Value_Of (Inverse (Value_Of (Inverse (A)))) = A,
                          "inverse of inverse");
                  for M in -3 .. 3 loop
                     for K in -3 .. 3 loop
                        Assert
                          (Value_Of
                             (Mul (Value_Of (Pow (A, I64 (M))),
                                   Value_Of (Pow (A, I64 (K)))))
                           = Value_Of (Pow (A, I64 (M + K))),
                           "a^m a^k = a^(m+k)");
                     end loop;
                  end loop;
               end if;
            end;
         end loop;
      end loop;
   end Test_Field_Identities;

   --  Port of bounds_and_prime_checks.
   procedure Test_Bounds (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      A : constant Padic := (3, 2**30 - 1, 1, 2);
      B : constant Padic := (5, 0, 0, 0);
      R : constant Result := Mul (A, A);
   begin
      Assert (R.Kind = No_Value, "valuation bound");
      Assert (Error_Text (Error_Of (R))
              = "no value: the valuation is outside +-MAX_VALUATION", "text");
      for Op in 1 .. 4 loop
         declare
            E : constant Result :=
              (case Op is
                 when 1 => Add (A, B),
                 when 2 => Sub (A, B),
                 when 3 => Mul (A, B),
                 when others => Div (A, B));
         begin
            Assert (E.Kind = Invalid_Input and then E.Name = "b",
                    "prime mismatch names b");
         end;
      end loop;
      --  Given a mismatched prime, check it before inspecting B's fields.
      declare
         E : constant Result := Sub (A, (1, 0, 1, 1));
      begin
         Assert (E.Kind = Invalid_Input and then E.Name = "b",
                 "sub checks primes before negating b");
      end;
   end Test_Bounds;

   --  Port of extreme_powers_and_precision.
   procedure Test_Extreme (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      One  : constant Padic := (2, 0, 1, 62);
      X    : constant Padic := (3, -2, 2, 4);
      Zero : constant Padic := (3, -1, 0, 0);
   begin
      Assert (Value_Of (Pow (One, I64'First)) = One, "min exponent");
      Assert (Value_Of (Pow (One, 1_000_000_000_000)) = One, "large exponent");
      Assert (Value_Of (Add (X, Zero)) = Padic'(3, -2, 2, 1), "add zero");
      Assert (Value_Of (Add (X, Neg (X))) = Padic'(3, 2, 0, 0), "cancel");
      Assert (Pow (Zero, 0).Kind = No_Value, "zero^0");
      Assert (Pow (X, I64'First).Kind = No_Value, "bound of min exponent");
   end Test_Extreme;

   overriding
   procedure Register_Tests (T : in out Case_Type) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay'Access, "Arith fixture replay");
      Register_Routine
        (T, Test_Field_Identities'Access, "Arith field identities");
      Register_Routine (T, Test_Bounds'Access, "Arith bounds and primes");
      Register_Routine (T, Test_Extreme'Access, "Arith extreme powers");
   end Register_Tests;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
      Test : constant AUnit.Test_Cases.Test_Case_Access := new Case_Type;
   begin
      Result.Add_Test (Test);
      return Result;
   end Suite;

end Arith_Tests;
