with AUnit.Assertions;
with Fixtures;
with Sky_Tests;
with Ricemath_Sky.Phases;
package body Phase_Tests is
   use AUnit.Assertions;
   use type Sky.Quarter;
   package P is new Ricemath_Sky.Phases (Real, Sky);
   package Shared is new Sky_Tests (Real, Sky);
   Wide : constant Boolean := Real'Digits > 10;
   function Call (Tab : Fixtures.Table; R : Fixtures.Row)
      return Fixtures.Outcome
   is
      Jd : constant Real := Shared.Arg (Tab, R, "a1");
      V : constant String := Fixtures.Field (Tab, R, "variant");
   begin
      if Fixtures.Field (Tab, R, "function") = "moon_illumination" then
         declare
            G : constant P.Illumination_Results.Result :=
              P.Moon_Illumination (Jd);
         begin
            return (if not G.Ok then Shared.Failure (G.Fault)
              else Shared.Value
                (if V = "elongation" then G.Value.Elongation
                 elsif V = "phase_angle" then G.Value.Phase_Angle
                 else G.Value.Illuminated_Fraction));
         end;
      else
         declare
            G : constant P.Quarter_Results.Result := P.Next_Moon_Quarter (Jd);
         begin
            return (if not G.Ok then Shared.Failure (G.Fault)
              else Shared.Value (if V = "quarter"
                then Real (Sky.Quarter'Pos (G.Value.Phase))
                else G.Value.Jd_Tt));
         end;
      end if;
   end Call;
   --  Given fixture rows, replay all f64 rows and exact-input f32 rows.
   --  No Rust f32 replay exists: use 0.02*max(1,abs(o)); quarters stay exact.
   --  f32 event times use the relative bound 2*epsilon*abs(o).
   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab : constant Fixtures.Table :=
        Fixtures.Read ("../tests/fixtures/values.tsv");
      Counts : Fixtures.Report;
      Seen : Boolean;
   begin
      for Row of Tab.Rows loop
         declare
            R : Fixtures.Row := Row;
            Fn : constant String := Fixtures.Field (Tab, R, "function");
            N : constant Fixtures.Number :=
              Fixtures.Parse (Fixtures.Field (Tab, R, "a1"));
            use type Fixtures.Number_Kind;
         begin
            if Fn = "moon_illumination" or Fn = "next_moon_quarter" then
               Seen := Wide or else N.Kind /= Fixtures.Finite
                 or else Long_Float (Real (N.Data)) = N.Data;
               if Seen then
                  if not Wide and then
                    Fixtures.Field (Tab, R, "error") = "-"
                  then
                     for I in Tab.Columns.First_Index ..
                       Tab.Columns.Last_Index
                     loop
                        if Tab.Columns.Element (I) = "tol" then
                           declare
                              V : constant String :=
                                Fixtures.Field (Tab, R, "variant");
                              O : constant Long_Float := Fixtures.Parse
                                (Fixtures.Field (Tab, R, "o")).Data;
                              Bound : constant Long_Float :=
                                (if V = "quarter" then 0.0
                                 elsif V = "jd_tt" then
                                   2.0 * Long_Float (Real'Model_Epsilon)
                                   * abs O
                                 else 0.02 * Long_Float'Max (1.0, abs O));
                           begin
                              R.Fields.Replace_Element (I, Bound'Image);
                           end;
                        end if;
                     end loop;
                  end if;
                  Fixtures.Check_Row (Tab, R, Call (Tab, R), Counts);
                  Assert (Counts.Failed = 0, Fn & " line" & R.Line'Image);
               end if;
            end if;
         end;
      end loop;
      Assert (Counts.Rows = (if Wide then 187 else 40), "row coverage");
   end Replay;
   --  Given two epochs, successive quarters cycle and bound illumination.
   --  This ports the four Rust property tests, including the wrap search.
   procedure Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      type Epochs is array (Positive range <>) of Real;
      Cursor, Previous_New, Fraction : Real;
      New_Count, Full_Count, First : Natural;
      Q, Before : Sky.Moon_Quarter;
      Offset : constant Real := (if Wide then 1.0E-3 else 0.5);
   begin
      for Start of Epochs'[2_451_545.0, 2_460_000.0] loop
         Cursor := Start;
         Previous_New := 0.0;
         New_Count := 0;
         Full_Count := 0;
         First := Sky.Quarter'Pos (P.Next_Moon_Quarter (Cursor).Value.Phase);
         for I in 0 .. 7 loop
            Q := P.Next_Moon_Quarter (Cursor).Value;
            Assert (Sky.Quarter'Pos (Q.Phase) = (First + I) mod 4, "cycle");
            Assert (Q.Jd_Tt > Cursor, "strictly after start");
            if I = 0 then
               Assert (Q.Jd_Tt - Cursor < 8.0, "epoch quarter within 8 days");
            end if;
            Before := P.Next_Moon_Quarter (Q.Jd_Tt - Offset).Value;
            Assert (Before.Phase = Q.Phase and then
              abs (Before.Jd_Tt - Q.Jd_Tt) <
                (if Wide then 1.0E-8 else 0.5), "before wrap");
            Fraction := P.Moon_Illumination (Q.Jd_Tt).Value
              .Illuminated_Fraction;
            if Q.Phase = Sky.New_Moon then
               Assert (Fraction < 0.01, "new fraction");
               if New_Count > 0 then
                  Assert (Q.Jd_Tt - Previous_New in
                    (if Wide then 29.2 else 29.0) ..
                    (if Wide then 29.9 else 30.0), "synodic month");
               end if;
               Previous_New := Q.Jd_Tt;
               New_Count := New_Count + 1;
            elsif Q.Phase = Sky.Full then
               Assert (Fraction > 0.99, "full fraction");
               Full_Count := Full_Count + 1;
            end if;
            Cursor := Q.Jd_Tt + Offset;
         end loop;
         Assert (New_Count = 2 and Full_Count = 2, "new/full coverage");
      end loop;
   end Properties;
   --  Given the last model day, when a scan needs later samples, it
   --  returns the first invalid jd_tt rather than an event or exception.
   procedure Boundary (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use type Ricemath_Sky.Error_Kind;
      Last : constant Real := Sky.J2000 + Sky.Jd_Span;
      G : constant P.Quarter_Results.Result := P.Next_Moon_Quarter (Last);
      H : constant P.Illumination_Results.Result :=
        P.Moon_Illumination (Last + 1.0);
   begin
      Assert (not G.Ok and then G.Fault.Kind = Ricemath_Sky.Invalid_Input
        and then Ricemath_Sky.Image (G.Fault.Name) = "jd_tt"
        and then Ricemath_Sky.Image (G.Fault.Reason) =
          "must be finite and within 365250 days of J2000.0",
          "sample boundary");
      Assert (not H.Ok and then H.Fault.Kind = Ricemath_Sky.Invalid_Input
        and then Ricemath_Sky.Image (H.Fault.Name) = "jd_tt",
        "illumination boundary");
   end Boundary;
   overriding procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Boundary'Unrestricted_Access, "phase boundary");
      Register_Routine (T, Replay'Unrestricted_Access, "phase fixture replay");
      Register_Routine (T, Properties'Unrestricted_Access, "phase properties");
   end Register_Tests;
   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format (if Wide then "phases f64" else "phases f32");
   end Name;
end Phase_Tests;
