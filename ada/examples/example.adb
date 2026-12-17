with Ada.Strings.Unbounded;
with Ada.Text_IO;
with Padic_Example;

procedure Example is
   Output : Ada.Strings.Unbounded.Unbounded_String;
begin
   Padic_Example.Run (Output);
   Ada.Text_IO.Put (Ada.Strings.Unbounded.To_String (Output));
end Example;
