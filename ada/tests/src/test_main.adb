with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Suites;
with Constants_Tests;
with Error_Tests;
with Ricemath_Sky.Types;

procedure Test_Main is

   package Float_Sky is new Ricemath_Sky.Types (Float);
   package Long_Sky is new Ricemath_Sky.Types (Long_Float);

   package Float_Tests is new Constants_Tests (Float, Float_Sky);
   package Long_Tests is new Constants_Tests (Long_Float, Long_Sky);

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (new Error_Tests.Test);
      Result.Add_Test (new Float_Tests.Test);
      Result.Add_Test (new Long_Tests.Test);
      return Result;
   end Suite;

   procedure Run is new AUnit.Run.Test_Runner (Suite);

   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Run (Reporter);
end Test_Main;
