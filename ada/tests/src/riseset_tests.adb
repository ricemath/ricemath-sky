with AUnit.Assertions;
with Fixtures;
with Ricemath_Sky.Frames;
with Ricemath_Sky.Riseset;

package body Riseset_Tests is

   use AUnit.Assertions;
   use type Ricemath_Sky.Error_Kind;

   package Rs is new Ricemath_Sky.Riseset (Real, Sky);
   package F is new Ricemath_Sky.Frames (Real, Sky);

   Wide : constant Boolean := Real'Digits > 10;
   Pi   : constant Real := Real (Sky.Pi_64);

   Fixture_Path : constant String := "../tests/fixtures/values.tsv";

   --  The fixed body of the test in progress: the callback returns it.
   Current : Sky.Body_State := (0.0, 0.0, 0.0);

   function Fixed_Body (Jd_Tt : Real) return Rs.Body_Results.Result is
      pragma Unreferenced (Jd_Tt);
   begin
      return (Ok => True, Value => Current);
   end Fixed_Body;

   function Failing_Body (Jd_Tt : Real) return Rs.Body_Results.Result is
      pragma Unreferenced (Jd_Tt);
   begin
      return (Ok => False,
              Fault => Ricemath_Sky.No_Value_Error ("body failed"));
   end Failing_Body;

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

   function Event_Out
     (Slot : Sky.Optional_Time) return Fixtures.Outcome is
     (if Slot.Present
      then (Value => (Fixtures.Finite, Long_Float (Slot.Jd)),
            Fault => (Kind => Ricemath_Sky.Ok))
      else (Value => (Kind => Fixtures.Missing, Data => 0.0),
            Fault => (Kind => Ricemath_Sky.Ok)));

   function Call (T : Fixtures.Table; R : Fixtures.Row)
      return Fixtures.Outcome
   is
      Var : constant String := Fixtures.Field (T, R, "variant");
      function A (I : Positive) return Real is
        (Arg (T, R, "a" & Character'Val (48 + I)));
   begin
      Current := (A (5), A (6), A (7));
      declare
         G : constant Rs.Events_Results.Result :=
           Rs.Rise_Transit_Set (A (1), A (2), A (3), A (4),
                                Fixed_Body'Access);
      begin
         if not G.Ok then
            return (Value => (Kind => Fixtures.Missing, Data => 0.0),
                    Fault => G.Fault);
         end if;
         return Event_Out (if Var = "rise" then G.Value.Rise
                           elsif Var = "transit" then G.Value.Transit
                           else G.Value.The_Set);
      end;
   end Call;

   --  The replay of all rows. The f32 replay keeps the rows whose arguments
   --  are exact. An f32 Julian day resolves 0.25 day, so the f32 events are
   --  too coarse to compare: an f32 row counts when the error kind matches,
   --  and a value row when the call gives no error.
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab : constant Fixtures.Table := Fixtures.Read (Fixture_Path);
      Counts : Fixtures.Report;
      Seen : Natural := 0;
   begin
      for I in Tab.Rows.First_Index .. Tab.Rows.Last_Index loop
         declare
            R : constant Fixtures.Row := Tab.Rows.Element (I);
            Exact_Row : Boolean := True;
         begin
            if Fixtures.Field (Tab, R, "function") = "rise_transit_set" then
               for K in 1 .. 7 loop
                  declare
                     Name : constant String := "a" & Character'Val (48 + K);
                  begin
                     Exact_Row := Exact_Row and then
                       (Fixtures.Field (Tab, R, Name) = "-"
                        or else Exact (Tab, R, Name));
                  end;
               end loop;
               if Wide then
                  Fixtures.Check_Row (Tab, R, Call (Tab, R), Counts);
                  Assert (Counts.Failed = 0,
                          "rise_transit_set line" & R.Line'Image & " fails");
               elsif Exact_Row and then Fixtures.Field (Tab, R, "error") /= "-"
                 and then Fixtures.Field (Tab, R, "error") /= "Absent"
               then
                  Fixtures.Check_Row (Tab, R, Call (Tab, R), Counts);
                  Assert (Counts.Failed = 0,
                          "f32 error line" & R.Line'Image & " fails");
               elsif Exact_Row then
                  declare
                     Got : constant Fixtures.Outcome := Call (Tab, R);
                  begin
                     Seen := Seen + 1;
                     Assert (Got.Fault.Kind = Ricemath_Sky.Ok,
                             "f32 value line" & R.Line'Image & " errors");
                  end;
               end if;
            end if;
         end;
      end loop;
      if Wide then
         Assert (Counts.Rows = 96, "rows:" & Counts.Rows'Image);
      else
         --  No fixed-body fixture has fully representable f32 inputs.
         --  The other routines test f32 values and all input errors.
         Assert (Counts.Rows = 0 and then Seen = 0,
                 "f32 fixture eligibility changed");
      end if;
   end Test_Replay;

   --  Events of one fixed equatorial body (declination 0, altitude 0).
   function Equator_Day (Start, Ra : Real) return Sky.Day_Events is
   begin
      Current := (Ra, 0.0, 0.0);
      return Rs.Rise_Transit_Set (Start, 0.0, 0.0, 0.0,
                                  Fixed_Body'Access).Value;
   end Equator_Day;

   --  The right ascension that puts the hour angle at 2.5 rad at Start.
   function Ra_Down_At (Start : Real) return Real is
     (F.Greenwich_Apparent_Sidereal_Time (Start, Start).Value - 2.5);

   --  Route P: on the equator the body is up for half a sidereal day.
   procedure Test_Half_Day (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Start : constant Real := 2_451_545.0;
      E : constant Sky.Day_Events := Equator_Day (Start, Ra_Down_At (Start));
   begin
      Assert (E.Rise.Present and then E.The_Set.Present, "no rise or set");
      if Wide then
         Assert (abs ((E.The_Set.Jd - E.Rise.Jd) - 0.5 / 1.002_737_909_35)
                 < 1.0E-6, "the body is not up for half a sidereal day");
      end if;
   end Test_Half_Day;

   --  Route P: declination 1.4 seen from latitude 1.0 has a transit only.
   procedure Test_Circumpolar (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Current := (0.0, 1.4, 0.0);
      declare
         G : constant Rs.Events_Results.Result :=
           Rs.Rise_Transit_Set (2_451_545.0, 0.0, 1.0, 0.0,
                                Fixed_Body'Access);
      begin
         Assert (G.Ok, "circumpolar gives an error");
         Assert (not G.Value.Rise.Present and then not G.Value.The_Set.Present,
                 "a circumpolar body rises or sets");
         Assert (G.Value.Transit.Present, "no transit");
      end;
      Current := (0.0, Pi / 2.0, 0.0);
      declare
         G : constant Rs.Events_Results.Result :=
           Rs.Rise_Transit_Set (2_451_545.0, 0.0, 1.0, 0.0,
                                Fixed_Body'Access);
      begin
         Assert (G.Ok and then not G.Value.Rise.Present
                 and then not G.Value.The_Set.Present, "pole body");
      end;
   end Test_Circumpolar;

   --  Route P: the next day's rise is one sidereal day later (f64 only).
   procedure Test_Next_Day (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Start : constant Real := 2_451_545.0;
      Ra    : constant Real := Ra_Down_At (Start);
      Today : constant Sky.Day_Events := Equator_Day (Start, Ra);
      Next  : constant Sky.Day_Events := Equator_Day (Start + 1.0, Ra);
   begin
      if Wide then
         Assert (Today.Rise.Present and then Next.Rise.Present, "no rise");
         Assert (abs ((Next.Rise.Jd - Today.Rise.Jd) - 0.997_27) < 1.0E-6,
                 "the gap is not a sidereal day");
      end if;
   end Test_Next_Day;

   --  An error from the body, an invalid body state, and the input checks
   --  in their order.
   procedure Test_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Big : Real := Real'Last;
      Bad : Sky.Body_State := (0.0, 0.0, 0.0);
      G   : Rs.Events_Results.Result;
   begin
      Big := Big * Real'Max (2.0, Big / Big);
      G := Rs.Rise_Transit_Set (2_451_545.0, 0.0, 0.0, 0.0,
                                Failing_Body'Access);
      Assert (not G.Ok and then G.Fault.Kind = Ricemath_Sky.No_Value
              and then Ricemath_Sky.Error_Text (G.Fault) /= "",
              "the body error is returned as it is");
      for K in 1 .. 4 loop
         Bad := (0.0, 0.0, 0.0);
         case K is
            when 1 => Bad.Right_Ascension := Big - Big;
            when 2 => Bad.Declination := Big - Big;
            when 3 => Bad.Standard_Altitude := Big - Big;
            when others => Bad.Declination := Pi / 2.0 + 0.1;
         end case;
         Current := Bad;
         G := Rs.Rise_Transit_Set (2_451_545.0, 0.0, 0.0, 0.0,
                                   Fixed_Body'Access);
         Assert (not G.Ok and then G.Fault.Kind = Ricemath_Sky.No_Value,
                 "an invalid body field is not rejected");
      end loop;
      G := Rs.Rise_Transit_Set (Big, 1.0E7, 5.0, 9.0, Fixed_Body'Access);
      Assert (Ricemath_Sky.Image (G.Fault.Name) = "jd_ut1_start", "jd first");
      G := Rs.Rise_Transit_Set (2_451_545.0, 1.0E7, 5.0, 9.0,
                                Fixed_Body'Access);
      Assert (Ricemath_Sky.Image (G.Fault.Name) = "delta_t", "delta_t second");
      G := Rs.Rise_Transit_Set (2_451_545.0, 0.0, 5.0, 9.0,
                                Fixed_Body'Access);
      Assert (Ricemath_Sky.Image (G.Fault.Name) = "latitude", "latitude");
      G := Rs.Rise_Transit_Set (2_451_545.0, 0.0, 0.5, 9.0,
                                Fixed_Body'Access);
      Assert (Ricemath_Sky.Error_Text (G.Fault) =
              "invalid input longitude: must be finite and at most 2 pi in "
              & "magnitude", "longitude text");
   end Test_Errors;

   overriding procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay'Unrestricted_Access,
                        "replay rise, transit and set rows");
      Register_Routine (T, Test_Half_Day'Unrestricted_Access,
                        "equator is up for half a sidereal day");
      Register_Routine (T, Test_Circumpolar'Unrestricted_Access,
                        "circumpolar body has a transit only");
      Register_Routine (T, Test_Next_Day'Unrestricted_Access,
                        "next day is one sidereal day later");
      Register_Routine (T, Test_Errors'Unrestricted_Access,
                        "errors and their order");
   end Register_Tests;

   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Riseset, digits" & Integer'Image (Real'Digits));
   end Name;

end Riseset_Tests;
