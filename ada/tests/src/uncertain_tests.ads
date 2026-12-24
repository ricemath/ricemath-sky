with AUnit;
with AUnit.Test_Cases;
--  Measured overloads of the refraction functions (first function group).
package Uncertain_Tests with SPARK_Mode => Off is  --  float comparisons
   type Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Test);
   overriding function Name (T : Test) return AUnit.Message_String;
end Uncertain_Tests;
