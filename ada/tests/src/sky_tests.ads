with Fixtures;
with Fixtures;
with AUnit;
with AUnit.Test_Cases;
with Ricemath_Sky.Types;
generic
   type Real is digits <>;
   with package Sky is new Ricemath_Sky.Types (Real);
package Sky_Tests with SPARK_Mode => Off is  --  float comparisons

   function Arg (T : Fixtures.Table; R : Fixtures.Row; Name : String)
      return Real;
   function Value (X : Real) return Fixtures.Outcome;
   function Failure (E : Ricemath_Sky.Error) return Fixtures.Outcome;
   function Arg (T : Fixtures.Table; R : Fixtures.Row; Name : String)
      return Real;
   function Value (X : Real) return Fixtures.Outcome;
   function Failure (E : Ricemath_Sky.Error) return Fixtures.Outcome;
   type Test is new AUnit.Test_Cases.Test_Case with null record;

   overriding procedure Register_Tests (T : in out Test);
   overriding function Name (T : Test) return AUnit.Message_String;

end Sky_Tests;
