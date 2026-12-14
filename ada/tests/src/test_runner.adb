with AUnit.Reporter.Text;
with AUnit.Run;
with Padic_Suite;

procedure Test_Runner is
   procedure Run is new AUnit.Run.Test_Runner (Padic_Suite.Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Run (Reporter);
end Test_Runner;
