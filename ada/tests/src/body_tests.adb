with AUnit.Assertions;
with Fixtures;
with Ricemath_Sky.Sun;
with Ricemath_Sky.Moon;
with Ricemath_Sky.Moon_Events;
package body Body_Tests is
   use AUnit.Assertions;
   package S is new Ricemath_Sky.Sun (Real, Sky);
   package M is new Ricemath_Sky.Moon (Real, Sky);
   package E is new Ricemath_Sky.Moon_Events (Real, Sky);

   function Call (T : Fixtures.Table; R : Fixtures.Row)
      return Fixtures.Outcome
   is
      Fn : constant String := Fixtures.Field (T, R, "function");
      V : constant String := Fixtures.Field (T, R, "variant");
      function A (I : Positive) return Real is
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
      end A;
      function Value (X : Real) return Fixtures.Outcome is
        (((Fixtures.Finite, Long_Float (X)), (Kind => Ricemath_Sky.Ok)));
      function Fault (X : Ricemath_Sky.Error) return Fixtures.Outcome is
        (((Fixtures.Missing, 0.0), X));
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
            if Fn = "sun_position" or Fn = "moon_position"
              or Fn = "moon_rise_set"
            then
               Fixtures.Check_Row (Tab, R, Call (Tab, R), Counts);
               Assert (Counts.Failed = 0, Fn & " line" & R.Line'Image);
            end if;
         end;
      end loop;
      Assert (Counts.Rows = 672, "all position and event rows");
   end Replay;

   overriding procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Replay'Unrestricted_Access, "body fixture replay");
   end Register_Tests;
   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Bodies, digits" & Integer'Image (Real'Digits));
   end Name;
end Body_Tests;
