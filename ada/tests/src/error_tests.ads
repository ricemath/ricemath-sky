with AUnit.Test_Cases;

--  The version and the error texts equal the Rust values.
package Error_Tests
  with SPARK_Mode => Off  --  Tests compare IEEE floating values.
is

   type Test is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   procedure Register_Tests (T : in out Test);

   overriding
   function Name (T : Test) return AUnit.Message_String;

end Error_Tests;
