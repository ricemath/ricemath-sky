with AUnit.Simple_Test_Cases;
package Support_Tests
  with SPARK_Mode => Off  --  tests compare float results
is
   type Test is new AUnit.Simple_Test_Cases.Test_Case with null record;
   overriding
   procedure Run_Test (T : in out Test);
   overriding
   function Name (T : Test) return AUnit.Message_String;
end Support_Tests;
