with AUnit.Assertions;
with Fixtures;
with Ricemath_Sky.Frames;
with Ricemath_Sky.Math;

package body Frames_Tests is

   use AUnit.Assertions;
   use type Ricemath_Sky.Error_Kind;

   package F is new Ricemath_Sky.Frames (Real, Sky);
   package M is new Ricemath_Sky.Math (Real);

   Wide : constant Boolean := Real'Digits > 10;
   Pi   : constant Real := Real (Sky.Pi_64);

   Fixture_Path : constant String := "../tests/fixtures/values.tsv";

   --  Tolerance of a property test: 1e-14 in f64, 1e-5 in f32.
   Eps : constant Real := (if Wide then 1.0E-14 else 1.0E-5);

   function Far (A, B : Real; Tol : Real) return Boolean is
     (abs (A - B) > Tol);

   --  One argument of a fixture row, as a Real. The text "-" is not used.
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
         when Fixtures.Finite           => return Real (N.Data);
         when Fixtures.Positive_Infinity => return Big;
         when Fixtures.Negative_Infinity => return -Big;
         when others                    => return Big - Big;
      end case;
   end Arg;

   --  True when the argument is not a number or survives the conversion.
   function Exact (T : Fixtures.Table; R : Fixtures.Row; Name : String)
      return Boolean
   is
      N : constant Fixtures.Number :=
        Fixtures.Parse (Fixtures.Field (T, R, Name), R.Line);
      use type Fixtures.Number_Kind;
   begin
      return N.Kind /= Fixtures.Finite
        or else Long_Float (Real (N.Data)) = N.Data;
   end Exact;

   function Value (X : Real) return Fixtures.Outcome is
     (Value => (Fixtures.Finite, Long_Float (X)),
      Fault => (Kind => Ricemath_Sky.Ok));

   function Failure (E : Ricemath_Sky.Error) return Fixtures.Outcome is
     (Value => (Kind => Fixtures.Missing, Data => 0.0), Fault => E);

   function Real_Out (G : F.Real_Results.Result) return Fixtures.Outcome is
     (if G.Ok then Value (G.Value) else Failure (G.Fault));

   --  The call of the function of the row, with its variant picking a field.
   function Call (T : Fixtures.Table; R : Fixtures.Row)
      return Fixtures.Outcome
   is
      Func : constant String := Fixtures.Field (T, R, "function");
      Var  : constant String := Fixtures.Field (T, R, "variant");
      function A (I : Positive) return Real is
        (Arg (T, R, "a" & Character'Val (48 + I)));
   begin
      if Func = "mean_obliquity" then
         return Real_Out (F.Mean_Obliquity (A (1)));
      elsif Func = "nutation" then
         declare
            G : constant F.Nutation_Results.Result := F.Nutation (A (1));
         begin
            return (if not G.Ok then Failure (G.Fault)
                    elsif Var = "longitude" then Value (G.Value.Longitude)
                    else Value (G.Value.Obliquity));
         end;
      elsif Func = "ecliptic_to_equatorial" then
         declare
            G : constant F.Equatorial_Results.Result :=
              F.Ecliptic_To_Equatorial (A (1), A (2), A (3));
         begin
            return (if not G.Ok then Failure (G.Fault)
                    elsif Var = "right_ascension"
                    then Value (G.Value.Right_Ascension)
                    else Value (G.Value.Declination));
         end;
      elsif Func = "equatorial_to_horizontal" then
         declare
            G : constant F.Horizontal_Results.Result :=
              F.Equatorial_To_Horizontal (A (1), A (2), A (3));
         begin
            return (if not G.Ok then Failure (G.Fault)
                    elsif Var = "azimuth" then Value (G.Value.Azimuth)
                    else Value (G.Value.Altitude));
         end;
      elsif Func = "greenwich_mean_sidereal_time" then
         return Real_Out (F.Greenwich_Mean_Sidereal_Time (A (1)));
      elsif Func = "greenwich_apparent_sidereal_time" then
         return Real_Out (F.Greenwich_Apparent_Sidereal_Time (A (1), A (2)));
      else
         return Real_Out (F.Angular_Separation (A (1), A (2), A (3), A (4)));
      end if;
   end Call;

   --  The f32 tolerance of a function: rounding of the f32 arguments and
   --  results is far above the f64 bound of the row. A sidereal time of an f32
   --  Julian day has no useful digit, so only its range and error kind count.
   function Float_Tol (Func : String) return Long_Float is
     (if Func'Length >= 9 and then Func (Func'First .. Func'First + 8) =
        "greenwich" then 7.0 else 1.0E-4);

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
               for K in 1 .. 7 loop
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
                       (Tol_Index, Float_Tol (Func)'Image);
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

   procedure Test_Obliquity_Nutation
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Replay ("mean_obliquity", 32);
      Replay ("nutation", 64);
   end Test_Obliquity_Nutation;

   procedure Test_Rotations (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay ("ecliptic_to_equatorial", 332);
      Replay ("equatorial_to_horizontal", 564);
   end Test_Rotations;

   procedure Test_Sidereal_Separation
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Replay ("greenwich_mean_sidereal_time", 42);
      Replay ("greenwich_apparent_sidereal_time", 44);
      Replay ("angular_separation", 33);
   end Test_Sidereal_Separation;

   --  Route P: the rotation by -e takes the direction back to the ecliptic.
   procedure Test_Inverse (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Ls : constant array (1 .. 4) of Real := [0.3, 2.0, 5.5, 4.0];
      Bs : constant array (1 .. 4) of Real := [0.1, -1.0, 1.4, 0.0];
      Tau : constant Real := 2.0 * Pi;
   begin
      for I in Ls'Range loop
         declare
            Q : constant F.Equatorial_Results.Result :=
              F.Ecliptic_To_Equatorial (Ls (I), Bs (I), 0.409);
            B : constant F.Equatorial_Results.Result :=
              F.Ecliptic_To_Equatorial
                (Q.Value.Right_Ascension, Q.Value.Declination, -0.409);
            D : constant Real :=
              M.Modulo (B.Value.Right_Ascension - Ls (I), Tau);
            Dw : constant Real := (if D < 0.0 then D + Tau else D);
         begin
            Assert (Q.Ok and then B.Ok, "inverse rotation gives an error");
            Assert (not Far (B.Value.Declination, Bs (I), Eps),
                    "declination not restored");
            Assert (Real'Min (Dw, Tau - Dw) < Eps, "longitude not restored");
         end;
      end loop;
   end Test_Inverse;

   --  Route P: on the meridian the altitude is pi/2 - |latitude - dec|.
   procedure Test_Meridian (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Decs : constant array (1 .. 3) of Real := [0.2, -0.5, 1.0];
      Lats : constant array (1 .. 3) of Real := [0.9, 0.3, -0.2];
   begin
      for I in Decs'Range loop
         declare
            H : constant F.Horizontal_Results.Result :=
              F.Equatorial_To_Horizontal (0.0, Decs (I), Lats (I));
            Want : constant Real := Pi / 2.0 - abs (Lats (I) - Decs (I));
         begin
            Assert (H.Ok, "meridian gives an error");
            Assert (not Far (H.Value.Altitude, Want, Eps), "altitude");
            Assert (Real'Min (H.Value.Azimuth, abs (H.Value.Azimuth - Pi))
                    < Eps, "azimuth is not 0 or pi");
         end;
      end loop;
   end Test_Meridian;

   --  Route P: the separation is symmetric, is the latitude difference on a
   --  meridian and is pi for opposite directions.
   procedure Test_Separation (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      S1 : constant F.Real_Results.Result :=
        F.Angular_Separation (0.4, 0.2, 2.9, -0.7);
      S2 : constant F.Real_Results.Result :=
        F.Angular_Separation (2.9, -0.7, 0.4, 0.2);
      Mer : constant F.Real_Results.Result :=
        F.Angular_Separation (1.0, 0.1, 1.0, 0.6);
      Opp : constant F.Real_Results.Result :=
        F.Angular_Separation (1.0, 0.3, 1.0 + Pi, -0.3);
   begin
      Assert (S1.Ok and S2.Ok and Mer.Ok and Opp.Ok, "separation error");
      Assert (not Far (S1.Value, S2.Value, Eps), "not symmetric");
      Assert (not Far (Mer.Value, 0.5, Eps), "meridian separation");
      Assert (not Far (Opp.Value, Pi, Eps), "opposite separation");
   end Test_Separation;

   --  Route P: the obliquity falls by about 46.8 arcsec per century.
   procedure Test_Obliquity_Rate (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      A : constant F.Real_Results.Result :=
        F.Mean_Obliquity (Sky.J2000 - 18_262.5);
      B : constant F.Real_Results.Result :=
        F.Mean_Obliquity (Sky.J2000 + 18_262.5);
      Rate : constant Real := (A.Value - B.Value) * 206_264.806;
   begin
      Assert (A.Ok and B.Ok, "obliquity error");
      Assert (abs (Rate - 46.815) < (if Wide then 0.01 else 0.05),
              "rate" & Rate'Image);
   end Test_Obliquity_Rate;

   --  Route P: one solar day adds 2 pi * 0.00273790935 (f64 only: an f32
   --  Julian day near 2.46e6 has a step of 0.25 day).
   procedure Test_Sidereal_Day (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      A : constant F.Real_Results.Result :=
        F.Greenwich_Mean_Sidereal_Time (2_460_000.5);
      B : constant F.Real_Results.Result :=
        F.Greenwich_Mean_Sidereal_Time (2_460_001.5);
      Tau : constant Real := 2.0 * Pi;
      Step : constant Real := M.Wrap_Tau (B.Value - A.Value);
   begin
      if Wide then
         Assert (abs (Step - Tau * 0.002_737_909_35) < 1.0E-9, "step");
      else
         Assert (A.Ok and B.Ok, "sidereal day error");
      end if;
   end Test_Sidereal_Day;

   --  The checks and their order: the first bad input names the error.
   procedure Test_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Big : Real := Real'Last;
      G : F.Equatorial_Results.Result;
      J : F.Real_Results.Result;
   begin
      Big := Big * Real'Max (2.0, Big / Big);
      G := F.Ecliptic_To_Equatorial (Big, 2.0, 3.0);
      Assert (not G.Ok and then Ricemath_Sky.Image (G.Fault.Name) =
              "longitude", "longitude first");
      G := F.Ecliptic_To_Equatorial (0.0, 2.0, 3.0);
      Assert (not G.Ok and then Ricemath_Sky.Image (G.Fault.Name) =
              "latitude", "latitude second");
      J := F.Greenwich_Apparent_Sidereal_Time (Sky.J2000, Big);
      Assert (not J.Ok and then Ricemath_Sky.Image (J.Fault.Name) =
              "jd_tt", "jd_tt after jd_ut1");
      J := F.Mean_Obliquity (Sky.J2000 + Sky.Jd_Span + 1.0E4);
      Assert (not J.Ok and then Ricemath_Sky.Error_Text (J.Fault) =
              "invalid input jd_tt: must be finite and within 365250 days "
              & "of J2000.0", "error text");
   end Test_Errors;

   overriding procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Obliquity_Nutation'Unrestricted_Access,
                        "replay obliquity and nutation");
      Register_Routine (T, Test_Rotations'Unrestricted_Access,
                        "replay rotations");
      Register_Routine (T, Test_Sidereal_Separation'Unrestricted_Access,
                        "replay sidereal time and separation");
      Register_Routine (T, Test_Inverse'Unrestricted_Access,
                        "ecliptic rotation is inverse");
      Register_Routine (T, Test_Meridian'Unrestricted_Access,
                        "meridian altitude");
      Register_Routine (T, Test_Separation'Unrestricted_Access,
                        "separation properties");
      Register_Routine (T, Test_Obliquity_Rate'Unrestricted_Access,
                        "obliquity rate");
      Register_Routine (T, Test_Sidereal_Day'Unrestricted_Access,
                        "sidereal day");
      Register_Routine (T, Test_Errors'Unrestricted_Access,
                        "errors and their order");
   end Register_Tests;

   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Frames, digits" & Integer'Image (Real'Digits));
   end Name;

end Frames_Tests;
