with AUnit;
with AUnit.Test_Cases;
with Ricemath_Sky.Types;
--  Batch calls: each batch result has the bits of the scalar call.
generic
   type Real is digits <>;
   with package Sky is new Ricemath_Sky.Types (Real);
package Batch_Tests with SPARK_Mode => Off is  --  float comparisons

   type Test is new AUnit.Test_Cases.Test_Case with null record;

   overriding procedure Register_Tests (T : in out Test);
   overriding function Name (T : Test) return AUnit.Message_String;

end Batch_Tests;
