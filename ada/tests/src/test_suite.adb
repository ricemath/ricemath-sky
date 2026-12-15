with Constants_Tests;
with Support_Tests;
with Error_Tests;
with Frames_Tests;
with Sky_Tests;
with Ricemath_Sky.Types;

package body Test_Suite is

   package Float_Sky is new Ricemath_Sky.Types (Float);
   package Long_Sky is new Ricemath_Sky.Types (Long_Float);

   package Float_Tests is new Constants_Tests (Float, Float_Sky);
   package Long_Tests is new Constants_Tests (Long_Float, Long_Sky);

   package Float_Frames is new Frames_Tests (Float, Float_Sky);
   package Long_Frames is new Frames_Tests (Long_Float, Long_Sky);
   Float_Frames_Case : aliased Float_Frames.Test;
   Long_Frames_Case  : aliased Long_Frames.Test;

   package Float_Sky_T is new Sky_Tests (Float, Float_Sky);
   package Long_Sky_T is new Sky_Tests (Long_Float, Long_Sky);
   Float_Sky_Case : aliased Float_Sky_T.Test;
   Long_Sky_Case  : aliased Long_Sky_T.Test;

   Support_Case : aliased Support_Tests.Test;
   Error_Case : aliased Error_Tests.Test;
   Float_Case : aliased Float_Tests.Test;
   Long_Case  : aliased Long_Tests.Test;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Support_Case'Access);
      Result.Add_Test (Error_Case'Access);
      Result.Add_Test (Float_Case'Access);
      Result.Add_Test (Long_Case'Access);
      Result.Add_Test (Float_Frames_Case'Access);
      Result.Add_Test (Long_Frames_Case'Access);
      Result.Add_Test (Float_Sky_Case'Access);
      Result.Add_Test (Long_Sky_Case'Access);
      return Result;
   end Suite;

end Test_Suite;
