with AUnit;
with AUnit.Test_Cases;

--  Planet apsides and transits, Long_Float only: a Float Julian day is too
--  coarse for a search. The references are the closed forms of
--  tests/planet_events.rs, with its cases and tolerances.
package Planet_Event_Tests with SPARK_Mode => Off is  --  float comparisons

   type Test is new AUnit.Test_Cases.Test_Case with null record;

   overriding procedure Register_Tests (T : in out Test);
   overriding function Name (T : Test) return AUnit.Message_String;

end Planet_Event_Tests;
