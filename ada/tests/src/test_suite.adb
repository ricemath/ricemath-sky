with Sun_Event_Tests;
with Body_Tests;
with Phase_Tests;
with Constants_Tests;
with Support_Tests;
with Error_Tests;
with Frames_Tests;
with Constellation_Tests;
with Sky_Tests;
with Time_Tests;
with Riseset_Tests;
with Planet_Event_Tests;
with Uncertain_Tests;
with Batch_Tests;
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

   package Float_Time is new Time_Tests (Float, Float_Sky);
   package Long_Time is new Time_Tests (Long_Float, Long_Sky);
   Float_Time_Case : aliased Float_Time.Test;
   Long_Time_Case  : aliased Long_Time.Test;

   package Float_Rise is new Riseset_Tests (Float, Float_Sky);
   package Long_Rise is new Riseset_Tests (Long_Float, Long_Sky);
   Float_Rise_Case : aliased Float_Rise.Test;
   Long_Rise_Case  : aliased Long_Rise.Test;

   package Float_Body is new Body_Tests (Float, Float_Sky);
   package Long_Body is new Body_Tests (Long_Float, Long_Sky);
   Float_Body_Case : aliased Float_Body.Test;
   Long_Body_Case : aliased Long_Body.Test;

   package Float_Phase is new Phase_Tests (Float, Float_Sky);
   package Long_Phase is new Phase_Tests (Long_Float, Long_Sky);
   Float_Phase_Case : aliased Float_Phase.Test;
   Long_Phase_Case : aliased Long_Phase.Test;

   package Float_Sun_Event is new Sun_Event_Tests (Float, Float_Sky);
   package Long_Sun_Event is new Sun_Event_Tests (Long_Float, Long_Sky);
   Float_Sun_Event_Case : aliased Float_Sun_Event.Test;
   Long_Sun_Event_Case : aliased Long_Sun_Event.Test;

   package Float_Const is new Constellation_Tests (Float, Float_Sky);
   package Long_Const is new Constellation_Tests (Long_Float, Long_Sky);
   Float_Const_Case : aliased Float_Const.Test;
   Long_Const_Case  : aliased Long_Const.Test;

   package Float_Batch is new Batch_Tests (Float, Float_Sky);
   package Long_Batch is new Batch_Tests (Long_Float, Long_Sky);
   Float_Batch_Case : aliased Float_Batch.Test;
   Long_Batch_Case  : aliased Long_Batch.Test;

   Planet_Case : aliased Planet_Event_Tests.Test;
   Uncertain_Case : aliased Uncertain_Tests.Test;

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
      Result.Add_Test (Float_Time_Case'Access);
      Result.Add_Test (Long_Time_Case'Access);
      Result.Add_Test (Float_Rise_Case'Access);
      Result.Add_Test (Long_Rise_Case'Access);
      Result.Add_Test (Float_Body_Case'Access);
      Result.Add_Test (Long_Body_Case'Access);
      Result.Add_Test (Float_Phase_Case'Access);
      Result.Add_Test (Long_Phase_Case'Access);
      Result.Add_Test (Float_Sun_Event_Case'Access);
      Result.Add_Test (Long_Sun_Event_Case'Access);
      Result.Add_Test (Float_Const_Case'Access);
      Result.Add_Test (Long_Const_Case'Access);
      Result.Add_Test (Float_Batch_Case'Access);
      Result.Add_Test (Long_Batch_Case'Access);
      Result.Add_Test (Planet_Case'Access);
      Result.Add_Test (Uncertain_Case'Access);
      return Result;
   end Suite;

end Test_Suite;
