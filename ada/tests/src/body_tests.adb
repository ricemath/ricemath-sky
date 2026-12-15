with AUnit.Assertions;
with Fixtures;
with Sky_Tests;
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
   package Shared is new Sky_Tests (Real, Sky);
   package Tm is new Ricemath_Sky.Time (Real, Sky);
   package Math is new Ricemath_Sky.Math (Real);
   Wide : constant Boolean := Real'Digits > 10;
   Pi : constant Real := Real (Sky.Pi_64);
   function Value (X : Real) return Fixtures.Outcome renames Shared.Value;
   function Fault (X : Ricemath_Sky.Error) return Fixtures.Outcome
      renames Shared.Failure;
   function Call (T : Fixtures.Table; R : Fixtures.Row)
      return Fixtures.Outcome
   is
      Fn : constant String := Fixtures.Field (T, R, "function");
      V : constant String := Fixtures.Field (T, R, "variant");
      function A (I : Positive) return Real is
        (Shared.Arg (T, R, "a" & Character'Val (48 + I)));
      function Out_Real (G : S.F.Real_Results.Result)
         return Fixtures.Outcome is
        (if G.Ok then Value (G.Value) else Fault (G.Fault));
      function Out_Sun (G : S.Position_Results.Result)
         return Fixtures.Outcome is
        (if not G.Ok then Fault (G.Fault) else Value
          (if V = "true_longitude" then G.Value.True_Longitude
           elsif V = "apparent_longitude" then G.Value.Apparent_Longitude
           elsif V = "distance" then G.Value.Distance
           elsif V = "right_ascension" then G.Value.Right_Ascension
           else G.Value.Declination));
      function Out_Moon (G : M.Position_Results.Result)
         return Fixtures.Outcome is
        (if not G.Ok then Fault (G.Fault) else Value
          (if V = "longitude" then G.Value.Longitude
           elsif V = "latitude" then G.Value.Latitude
           elsif V = "distance" then G.Value.Distance
           elsif V = "parallax" then G.Value.Parallax
           elsif V = "apparent_longitude" then G.Value.Apparent_Longitude
           elsif V = "right_ascension" then G.Value.Right_Ascension
           else G.Value.Declination));
      function Out_Solar_H (G : S.F.Horizontal_Results.Result)
         return Fixtures.Outcome is
        (if not G.Ok then Fault (G.Fault) else Value
          (if V = "azimuth" then G.Value.Azimuth else G.Value.Altitude));
      function Out_Lunar_H (G : M.F.Horizontal_Results.Result)
         return Fixtures.Outcome is
        (if not G.Ok then Fault (G.Fault) else Value
          (if V = "azimuth" then G.Value.Azimuth else G.Value.Altitude));
      function Out_Eq (G : M.F.Equatorial_Results.Result)
         return Fixtures.Outcome is
        (if not G.Ok then Fault (G.Fault) else Value
          (if V = "right_ascension" then G.Value.Right_Ascension
           else G.Value.Declination));
      function Out_Event (G : E.Rs.Events_Results.Result)
         return Fixtures.Outcome
      is
         Slot : Sky.Optional_Time;
      begin
         if not G.Ok then return Fault (G.Fault); end if;
         Slot := (if V = "rise" then G.Value.Rise
                  elsif V = "transit" then G.Value.Transit
                  else G.Value.The_Set);
         return (if Slot.Present then Value (Slot.Jd)
                 else ((Fixtures.Missing, 0.0), (Kind => Ricemath_Sky.Ok)));
      end Out_Event;
   begin
      return
        (if Fn = "sun_position" then Out_Sun (S.Sun_Position (A (1)))
         elsif Fn = "moon_position" then Out_Moon (M.Moon_Position (A (1)))
         elsif Fn = "equation_of_time" then
           Out_Real (S.Equation_Of_Time (A (1)))
         elsif Fn = "sun_hour_angle" then
           Out_Real (S.Sun_Hour_Angle (A (1), A (2), A (3)))
         elsif Fn = "sun_horizontal" then
           Out_Solar_H (S.Sun_Horizontal (A (1), A (2), A (3), A (4)))
         elsif Fn = "moon_horizontal" then Out_Lunar_H
           (M.Moon_Horizontal (A (1), A (2), A (3), A (4), A (5)))
         elsif Fn = "moon_topocentric" then Out_Eq
           (M.Moon_Topocentric (A (1), A (2), A (3), A (4), A (5)))
         else Out_Event (E.Moon_Rise_Set (A (1), A (2), A (3), A (4))));
   end Call;
   --  Given an out-of-range converted TT, local functions return jd_tt.
   --  This also proves that the argument checks precede the TT check.
   procedure Boundary_Errors
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Last : constant Real := Sky.J2000 + Sky.Jd_Span;
      function Is_Tt (G : Ricemath_Sky.Error) return Boolean is
        (Ricemath_Sky.Image (G.Name) = "jd_tt");
      Q : constant M.F.Equatorial_Results.Result :=
        M.Moon_Topocentric (Last, 86400.0, 0.0, 0.0, 0.0);
      H : constant S.F.Horizontal_Results.Result :=
        S.Sun_Horizontal (Last, 86400.0, 0.0, 0.0);
   begin
      Assert (not Q.Ok and then Is_Tt (Q.Fault), "lunar TT boundary");
      Assert (not H.Ok and then Is_Tt (H.Fault), "solar TT boundary");
   end Boundary_Errors;
   function Exact_Arg (Tab : Fixtures.Table; R : Fixtures.Row; Key : String)
      return Boolean
   is
      use type Fixtures.Number_Kind;
      N : constant Fixtures.Number :=
        Fixtures.Parse (Fixtures.Field (Tab, R, Key));
   begin
      return N.Kind /= Fixtures.Finite
        or else Long_Float (Real (N.Data)) = N.Data;
   end Exact_Arg;
   --  No Rust f32 replay exists. Use a 2% relative bound with unit scale
   --  near zero: 0.02*max(1,abs(o)). Only exact f32 inputs are replayed.
   --  Error rows retain kind/name checks; rounding valid earlier inputs
   --  cannot change the first invalid argument in these fixtures.
   procedure Check_Body_Row
     (Tab : Fixtures.Table; Row : Fixtures.Row;
      Counts : in out Fixtures.Report)
   is
      R : Fixtures.Row := Row;
      Want : constant String := Fixtures.Field (Tab, R, "error");
      Exact : Boolean := True;
   begin
      --  A one-second shift at the model boundary vanishes in f32.
      --  The explicit Boundary_Errors test uses a representable day shift.
      if not Wide and then Want = "InvalidInput:jd_tt"
        and then Fixtures.Field (Tab, R, "function") /= "sun_position"
        and then Fixtures.Field (Tab, R, "function") /= "moon_position"
        and then Fixtures.Field (Tab, R, "function") /= "equation_of_time"
      then
         return;
      end if;
      if not Wide and then (Want = "-" or Want = "Absent") then
         for I in Tab.Columns.First_Index .. Tab.Columns.Last_Index loop
            declare
               Key : constant String := Tab.Columns.Element (I);
            begin
               if Key'Length = 2 and then Key (Key'First) = 'a' then
                  Exact := Exact and then Exact_Arg (Tab, R, Key);
               end if;
            end;
         end loop;
         if not Exact then return; end if;
         if Want = "-" then
            declare
               O : constant Long_Float :=
                 Fixtures.Parse (Fixtures.Field (Tab, R, "o")).Data;
            begin
               for I in Tab.Columns.First_Index .. Tab.Columns.Last_Index loop
                  if Tab.Columns.Element (I) = "tol" then
                     R.Fields.Replace_Element
                       (I, Long_Float'Image
                         (0.02 * Long_Float'Max (1.0, abs O)));
                  end if;
               end loop;
            end;
         end if;
      end if;
      Fixtures.Check_Row (Tab, R, Call (Tab, R), Counts);
      Assert (Counts.Failed = 0,
              Fixtures.Field (Tab, R, "function") & " line" & R.Line'Image
              & " want " & Want & " o=" & Fixtures.Field (Tab, R, "o")
              & " got=" & Call (Tab, R).Value.Data'Image);
   end Check_Body_Row;
   function Replay_File
     (Path : String; Expected, Float_Expected : Natural) return Natural is
      Tab : Fixtures.Table := Fixtures.Read (Path);
      Counts : Fixtures.Report;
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
               Check_Body_Row (Tab, R, Counts);
            end if;
         end;
      end loop;
      Assert (Counts.Rows = (if Wide then Expected else Float_Expected),
              "all eligible fixture rows");
      return Counts.Failed;
   end Replay_File;
   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Failed : Natural :=
        Replay_File ("../tests/fixtures/values.tsv", 672, 144);
   begin
      Failed := Failed + Replay_File ("../tests/data/sun_local.tsv", 212, 100);
      Failed := Failed
        + Replay_File ("../tests/data/moon_local.tsv", 4344, 38);
      Assert (Failed = 0, "fixture failures:" & Failed'Image);
   end Replay;
   procedure Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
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
   procedure Events (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Start : constant Real := Tm.Julian_Day (2024, 1, 1.0).Value;
      Dt : constant Real := (if Wide then Tm.Delta_T (2024.0).Value else 0.0);
      Latitude : constant Real :=
        (if Wide then Real (51.48 * Sky.Pi_64 / 180.0) else 0.0);
      Resolution : constant Real := (if Wide then 1.0E-9 else 0.25);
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
               Assert ((if Wide then Lag in 0.6 .. 1.2
                        else Lag in 0.0 .. 6.0), "transit delay");
            end if;
            Previous := V.Transit.Jd;
         end if;
         if V.Rise.Present and then V.Transit.Present
           and then V.The_Set.Present and then V.Rise.Jd < V.The_Set.Jd
         then
            Passes := Passes + 1;
            Assert ((if Wide then V.Rise.Jd < V.Transit.Jd
                       and then V.Transit.Jd < V.The_Set.Jd
                     else V.Rise.Jd <= V.Transit.Jd + Resolution
                       and then V.Transit.Jd <= V.The_Set.Jd + Resolution),
                    "pass order within time resolution");
         end if;
      end loop;
      Assert (Missing and Passes > 0, "missing rise and complete passes");
   end Events;
   --  Rust's meridian test includes the poles and both model endpoints.
   procedure Meridian (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      type Samples is array (Positive range <>) of Real;
      Tol : constant Real := (if Wide then 1.0E-12 else 1.0E-5);
      Hour : Real;
      Q, R : S.F.Horizontal_Results.Result;
   begin
      for Jd of Samples'[Sky.J2000, 2_461_041.5,
                         Sky.J2000 - Sky.Jd_Span,
                         Sky.J2000 + Sky.Jd_Span]
      loop
         Hour := S.Sun_Hour_Angle (Jd, 0.0, 0.0).Value;
         for Lat of Samples'[-Pi / 2.0, -0.7, 0.0, 0.7, Pi / 2.0] loop
            Q := S.Sun_Horizontal (Jd, 0.0, Lat, -Hour);
            R := S.Sun_Horizontal (Jd, 0.0, Lat, 2.0 * Pi - Hour);
            Assert (Q.Ok and then R.Ok, "meridian positions exist");
            Assert (abs Math.Elementary.Sin (Q.Value.Azimuth) < Tol,
                    "meridian azimuth");
            Assert (abs (Math.Wrap_Tau
              (Q.Value.Azimuth - R.Value.Azimuth + Pi) - Pi) < Tol
              and then abs (Q.Value.Altitude - R.Value.Altitude) < Tol,
              "longitude periodicity");
         end loop;
         declare
            G : constant S.F.Real_Results.Result :=
              S.Sun_Hour_Angle (Jd, 0.0, Real'Last / 2.0);
         begin
            Assert (G.Ok and then G.Value >= 0.0
                    and then G.Value < 2.0 * Pi, "large finite longitude");
         end;
      end loop;
   end Meridian;
   procedure Local_Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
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
      Register_Routine (T, Meridian'Unrestricted_Access,
                        "meridian, poles and model endpoints");
      Register_Routine (T, Boundary_Errors'Unrestricted_Access,
                        "converted TT errors");
      Register_Routine (T, Local_Properties'Unrestricted_Access,
                        "local geometry and annual equation of time");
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
