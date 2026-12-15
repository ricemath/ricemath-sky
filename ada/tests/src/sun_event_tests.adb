with AUnit.Assertions;
with Ada.Strings.Fixed;
with Fixtures;
with Sky_Tests;
with Ricemath_Sky.Sun_Events;
with Ricemath_Sky.Sun;
with Ricemath_Sky.Time;
package body Sun_Event_Tests is
   use AUnit.Assertions;
   package E is new Ricemath_Sky.Sun_Events (Real, Sky);
   package S is new Ricemath_Sky.Sun (Real, Sky);
   package D is new Ricemath_Sky.Time (Real, Sky);
   package Shared is new Sky_Tests (Real, Sky);
   Wide : constant Boolean := Real'Digits > 10;
   Pi : constant Real := Real (Sky.Pi_64);
   function Call (Tab : Fixtures.Table; R : Fixtures.Row)
      return Fixtures.Outcome
   is
      Fn : constant String := Fixtures.Field (Tab, R, "function");
      V : constant String := Fixtures.Field (Tab, R, "variant");
      function A (I : Positive) return Real is
        (Shared.Arg (Tab, R, "a" & Character'Val (48 + I)));
      G : E.Rs.Events_Results.Result;
      Kind : Sky.Twilight := Sky.Civil;
      Slot : Sky.Optional_Time;
   begin
      if Fn = "next_solar_longitude" or Fn = "equinox_solstice" then
         declare
            H : constant E.F.Real_Results.Result :=
              (if Fn = "next_solar_longitude" then
                 E.Next_Solar_Longitude (A (1), A (2))
               else E.Equinox_Solstice
                 (Integer'Value (Fixtures.Field (Tab, R, "a1")),
                  Long_Long_Integer'Value
                    (Fixtures.Field (Tab, R, "a2"))));
         begin
            return (if H.Ok then Shared.Value (H.Value)
                    else Shared.Failure (H.Fault));
         end;
      end if;
      if Fn = "sun_rise_set" then
         G := E.Sun_Rise_Set (A (1), A (2), A (3), A (4));
      else
         if Ada.Strings.Fixed.Index (V, "nautical/") = 1 then
            Kind := Sky.Nautical;
         elsif Ada.Strings.Fixed.Index (V, "astronomical/") = 1 then
            Kind := Sky.Astronomical;
         end if;
         G := E.Twilight (A (1), A (2), A (3), A (4), Kind);
      end if;
      if not G.Ok then return Shared.Failure (G.Fault); end if;
      Slot := (if Ada.Strings.Fixed.Index (V, "rise") > 0
               then G.Value.Rise
               elsif Ada.Strings.Fixed.Index (V, "transit") > 0
               then G.Value.Transit else G.Value.The_Set);
      return (if Slot.Present then Shared.Value (Slot.Jd)
              else (Value => (Fixtures.Missing, 0.0), Fault => (Kind => Ok)));
   end Call;
   --  Given every event fixture, when replayed, then values, missing
   --  events and error kind/input name meet the original row bounds.
   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab : constant Fixtures.Table :=
        Fixtures.Read ("../tests/fixtures/values.tsv");
      Counts : Fixtures.Report;
   begin
      for R of Tab.Rows loop
         declare
            Fn : constant String := Fixtures.Field (Tab, R, "function");
         begin
            if Fn = "sun_rise_set" or Fn = "twilight" then
               Fixtures.Check_Row (Tab, R, Call (Tab, R), Counts);
               Assert (Counts.Failed = 0, Fn & " line" & R.Line'Image);
            end if;
         end;
      end loop;
      Assert (Counts.Rows = 444, "sun event row coverage");
   end Replay;
   --  Given the generated season rows, when replayed, then both searches
   --  meet each value bound and preserve the error kind and input name.
   procedure Seasons (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab : constant Fixtures.Table := Fixtures.Read ("../tests/data/seasons.tsv");
      Counts : Fixtures.Report;
   begin
      for R of Tab.Rows loop
         Fixtures.Check_Row (Tab, R, Call (Tab, R), Counts);
         Assert (Counts.Failed = 0, "season line" & R.Line'Image);
      end loop;
      Assert (Counts.Rows = 215, "season row coverage");
   end Seasons;
   --  Given equinox and polar dates, when searched, then day length,
   --  noon and missing polar events agree with the Rust properties.
   procedure Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Start : constant Real := D.Julian_Day (2024, 3, 20.0).Value;
      Dt : constant Real := D.Delta_T (2024.0).Value;
      Equator : constant Sky.Day_Events :=
        E.Sun_Rise_Set (Start, Dt, 0.0, 0.0).Value;
      Polar : constant Sky.Day_Events := E.Sun_Rise_Set
        (D.Julian_Day (2024, 12, 21.0).Value, Dt,
         Real (Long_Float'(78.2)) * Pi / 180.0, 0.0).Value;
      Bound : constant Real := (if Wide then 3.0 / 1440.0 else 0.25);
   begin
      Assert (Equator.Rise.Present and Equator.The_Set.Present, "equator");
      Assert (abs (Equator.The_Set.Jd - Equator.Rise.Jd
        - (0.5 + 7.0 / 1440.0)) < Bound, "equinox day length");
      Assert (abs (Equator.Transit.Jd - Start - 0.5) <
        (if Wide then 17.0 / 1440.0 else 0.25), "Greenwich noon");
      Assert (not Polar.Rise.Present and not Polar.The_Set.Present,
              "polar night");
   end Properties;
   overriding procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Replay'Unrestricted_Access, "sun event replay");
      Register_Routine (T, Seasons'Unrestricted_Access, "season replay");
      Register_Routine (T, Properties'Unrestricted_Access, "sun properties");
   end Register_Tests;
   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format (if Wide then "sun events f64" else "sun events f32");
   end Name;
end Sun_Event_Tests;
