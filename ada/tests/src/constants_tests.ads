with AUnit.Test_Cases;
with Ricemath_Sky.Types;

--  Each public constant equals the Rust value, for one float type.
generic
   type Real is digits <>;
   with package Sky is new Ricemath_Sky.Types (Real);
package Constants_Tests is

   type Test is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   procedure Register_Tests (T : in out Test);

   overriding
   function Name (T : Test) return AUnit.Message_String;

end Constants_Tests;
