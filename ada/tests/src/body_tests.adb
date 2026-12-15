with AUnit.Assertions;
with Fixtures;
with Ricemath_Sky.Time;
with Ricemath_Sky.Math;
with Ricemath_Sky.Sun;
with Ricemath_Sky.Moon;
with Ricemath_Sky.Moon_Events;
package body Body_Tests is
   use AUnit.Assertions;
   package S is new Ricemath_Sky.Sun (Real, Sky);
   package M is new Ricemath_Sky.Moon (Real, Sky);
   package E is new Ricemath_Sky.Moon_Events (Real, Sky);
   function Arg (T : Fixtures.Table; R : Fixtures.Row; I : Positive)
      return Real is
      N : constant Fixtures.Number := Fixtures.Parse
        (Fixtures.Field (T, R, "a" & Character'Val (48 + I)), R.Line);
      Big : Real := Real'Last;
   begin
      Big := Big * Real'Max (2.0, Big / Big);
      case N.Kind is
         when Fixtures.Finite => return Real (N.Data);
         when Fixtures.Positive_Infinity => return Big;
         when Fixtures.Negative_Infinity => return -Big;
         when others => return Big - Big;
      end case;
   end Arg;
   function Value (X : Real) return Fixtures.Outcome is
     (((Fixtures.Finite, Long_Float (X)), (Kind => Ricemath_Sky.Ok)));
   function Fault (X : Ricemath_Sky.Error) return Fixtures.Outcome is
     (((Fixtures.Missing, 0.0), X));
   function Local_Call (T : Fixtures.Table; R : Fixtures.Row)
      return Fixtures.Outcome
   is
      Fn : constant String := Fixtures.Field (T, R, "function");
      V : constant String := Fixtures.Field (T, R, "variant");
      function A (I : Positive) return Real is (Arg (T, R, I));
   begin
      if Fn = "equation_of_time" or Fn = "sun_hour_angle" then
         declare
            G : constant S.F.Real_Results.Result :=
              (if Fn = "equation_of_time" then S.Equation_Of_Time (A (1))
               else S.Sun_Hour_Angle (A (1), A (2), A (3)));
         begin
            return (if G.Ok then Value (G.Value) else Fault (G.Fault));
         end;
      elsif Fn = "sun_horizontal" then
         declare
            G : constant S.F.Horizontal_Results.Result :=
              S.Sun_Horizontal (A (1), A (2), A (3), A (4));
         begin
            return (if G.Ok then Value
              (if V = "azimuth" then G.Value.Azimuth else G.Value.Altitude)
              else Fault (G.Fault));
         end;
      elsif Fn = "moon_topocentric" then
         declare
            G : constant M.F.Equatorial_Results.Result :=
              M.Moon_Topocentric (A (1), A (2), A (3), A (4), A (5));
         begin
            return (if G.Ok then Value
              (if V = "right_ascension" then G.Value.Right_Ascension
               else G.Value.Declination) else Fault (G.Fault));
         end;
      elsif Fn = "moon_horizontal" then
         declare
            G : constant M.F.Horizontal_Results.Result :=
              M.Moon_Horizontal (A (1), A (2), A (3), A (4), A (5));
         begin
            return (if G.Ok then Value
              (if V = "azimuth" then G.Value.Azimuth else G.Value.Altitude)
              else Fault (G.Fault));
         end;
      else
         raise Program_Error;
      end if;
   end Local_Call;
   function Call (T : Fixtures.Table; R : Fixtures.Row)
      return Fixtures.Outcome
   is
      Fn : constant String := Fixtures.Field (T, R, "function");
      V : constant String := Fixtures.Field (T, R, "variant");
      function A (I : Positive) return Real is (Arg (T, R, I));
   begin
      if Fn = "sun_position" then
         declare
            G : constant S.Position_Results.Result := S.Sun_Position (A (1));
         begin
            if not G.Ok then
               return Fault (G.Fault);
            end if;
            return Value
              (if V = "true_longitude" then G.Value.True_Longitude
               elsif V = "apparent_longitude" then G.Value.Apparent_Longitude
               elsif V = "distance" then G.Value.Distance
               elsif V = "right_ascension" then G.Value.Right_Ascension
               else G.Value.Declination);
         end;
      elsif Fn = "moon_position" then
         declare
            G : constant M.Position_Results.Result := M.Moon_Position (A (1));
         begin
            if not G.Ok then
               return Fault (G.Fault);
            end if;
            return Value
              (if V = "longitude" then G.Value.Longitude
               elsif V = "latitude" then G.Value.Latitude
               elsif V = "distance" then G.Value.Distance
               elsif V = "parallax" then G.Value.Parallax
               elsif V = "apparent_longitude" then G.Value.Apparent_Longitude
               elsif V = "right_ascension" then G.Value.Right_Ascension
               else G.Value.Declination);
         end;
      elsif Fn /= "moon_rise_set" then
         return Local_Call (T, R);
      else
         declare
            G : constant E.Rs.Events_Results.Result :=
              E.Moon_Rise_Set (A (1), A (2), A (3), A (4));
            Slot : Sky.Optional_Time;
         begin
            if not G.Ok then
               return Fault (G.Fault);
            end if;
            Slot := (if V = "rise" then G.Value.Rise
                     elsif V = "transit" then G.Value.Transit
                     else G.Value.The_Set);
            return (if Slot.Present then Value (Slot.Jd)
                    else ((Fixtures.Missing, 0.0),
                          (Kind => Ricemath_Sky.Ok)));
         end;
      end if;
   end Call;
   procedure Replay_File (Path : String; Expected : Natural) is
      Tab : Fixtures.Table := Fixtures.Read (Path);
      Counts : Fixtures.Report;
      First_Failure : Natural := 0;
   begin
      if Path = "../tests/data/moon_local.tsv" then
         for I in 1 .. 5 loop
            Tab.Columns.Replace_Element
              (I + 2, "a" & Character'Val (48 + I));
         end loop;
         for I in Tab.Rows.First_Index .. Tab.Rows.Last_Index loop
            declare
               R : Fixtures.Row := Tab.Rows.Element (I);
               Want : constant String := Fixtures.Field (Tab, R, "error");
            begin
               if Want /= "-" then
                  R.Fields.Replace_Element (8, "InvalidInput:" & Want);
                  Tab.Rows.Replace_Element (I, R);
               end if;
            end;
         end loop;
      end if;
      for R of Tab.Rows loop
         declare
            Fn : constant String := Fixtures.Field (Tab, R, "function");
         begin
            if Fn = "sun_position" or Fn = "moon_position"
              or Fn = "moon_rise_set" or Fn = "equation_of_time"
              or Fn = "sun_hour_angle" or Fn = "sun_horizontal"
              or Fn = "moon_topocentric" or Fn = "moon_horizontal"
            then
               Fixtures.Check_Row (Tab, R, Call (Tab, R), Counts);
               if Counts.Failed > 0 and First_Failure = 0 then
                  First_Failure := R.Line;
               end if;
            end if;
         end;
      end loop;
      Assert (Counts.Rows = Expected, "all fixture rows");
      Assert (Counts.Failed = 0, Path & " failed" & Counts.Failed'Image
              & " first line" & First_Failure'Image);
   end Replay_File;
   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay_File ("../tests/fixtures/values.tsv", 672);
   end Replay;
   procedure Local_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay_File ("../tests/data/sun_local.tsv", 212);
   end Local_Replay;
   procedure Lunar_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay_File ("../tests/data/moon_local.tsv", 4344);
   end Lunar_Replay;
   --  Route P ports: distance, daily motion, latitude, obliquity and parallax.
   procedure Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package Tm is new Ricemath_Sky.Time (Real, Sky);
      package Math is new Ricemath_Sky.Math (Real);
      Pi : constant Real := Real (Sky.Pi_64);
      type Days is array (Positive range <>) of Integer;
      Jd, Step : Real;
      Lunar, Next_Lunar : Sky.Moon_Position;
      Solar, Next_Solar : Sky.Sun_Position;
   begin
      for Month in 1 .. 10 loop
         for D of Days'[1, 11, 21] loop
            Jd := Tm.Julian_Day (2024, Month, Real (D)).Value;
            Lunar := M.Moon_Position (Jd).Value;
            Next_Lunar := M.Moon_Position (Jd + 1.0).Value;
            Assert (Lunar.Distance in 356_000.0 .. 407_000.0,
                    "lunar distance");
            Assert (abs Lunar.Latitude <= 5.4 * Pi / 180.0, "lunar latitude");
            Assert (abs (Lunar.Parallax - Math.Elementary.Arcsin
              (Sky.Earth_Equatorial_Radius_Km / Lunar.Distance)) < 1.0E-15,
              "parallax relation");
            Step := Math.Wrap_Tau (Next_Lunar.Longitude - Lunar.Longitude)
              * 180.0 / Pi;
            Assert (Step in 10.0 .. 16.0, "lunar daily motion");
         end loop;
         for D of Days'[1, 16] loop
            Jd := Tm.Julian_Day (2024, Month, Real (D)).Value;
            Solar := S.Sun_Position (Jd).Value;
            Next_Solar := S.Sun_Position (Jd + 1.0).Value;
            Assert (Solar.Distance in 0.983 .. 1.017, "solar distance");
            Assert (abs Solar.Declination <=
              S.F.Mean_Obliquity (Jd).Value + 1.0E-4, "solar declination");
            Step := Math.Wrap_Tau
              (Next_Solar.Apparent_Longitude - Solar.Apparent_Longitude)
              * 180.0 / Pi;
            Assert (Step in 0.95 .. 1.02, "solar daily motion");
         end loop;
      end loop;
      Jd := Tm.Julian_Day (2024, 3, 20.0 + 3.0 / 24.0).Value;
      Step := S.Sun_Position (Jd).Value.Apparent_Longitude;
      Assert (Real'Min (Step, 2.0 * Pi - Step) < 0.02, "March equinox");
   end Properties;
   --  Route P ports: transit delay, missing rise and order in one pass.
   procedure Events (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package Tm is new Ricemath_Sky.Time (Real, Sky);
      Start : constant Real := Tm.Julian_Day (2024, 1, 1.0).Value;
      Dt : constant Real := Tm.Delta_T (2024.0).Value;
      Latitude : constant Real := Real (51.48 * Sky.Pi_64 / 180.0);
      Previous, Lag : Real := 0.0;
      Missing : Boolean := False;
      Passes : Natural := 0;
      V : Sky.Day_Events;
   begin
      for D in 0 .. 30 loop
         V := E.Moon_Rise_Set (Start + Real (D), Dt, Latitude, 0.0).Value;
         Missing := Missing or not V.Rise.Present;
         if D < 10 then
            Assert (V.Transit.Present, "no transit");
            if D > 0 and Real'Digits > 10 then
               Lag := (V.Transit.Jd - Previous - 1.0) * 24.0;
               Assert (Lag in 0.6 .. 1.2, "transit delay");
            end if;
            Previous := V.Transit.Jd;
         end if;
         if V.Rise.Present and then V.Transit.Present
           and then V.The_Set.Present and then V.Rise.Jd < V.The_Set.Jd
         then
            Passes := Passes + 1;
            Assert (V.Rise.Jd < V.Transit.Jd
                    and V.Transit.Jd < V.The_Set.Jd, "pass order");
         end if;
      end loop;
      Assert (Missing and Passes > 0, "missing rise and complete passes");
   end Events;
   procedure Local_Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package Math is new Ricemath_Sky.Math (Real);
      Pi : constant Real := Real (Sky.Pi_64);
      Jd, Eq_Time, Total, Hour : Real := 0.0;
      Lunar : Sky.Moon_Position;
      Q : M.F.Equatorial_Results.Result;
      H, Geo : M.F.Horizontal_Results.Result;
      Sh, Periodic : S.F.Horizontal_Results.Result;
   begin
      for D in 0 .. 30 loop
         Jd := 2_460_310.5 + Real (D);
         Lunar := M.Moon_Position (Jd).Value;
         Q := M.Moon_Topocentric (Jd, 0.0, 0.5, 0.0, 0.0);
         H := M.Moon_Horizontal (Jd, 0.0, 0.5, 0.0, 0.0);
         Assert (M.F.Angular_Separation
           (Lunar.Right_Ascension, Lunar.Declination,
            Q.Value.Right_Ascension, Q.Value.Declination).Value
           <= Lunar.Parallax + 1.0E-11, "topocentric parallax bound");
         Geo := M.F.Equatorial_To_Horizontal
           (M.F.Greenwich_Apparent_Sidereal_Time (Jd, Jd).Value
            - Lunar.Right_Ascension, Lunar.Declination, 0.5);
         Assert (Geo.Value.Altitude <= 0.0 or else
           H.Value.Altitude <= Geo.Value.Altitude + 1.0E-11,
           "parallax lowers altitude");
         Assert (Q.Value.Right_Ascension >= 0.0 and then
           Q.Value.Right_Ascension < 2.0 * Pi and then
           abs Q.Value.Declination <= Pi / 2.0 and then
           H.Value.Azimuth >= 0.0 and then H.Value.Azimuth < 2.0 * Pi
           and then abs H.Value.Altitude <= Pi / 2.0, "local bounds");
         Hour := S.Sun_Hour_Angle (Jd, 0.0, 0.0).Value;
         Sh := S.Sun_Horizontal (Jd, 0.0, 0.5, -Hour);
         Periodic := S.Sun_Horizontal (Jd, 0.0, 0.5, 2.0 * Pi - Hour);
         if Real'Digits > 10 then
            Assert (abs Math.Elementary.Sin (Sh.Value.Azimuth) < 1.0E-12
              and abs (Sh.Value.Azimuth - Periodic.Value.Azimuth) < 1.0E-12
              and abs (Sh.Value.Altitude - Periodic.Value.Altitude)
                < 1.0E-12, "solar meridian and periodicity");
         end if;
      end loop;
      for D in 0 .. 364 loop
         Eq_Time := S.Equation_Of_Time (2_461_041.5 + Real (D)).Value;
         Assert (abs Eq_Time < 0.0745, "annual equation of time bounds");
         Total := Total + Eq_Time;
      end loop;
      Assert (abs (Total / 365.0) < 0.0002, "annual equation of time mean");
   end Local_Properties;
   overriding procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Local_Properties'Unrestricted_Access,
                        "local geometry and annual equation of time");
      Register_Routine (T, Lunar_Replay'Unrestricted_Access,
                        "lunar local replay");
      Register_Routine (T, Local_Replay'Unrestricted_Access, "local replay");
      Register_Routine (T, Properties'Unrestricted_Access, "body properties");
      Register_Routine (T, Events'Unrestricted_Access,
                        "lunar event properties");
      Register_Routine (T, Replay'Unrestricted_Access, "body fixture replay");
   end Register_Tests;
   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Bodies, digits" & Integer'Image (Real'Digits));
   end Name;
end Body_Tests;
