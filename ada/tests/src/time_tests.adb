with AUnit.Assertions;
with Fixtures;
with Ricemath_Sky.Time;

package body Time_Tests is

   use AUnit.Assertions;
   use type Ricemath_Sky.Error_Kind;

   package Tm is new Ricemath_Sky.Time (Real, Sky);

   Wide : constant Boolean := Real'Digits > 10;

   Fixture_Path : constant String := "../tests/fixtures/values.tsv";

   --  One argument of a fixture row, as a Real (a finite or special value).
   function Arg (T : Fixtures.Table; R : Fixtures.Row; Name : String)
      return Real
   is
      use type Fixtures.Number_Kind;
      N : constant Fixtures.Number :=
        Fixtures.Parse (Fixtures.Field (T, R, Name), R.Line);
      Big : Real := Real'Last;
   begin
      Big := Big * Real'Max (2.0, Big / Big);
      case N.Kind is
         when Fixtures.Finite            => return Real (N.Data);
         when Fixtures.Positive_Infinity => return Big;
         when Fixtures.Negative_Infinity => return -Big;
         when others                     => return Big - Big;
      end case;
   end Arg;

   --  True when the argument is not a number or survives the conversion.
   function Exact (T : Fixtures.Table; R : Fixtures.Row; Name : String)
      return Boolean
   is
      use type Fixtures.Number_Kind;
      N : constant Fixtures.Number :=
        Fixtures.Parse (Fixtures.Field (T, R, Name), R.Line);
   begin
      return N.Kind /= Fixtures.Finite
        or else Long_Float (Real (N.Data)) = N.Data;
   end Exact;

   --  A whole-number argument of a row (year, month): finite, so exact.
   function Int_Arg (T : Fixtures.Table; R : Fixtures.Row; Name : String)
      return Integer
   is
      N : constant Fixtures.Number :=
        Fixtures.Parse (Fixtures.Field (T, R, Name), R.Line);
   begin
      return Integer (N.Data);
   end Int_Arg;

   function Value (X : Real) return Fixtures.Outcome is
     (Value => (Fixtures.Finite, Long_Float (X)),
      Fault => (Kind => Ricemath_Sky.Ok));

   function Failure (E : Ricemath_Sky.Error) return Fixtures.Outcome is
     (Value => (Kind => Fixtures.Missing, Data => 0.0), Fault => E);

   function Real_Out (G : Tm.Real_Results.Result) return Fixtures.Outcome is
     (if G.Ok then Value (G.Value) else Failure (G.Fault));

   function Call (T : Fixtures.Table; R : Fixtures.Row)
      return Fixtures.Outcome
   is
      Func : constant String := Fixtures.Field (T, R, "function");
      Var  : constant String := Fixtures.Field (T, R, "variant");
      function A (I : Positive) return Real is
        (Arg (T, R, "a" & Character'Val (48 + I)));
   begin
      if Func = "julian_day" then
         return Real_Out
           (Tm.Julian_Day (Int_Arg (T, R, "a1"), Int_Arg (T, R, "a2"), A (3)));
      elsif Func = "calendar_date" then
         declare
            G : constant Tm.Date_Results.Result := Tm.Calendar_Date (A (1));
         begin
            return (if not G.Ok then Failure (G.Fault)
                    elsif Var = "year" then Value (Real (G.Value.Year))
                    elsif Var = "month" then Value (Real (G.Value.Month))
                    else Value (G.Value.Day));
         end;
      elsif Func = "delta_t" then
         return Real_Out (Tm.Delta_T (A (1)));
      elsif Func = "tt_from_ut1" then
         return Real_Out (Tm.Tt_From_Ut1 (A (1), A (2)));
      else
         return Real_Out (Tm.Ut1_From_Tt (A (1), A (2)));
      end if;
   end Call;

   --  The f32 tolerance: an f32 Julian day resolves 0.25 day, so only the
   --  error kinds and a loose bound count.
   function Float_Tol (Func : String) return Long_Float is
     (if Func = "delta_t" then 1.0E-2 elsif Func = "julian_day" then 1.0
      else 1.0);

   --  The replay of all rows of one function: f64 with the tolerance of the
   --  row, f32 with Float_Tol and only the rows whose arguments are exact.
   procedure Replay (Func : String; Expected_Rows : Positive) is
      T : constant Fixtures.Table := Fixtures.Read (Fixture_Path);
      Counts : Fixtures.Report;
      Tol_Index : Positive := 1;
   begin
      for I in T.Columns.First_Index .. T.Columns.Last_Index loop
         if T.Columns.Element (I) = "tol" then
            Tol_Index := I;
         end if;
      end loop;
      for I in T.Rows.First_Index .. T.Rows.Last_Index loop
         declare
            R : Fixtures.Row := T.Rows.Element (I);
            Seen : Boolean := True;
         begin
            if Fixtures.Field (T, R, "function") = Func then
               for K in 1 .. 3 loop
                  declare
                     Name : constant String := "a" & Character'Val (48 + K);
                  begin
                     if Fixtures.Field (T, R, Name) /= "-"
                       and then not Exact (T, R, Name)
                     then
                        Seen := False;
                     end if;
                  end;
               end loop;
               if Seen then
                  if not Wide then
                     R.Fields.Replace_Element
                       (Tol_Index, Long_Float'Image (Long_Float'Max
                         (Float_Tol (Func), 1.0E-6 * abs Fixtures.Parse
                           (Fixtures.Field (T, R, "o")).Data)));
                  end if;
                  Fixtures.Check_Row (T, R, Call (T, R), Counts);
                  Assert (Counts.Failed = 0,
                          Func & " fixture line" & R.Line'Image & " fails");
               elsif Wide then
                  Assert (False, "f64 argument not exact");
               end if;
            end if;
         end;
      end loop;
      if Wide then
         Assert (Counts.Rows = Expected_Rows,
                 Func & " rows:" & Counts.Rows'Image);
      else
         Assert (Counts.Rows > 0, Func & " has no f32 row");
      end if;
   end Replay;

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay ("julian_day", 68);
      Replay ("calendar_date", 303);
      Replay ("delta_t", 32);
      Replay ("tt_from_ut1", 10);
      Replay ("ut1_from_tt", 10);
   end Test_Replay;

   --  Route P: every day of some whole years goes to the next Julian day and
   --  back (f64 only: an f32 Julian day resolves 0.25 day).
   procedure Test_Round_Trip (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Years : constant array (1 .. 9) of Integer :=
        [-4713, -1, 0, 1582, 1900, 2000, 2023, 2024, 9999];
   begin
      if not Wide then
         return;
      end if;
      for Year of Years loop
         for Month in 1 .. 12 loop
            for Day in 1 .. 28 loop
               declare
                  J : constant Tm.Real_Results.Result :=
                    Tm.Julian_Day (Year, Month, Real (Day) + 0.25);
                  D : constant Tm.Date_Results.Result :=
                    Tm.Calendar_Date (J.Value);
               begin
                  Assert (J.Ok and then D.Ok, "date gives an error");
                  Assert (D.Value.Year = Year and then D.Value.Month = Month,
                          "year or month lost");
                  Assert (abs (D.Value.Day - (Real (Day) + 0.25)) < 1.0E-9,
                          "day lost");
               end;
            end loop;
         end loop;
      end loop;
      declare
         A : constant Tm.Real_Results.Result := Tm.Julian_Day (2000, 1, 1.5);
         B : constant Tm.Real_Results.Result :=
           Tm.Julian_Day (-4713, 11, 24.5);
      begin
         Assert (A.Value = 2_451_545.0 and then B.Value = 0.0, "anchors");
      end;
   end Test_Round_Trip;

   --  Route P: leap years of the Gregorian rule.
   procedure Test_Leap_Years (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Bad : constant Tm.Real_Results.Result := Tm.Julian_Day (1900, 2, 29.0);
   begin
      Assert (Tm.Julian_Day (2000, 2, 29.0).Ok, "2000 is leap");
      Assert (Tm.Julian_Day (2024, 2, 29.5).Ok, "2024 is leap");
      Assert (not Bad.Ok and then Ricemath_Sky.Image (Bad.Fault.Name) = "day",
              "1900 is not leap");
      Assert (not Tm.Julian_Day (2100, 2, 29.0).Ok, "2100 is not leap");
      Assert (Tm.Julian_Day (0, 2, 29.0).Ok, "year 0 is leap");
   end Test_Leap_Years;

   --  Route P: the delta-T rule joins to 0.06 s after 1900 and steps by
   --  3.27 s at 1900 (design point C5). f64 only.
   procedure Test_Delta_T_Joins
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Joins : constant array (1 .. 7) of Real :=
        [1920.0, 1941.0, 1961.0, 1986.0, 2005.0, 2050.0, 2150.0];
   begin
      if not Wide then
         return;
      end if;
      for J of Joins loop
         Assert (abs (Tm.Delta_T (J - 1.0E-9).Value - Tm.Delta_T (J).Value)
                 < 0.06, "join" & J'Image);
      end loop;
      Assert (abs (Tm.Delta_T (1900.0).Value
                   - Tm.Delta_T (1900.0 - 1.0E-9).Value + 3.27) < 1.0E-6,
              "step at 1900");
   end Test_Delta_T_Joins;

   --  Route P: TT and UT1 are inverse to each other.
   procedure Test_Scales (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Jds : constant array (1 .. 3) of Real :=
        [2_451_545.0, 2_460_000.5, 2_300_000.25];
      Dts : constant array (1 .. 3) of Real := [63.86, 69.2, -5.0];
   begin
      for I in Jds'Range loop
         declare
            Tt : constant Tm.Real_Results.Result :=
              Tm.Tt_From_Ut1 (Jds (I), Dts (I));
            Back : constant Tm.Real_Results.Result :=
              Tm.Ut1_From_Tt (Tt.Value, Dts (I));
         begin
            Assert (Tt.Ok and then Back.Ok, "scale error");
            Assert (abs (Back.Value - Jds (I))
                    <= 2.0 * Real'Epsilon * Jds (I), "not inverse");
         end;
      end loop;
   end Test_Scales;

   --  The Rust examples of the weekday, the ordinal day, Easter and Unix
   --  time.
   procedure Test_Calendar_Rules
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Easter : constant Tm.Month_Day_Results.Result :=
        Tm.Gregorian_Easter (2024);
      Early  : constant Tm.Month_Day_Results.Result :=
        Tm.Gregorian_Easter (1582);
   begin
      Assert (Tm.Day_Of_Week (2_440_587.5).Value = 4, "Thursday");
      Assert (Tm.Day_Of_Year (2000, 12, 31).Value = 366, "ordinal day");
      Assert (Tm.Day_Of_Year (2001, 3, 1).Value = 60, "ordinal day, March");
      Assert (Easter.Ok and then Easter.Value.Month = 3
              and then Easter.Value.Day = 31, "Easter 2024");
      Assert (not Early.Ok and then Ricemath_Sky.Image (Early.Fault.Name) =
              "year", "Easter before 1583");
      Assert (Tm.Jd_From_Unix (0.0).Value = 2_440_587.5, "unix epoch");
      Assert (Tm.Unix_From_Jd (2_440_587.5).Value = 0.0, "unix epoch back");
      Assert (not Tm.Day_Of_Week (Real'Last).Ok, "weekday range");
      Assert (not Tm.Jd_From_Unix (Real'Last).Ok, "seconds range");
      Assert (not Tm.Day_Of_Year (2001, 2, 29).Ok, "ordinal day error");
   end Test_Calendar_Rules;

   --  The checks and their order, and the error text.
   procedure Test_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Y : constant Tm.Real_Results.Result := Tm.Julian_Day (10_000, 13, 0.0);
      Mo : constant Tm.Real_Results.Result := Tm.Julian_Day (2000, 13, 0.0);
      Dt : constant Tm.Real_Results.Result :=
        Tm.Tt_From_Ut1 (Sky.J2000, 1.0E7);
   begin
      Assert (not Y.Ok and then Ricemath_Sky.Image (Y.Fault.Name) = "year",
              "year first");
      Assert (not Mo.Ok and then Ricemath_Sky.Image (Mo.Fault.Name) =
              "month", "month second");
      Assert (not Dt.Ok and then Ricemath_Sky.Error_Text (Dt.Fault) =
              "invalid input delta_t: must be finite and at most 1e6 "
              & "seconds in magnitude", "error text");
   end Test_Errors;

   overriding procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay'Unrestricted_Access,
                        "replay time rows");
      Register_Routine (T, Test_Round_Trip'Unrestricted_Access,
                        "dates round trip");
      Register_Routine (T, Test_Leap_Years'Unrestricted_Access, "leap years");
      Register_Routine (T, Test_Delta_T_Joins'Unrestricted_Access,
                        "delta T joins");
      Register_Routine (T, Test_Scales'Unrestricted_Access,
                        "scales are inverse");
      Register_Routine (T, Test_Calendar_Rules'Unrestricted_Access,
                        "weekday, ordinal day, Easter, Unix time");
      Register_Routine (T, Test_Errors'Unrestricted_Access,
                        "errors and their order");
   end Register_Tests;

   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Time, digits" & Integer'Image (Real'Digits));
   end Name;

end Time_Tests;
