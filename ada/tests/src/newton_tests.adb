with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;
with Interfaces;
with Replay;
with Ricemath_Padic; use Ricemath_Padic;
with Ricemath_Padic.Expansion;
with Ricemath_Padic.Hensel; use Ricemath_Padic.Hensel;

package body Newton_Tests is
   subtype U64 is Interfaces.Unsigned_64;
   subtype I64 is Interfaces.Integer_64;
   use type Interfaces.Unsigned_32;

   function Poly (Text : String) return Coefficient_Array is
      V : constant Fixture_Reader.String_Vectors.Vector :=
        Replay.Fields (Text);
      C : Coefficient_Array (1 .. Natural (V.Length));
   begin
      for K in C'Range loop
         C (K) := I64'Value (V (K - 1));
      end loop;
      return C;
   end Poly;

   function Img (N : U64) return String is (Replay.Trim (N'Image));
   function Img (N : I64) return String is (Replay.Trim (N'Image));

   --  Text of the stored result: i:v;... or num:den:count;...
   function Run
     (Name : String; P : U64; Text : String; Cap : Natural;
      Status : out Expansion.Count_Result) return String
   is
      C   : constant Coefficient_Array := Poly (Text);
      Acc : String (1 .. 4000);
      Len : Natural := 0;
      procedure Add (S : String) is
      begin
         Acc (Len + 1 .. Len + S'Length) := S;
         Len := Len + S'Length;
      end Add;
   begin
      if Name = "newton_polygon" then
         declare
            O : Vertex_Array (1 .. Cap);
         begin
            Newton_Polygon (P, C, O, Status);
            for K in 1 .. (if Status.Kind = Ok then Status.Count else 0) loop
               Add ((if K > 1 then ";" else "")
                    & Img (U64 (O (K).Index)) & ":"
                    & Img (U64 (O (K).Valuation)));
            end loop;
         end;
      else
         declare
            O : Root_Valuation_Array (1 .. Cap);
         begin
            Root_Valuations (P, C, O, Status);
            for K in 1 .. (if Status.Kind = Ok then Status.Count else 0) loop
               Add ((if K > 1 then ";" else "")
                    & Img (O (K).Numerator) & ":" & Img (O (K).Denominator)
                    & ":" & Img (U64 (O (K).Count)));
            end loop;
         end;
      end if;
      return Acc (1 .. Len);
   end Run;

   --  Given the rows of newton.tsv, when replayed, then every polygon and
   --  every list of root valuations equals the stored text.
   procedure Replay_Newton (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/data/newton.tsv");
      Rows : Natural := 0;
      Bad  : Natural := 0;
   begin
      for R of Tab.Rows loop
         declare
            Status : Expansion.Count_Result;
            Got    : constant String :=
              Run (R (0), U64'Value (R (2)), R (3), Natural'Value (R (4)),
                   Status);
         begin
            Rows := Rows + 1;
            if R (5) /= "-" then
               Bad := Bad + 1;
               Assert (Status.Kind = Invalid_Input
                       and then "InvalidInput:" & Status.Name = R (5),
                       "error row " & R (0) & R (1));
            else
               Assert (Status.Kind = Ok and then Got = (if R (6) = "-" then "" else R (6)),
                       R (0) & " case " & R (1) & " got " & Got & " want " & R (6));
            end if;
         end;
      end loop;
      Assert (Rows = 324, "row count" & Rows'Image);
      Assert (Bad > 0, "error rows");
   end Replay_Newton;

   --  Given invalid input, when run, then the first failing check names its
   --  argument.
   procedure Invalid_Inputs (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      S : Expansion.Count_Result;
      V : Vertex_Array (1 .. 3);
      R : Root_Valuation_Array (1 .. 2);
   begin
      Newton_Polygon (4, [4, 0, 1], V, S);
      Assert (S.Kind = Invalid_Input and then S.Name = "p", "p");
      Newton_Polygon (2, [0, 0, 0], V, S);
      Assert (S.Kind = Invalid_Input and then S.Name = "coeffs", "zero");
      Newton_Polygon (2, [4, 0, 1], V (1 .. 2), S);
      Assert (S.Kind = Invalid_Input and then S.Name = "out", "out");
      Root_Valuations (2, [4, 0, 1], R, S);
      Assert (S.Kind = Invalid_Input and then S.Name = "out", "rv out");
      V (1 .. 3) := [others => (0, 0)];
      Newton_Polygon (2, [4, 0, 1], V, S);
      Assert (S.Kind = Ok and then S.Count = 2 and then V (2) = (2, 0),
              "doc example");
   end Invalid_Inputs;

   procedure Register (T : in out AUnit.Test_Cases.Test_Case'Class) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Replay_Newton'Access, "Newton polygon data replay");
      Register_Routine (T, Invalid_Inputs'Access, "Newton invalid inputs");
   end Register;
end Newton_Tests;
