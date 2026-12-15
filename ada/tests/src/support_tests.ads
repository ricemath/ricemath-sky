with AUnit.Test_Cases;

package Support_Tests
  with SPARK_Mode => Off  --  tests compare float results
is
   type Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding
   procedure Register_Tests (T : in out Test);
   overriding
   function Name (T : Test) return AUnit.Message_String;
end Support_Tests;
