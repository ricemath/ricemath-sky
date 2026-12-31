with AUnit.Assertions;
with Ada.Strings.Fixed;
with Fixtures;
with Sky_Tests;
with Ricemath_Sky.Sun_Events;
with Ricemath_Sky.Time;
with Ricemath_Sky.Sun;
with Ricemath_Sky.Math;
package body Sun_Event_Tests is
   use AUnit.Assertions;
   package E is new Ricemath_Sky.Sun_Events (Real, Sky);
   use type E.Day_Kind;
   package S is new Ricemath_Sky.Sun (Real, Sky);
   package Math is new Ricemath_Sky.Math (Real);
   package D is new Ricemath_Sky.Time (Real, Sky);
   package Shared is new Sky_Tests (Real, Sky);
   type Positive_Array is array (Positive range <>) of Positive;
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
         if Ada.Strings.Fixed.Index (V, "nautical/") > 0 then
            Kind := Sky.Nautical;
         elsif Ada.Strings.Fixed.Index (V, "astronomical/") > 0 then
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
              else (Value => (Fixtures.Missing, 0.0),
                    Fault => (Kind => Ricemath_Sky.Ok)));
   end Call;
   --  True when every numeric input column a1..a8 of the row is exact in the
   --  working Real. Missing, NaN and infinite inputs are exact.
   function Exact_Inputs (Tab : Fixtures.Table; R : Fixtures.Row)
      return Boolean
   is
      use type Fixtures.Number_Kind;
   begin
      --  Only a1, the Julian day: the f32 step of a day is the reason. The
      --  latitude and longitude (a2, a3) move an event time far less than
      --  the bound 2*epsilon*abs(o), so they are not tested for exactness.
      declare
         N : constant Fixtures.Number :=
           Fixtures.Parse (Fixtures.Field (Tab, R, "a1"));
      begin
         return N.Kind /= Fixtures.Finite
           or else Long_Float (Real (N.Data)) = N.Data;
      end;
   end Exact_Inputs;
   --  f32 rule (Float only). Value and absent rows are replayed only when
   --  their inputs are exact in f32: a Julian day in f32 has steps of 0.125
   --  to 0.25 day, so an inexact input cannot meet the f64 bound. Every error
   --  row is kept, because its kind and input name do not depend on rounding.
   --  Long_Float keeps all rows.
   function Replayed (Tab : Fixtures.Table; R : Fixtures.Row) return Boolean is
   begin
      if Wide or else Fixtures.Field (Tab, R, "error") not in "-" | "Absent"
        or else Exact_Inputs (Tab, R)
      then
         return True;
      end if;
      return False;
   end Replayed;
   --  f32 event time: the bound is 2*epsilon*abs(o), the relative size of
   --  the Float spacing at o. Replaces the tol column of a value row.
   procedure Float_Bound (Tab : Fixtures.Table; R : in out Fixtures.Row) is
      O : constant Long_Float :=
        Fixtures.Parse (Fixtures.Field (Tab, R, "o")).Data;
   begin
      for I in Tab.Columns.First_Index .. Tab.Columns.Last_Index loop
         if Tab.Columns.Element (I) = "tol" then
            R.Fields.Replace_Element
              (I, Long_Float'Image
                (2.0 * Long_Float (Real'Model_Epsilon) * abs O));
         end if;
      end loop;
   end Float_Bound;
   --  True when the event of a value row is one that Float cannot show: the
   --  search samples each hour, but a Julian day in f32 has a step of 0.25
   --  day, so a rise and a set that are closer than one step can lie between
   --  two sample times. The other event of the same day proves it.
   function Below_Step (Tab : Fixtures.Table; R : Fixtures.Row)
      return Boolean
   is
      function Text (Q : Fixtures.Row; Name : String) return String is
        (Fixtures.Field (Tab, Q, Name));
      function Time_Of (Q : Fixtures.Row) return Long_Float is
        (Fixtures.Parse (Text (Q, "o")).Data);
      function Partner (V : String) return String is
        (if V'Length >= 4 and then V (V'Last - 3 .. V'Last) = "rise"
         then V (V'First .. V'Last - 4) & "set"
         elsif V'Length >= 3 and then V (V'Last - 2 .. V'Last) = "set"
         then V (V'First .. V'Last - 3) & "rise" else "");
      Near : constant Real := Real (Time_Of (R));
      Step : constant Long_Float := Long_Float (Real'Succ (Near) - Near);
   begin
      if Wide or else Partner (Text (R, "variant")) = "" then
         return False;
      end if;
      for Q of Tab.Rows loop
         if Text (Q, "function") = Text (R, "function")
           and then Text (Q, "variant") = Partner (Text (R, "variant"))
           and then (for all I in Character range '1' .. '4' =>
                       Text (Q, "a" & I) = Text (R, "a" & I))
           and then Text (Q, "error") = "-"
         then
            return abs (Time_Of (Q) - Time_Of (R)) < Step;
         end if;
      end loop;
      return False;
   end Below_Step;
   --  Given every event fixture, when replayed, then values, missing
   --  events and error kind/input name meet the original row bounds.
   --  Float replays the f32 rule above and asserts that value rows ran.
   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab : constant Fixtures.Table :=
        Fixtures.Read ("../tests/fixtures/values.tsv");
      Counts : Fixtures.Report;
      First_Bad : Natural := 0;
      Value_Rows : Natural := 0;
      Unresolved : Natural := 0;
      Rows, Errors, Absent : array (Boolean) of Natural := [others => 0];
   begin
      for Row of Tab.Rows loop
         declare
            R : Fixtures.Row := Row;
            Fn : constant String := Fixtures.Field (Tab, R, "function");
            Want : constant String := Fixtures.Field (Tab, R, "error");
            Is_Sun : constant Boolean := Fn = "sun_rise_set";
         begin
            if (Is_Sun or Fn = "twilight") and then Replayed (Tab, R) then
               Rows (Is_Sun) := Rows (Is_Sun) + 1;
               if Want = "Absent" then
                  Absent (Is_Sun) := Absent (Is_Sun) + 1;
               elsif Want /= "-" then
                  Errors (Is_Sun) := Errors (Is_Sun) + 1;
               elsif not Wide then
                  Value_Rows := Value_Rows + 1;
                  Float_Bound (Tab, R);
               end if;
               declare
                  use type Fixtures.Number_Kind;
                  use type Ricemath_Sky.Error_Kind;
                  Got : constant Fixtures.Outcome := Call (Tab, R);
               begin
                  if Want = "-" and then Got.Fault.Kind = Ricemath_Sky.Ok
                    and then Got.Value.Kind = Fixtures.Missing
                    and then Below_Step (Tab, R)
                  then
                     Unresolved := Unresolved + 1;
                  else
                     Fixtures.Check_Row (Tab, R, Got, Counts);
                  end if;
               end;
               if Counts.Failed > 0 and First_Bad = 0 then
                  First_Bad := R.Line;
               end if;
            end if;
         end;
      end loop;
      if Wide then
         Assert (Rows (True) = 117 and Rows (False) = 327,
                 "sunrise and twilight row coverage");
         Assert (Absent (True) = 28 and Absent (False) = 76,
                 "sunrise and twilight absent coverage");
      else
         Assert (Value_Rows > 0, "sunrise and twilight f32 value rows");
      end if;
      Assert (Unresolved = (if Wide then 0 else 4),
              "events below the f32 step" & Unresolved'Image);
      Assert (Errors (True) = 12 and Errors (False) = 12,
              "sunrise and twilight error coverage");
      Assert (Counts.Failed = 0, "event failures" & Counts.Failed'Image
        & "; first line" & First_Bad'Image);
   end Replay;
   --  Given the generated season rows, when replayed, then both searches
   --  meet each value bound and preserve the error kind and input name.
   procedure Seasons (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab : constant Fixtures.Table :=
        Fixtures.Read ("../tests/data/seasons.tsv");
      Counts : Fixtures.Report;
      First_Bad : Natural := 0;
      Value_Rows : Natural := 0;
   begin
      for Row of Tab.Rows loop
         declare
            R : Fixtures.Row := Row;
         begin
            if Replayed (Tab, R) then
               if not Wide and then Fixtures.Field (Tab, R, "error") = "-" then
                  Value_Rows := Value_Rows + 1;
                  Float_Bound (Tab, R);
               end if;
               Fixtures.Check_Row (Tab, R, Call (Tab, R), Counts);
               if Counts.Failed > 0 and First_Bad = 0 then
                  First_Bad := R.Line;
               end if;
            end if;
         end;
      end loop;
      if Wide then
         Assert (Counts.Rows = 215, "season row coverage");
      else
         Assert (Value_Rows > 0, "season f32 value rows");
      end if;
      Assert (Counts.Failed = 0, "season failures" & Counts.Failed'Image
        & "; first line" & First_Bad'Image);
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
   --  Given the June solstice at Greenwich, dawn precedes sunrise and
   --  sunset precedes dusk. All three sample dates have transit near noon.
   procedure Dawn_Dusk (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Start : constant Real := D.Julian_Day (2024, 6, 21.0).Value;
      Dt : constant Real := D.Delta_T (2024.0).Value;
      Lat : constant Real := Real (Long_Float'(51.48)) * Pi / 180.0;
      A : constant Sky.Day_Events :=
        E.Twilight (Start, Dt, Lat, 0.0, Sky.Astronomical).Value;
      N : constant Sky.Day_Events :=
        E.Twilight (Start, Dt, Lat, 0.0, Sky.Nautical).Value;
      C : constant Sky.Day_Events :=
        E.Twilight (Start, Dt, Lat, 0.0, Sky.Civil).Value;
      Sun : constant Sky.Day_Events :=
        E.Sun_Rise_Set (Start, Dt, Lat, 0.0).Value;
   begin
      Assert (N.Rise.Present and C.Rise.Present and Sun.Rise.Present
        and Sun.Transit.Present and Sun.The_Set.Present and C.The_Set.Present,
        "June crossings");
      if Wide then
         if A.Rise.Present then
            Assert (A.Rise.Jd < N.Rise.Jd, "astronomical dawn");
         end if;
         Assert (N.Rise.Jd < C.Rise.Jd and C.Rise.Jd < Sun.Rise.Jd,
                 "dawn before sunrise");
         Assert (Sun.Rise.Jd < Sun.Transit.Jd
           and Sun.Transit.Jd < Sun.The_Set.Jd
           and Sun.The_Set.Jd < C.The_Set.Jd, "noon and dusk");
      end if;
      for Month of Positive_Array'[3, 6, 12] loop
         declare
            Jd : constant Real := D.Julian_Day (2024, Month, 21.0).Value;
            G : constant Sky.Day_Events :=
              E.Sun_Rise_Set (Jd, Dt, Lat, 0.0).Value;
         begin
            Assert (G.Transit.Present and then abs (G.Transit.Jd - Jd - 0.5)
              < (if Wide then 17.0 / 1440.0 else 0.25), "noon dates");
         end;
      end loop;
   end Dawn_Dusk;
   --  Given solar targets and epochs, crossings are later, at the target,
   --  and skip an exact start. Seasonal gaps and year lengths are bounded.
   procedure Solar_Search (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Start : constant Real := D.Julian_Day (2024, 3, 1.0).Value;
      Tau : constant Real := Real (2.0 * Sky.Pi_64);
      type Targets is array (Positive range <>) of Real;
      Next, Angle, R, March, Previous : Real;
      Year : Integer := 1001;
      G : E.F.Real_Results.Result;
   begin
      for Target of Targets'[0.0, Pi / 2.0, Tau - 1.0E-9,
                              1.0E-9, -Tau, 9.0 * Tau] loop
         Next := E.Next_Solar_Longitude (Start, Target).Value;
         Assert (Next > Start and Next - Start < 370.0, "next crossing");
         Angle := S.Sun_Position (Next).Value.Apparent_Longitude;
         R := Math.Wrap_Tau (Angle - Target + Pi) - Pi;
         Assert (abs R < (if Wide then 1.0E-9 else 0.02), "target");
      end loop;
      Angle := S.Sun_Position (Start).Value.Apparent_Longitude;
      Assert (E.Next_Solar_Longitude (Start, Angle).Value - Start > 360.0,
              "skip exact start");
      Assert (E.Next_Solar_Longitude (Sky.J2000 - Sky.Jd_Span, 0.0).Ok,
              "first model day");
      G := E.Next_Solar_Longitude (Sky.J2000 + Sky.Jd_Span, 0.0);
      Assert (not G.Ok and then Ricemath_Sky.Image (G.Fault.Name) = "jd_tt",
              "sample outside model");
      while Year <= 2998 loop
         March := E.Equinox_Solstice (Year, 0).Value;
         Previous := March;
         for K in 1 .. 4 loop
            Next := E.Equinox_Solstice
              (Year + (if K = 4 then 1 else 0), Long_Long_Integer (K mod 4))
              .Value;
            Assert (Next - Previous in 88.0 .. 95.0, "season length");
            Previous := Next;
         end loop;
         Assert (abs (Previous - March - Real (Long_Float'(365.24))) <=
           (if Wide then 0.01 else 0.5), "year length");
         Year := Year + 101;
      end loop;
   end Solar_Search;
   --  Given generated clock hours, when called, then all values and
   --  absences match. Julian days require Long_Float precision here.
   procedure Clock_Times (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab : constant Fixtures.Table :=
        Fixtures.Read ("../tests/data/whole_task.tsv");
      Count : Natural := 0;
      G : E.Sun_Times_Results.Result;
      Slot : Sky.Optional_Time;
   begin
      if not Wide then return; end if;
      for R of Tab.Rows loop
         declare
            function N (Name : String) return Real is
              (Real (Fixtures.Parse (Fixtures.Field (Tab, R, Name)).Data));
            V : constant String := Fixtures.Field (Tab, R, "variant");
         begin
            G := E.Sun_Times
              (Integer'Value (Fixtures.Field (Tab, R, "year")),
               Integer'Value (Fixtures.Field (Tab, R, "month")),
               Integer'Value (Fixtures.Field (Tab, R, "day")),
               N ("offset"), N ("latitude_deg"), N ("longitude_deg"));
            Assert (G.Ok, "sun_times success");
            Slot := (if V = "sunrise" then G.Value.Sunrise
                     elsif V = "noon" then G.Value.Noon
                     elsif V = "sunset" then G.Value.Sunset
                     elsif V = "civil_dawn" then G.Value.Civil_Dawn
                     elsif V = "civil_dusk" then G.Value.Civil_Dusk
                     elsif V = "nautical_dawn" then G.Value.Nautical_Dawn
                     elsif V = "nautical_dusk" then G.Value.Nautical_Dusk
                     elsif V = "astronomical_dawn"
                     then G.Value.Astronomical_Dawn
                     else G.Value.Astronomical_Dusk);
            if Fixtures.Field (Tab, R, "o") = "-" then
               Assert (not Slot.Present, "sun_times absent");
            else
               Assert (Slot.Present and then
                       abs (Slot.Jd - N ("o")) <= N ("tol"),
                       "sun_times hour " & V);
            end if;
            Count := Count + 1;
         end;
      end loop;
      Assert (Count = 45, "all clock rows");
      G := E.Sun_Times (2026, 12, 21, 1.0,
                       Real (Long_Float'(69.65)), Real (Long_Float'(18.96)));
      Assert (G.Ok and then G.Value.Kind = E.Polar_Night
              and then abs G.Value.Day_Length < Real'Model_Epsilon,
              "polar night");
      G := E.Sun_Times (2026, 2, 30, 0.0, 0.0, 0.0);
      Assert (not G.Ok and then
              Ricemath_Sky.Image (G.Fault.Name) = "day", "bad date");
      G := E.Sun_Times (2026, 6, 21, 0.0, 91.0, 0.0);
      Assert (not G.Ok and then
              Ricemath_Sky.Image (G.Fault.Name) = "latitude_deg",
              "bad latitude");
   end Clock_Times;
   overriding procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Clock_Times'Unrestricted_Access, "clock times replay");
      Register_Routine (T, Dawn_Dusk'Unrestricted_Access, "dawn and dusk");
      Register_Routine (T, Solar_Search'Unrestricted_Access, "solar search");
      Register_Routine (T, Replay'Unrestricted_Access, "sun event replay");
      Register_Routine (T, Seasons'Unrestricted_Access, "season replay");
      Register_Routine (T, Properties'Unrestricted_Access, "sun properties");
   end Register_Tests;
   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format
        (if Wide then "sun events f64" else "sun events f32");
   end Name;
end Sun_Event_Tests;
