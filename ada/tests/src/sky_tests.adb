with AUnit.Assertions;
with Fixtures;
with Ricemath_Sky.Illumination;
with Ricemath_Sky.Parallax;
with Ricemath_Sky.Refraction;
with Ricemath_Sky.Math;

package body Sky_Tests is

   use AUnit.Assertions;
   use type Ricemath_Sky.Error_Kind;

   package I is new Ricemath_Sky.Illumination (Real, Sky);
   package P is new Ricemath_Sky.Parallax (Real, Sky);
   package R is new Ricemath_Sky.Refraction (Real, Sky);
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

   function Real_Out (G : I.Result) return Fixtures.Outcome is
     (if G.Ok then Value (G.Value) else Failure (G.Fault));

   function Refr_Out (G : R.Result) return Fixtures.Outcome is
     (if G.Ok then Value (G.Value) else Failure (G.Fault));

   --  The call of the function of the row, with its variant picking a field.
   function Call (T : Fixtures.Table; Row : Fixtures.Row)
      return Fixtures.Outcome
   is
      Func : constant String := Fixtures.Field (T, Row, "function");
      Var  : constant String := Fixtures.Field (T, Row, "variant");
      function A (K : Positive) return Real is
        (Arg (T, Row, "a" & Character'Val (48 + K)));
   begin
      if Func = "phase_angle" then
         return Real_Out (I.Phase_Angle (A (1), A (2), A (3)));
      elsif Func = "illuminated_fraction" then
         return Real_Out (I.Illuminated_Fraction (A (1)));
      elsif Func = "bright_limb_angle" then
         return Real_Out (I.Bright_Limb_Angle (A (1), A (2), A (3), A (4)));
      elsif Func = "geocentric_observer" then
         declare
            G : constant P.Observer_Results.Result :=
              P.Geocentric_Observer (A (1), A (2));
         begin
            return (if not G.Ok then Failure (G.Fault)
                    elsif Var = "rho_sin" then Value (G.Value.Rho_Sin)
                    else Value (G.Value.Rho_Cos));
         end;
      elsif Func = "topocentric_equatorial" then
         declare
            G : constant P.Equatorial_Results.Result :=
              P.Topocentric_Equatorial (A (1), A (2), A (3), A (4), A (5),
                                        A (6));
         begin
            return (if not G.Ok then Failure (G.Fault)
                    elsif Var = "right_ascension"
                    then Value (G.Value.Right_Ascension)
                    else Value (G.Value.Declination));
         end;
      elsif Func = "refraction_from_apparent" then
         return Refr_Out (R.Refraction_From_Apparent (A (1), A (2), A (3)));
      else
         return Refr_Out (R.Refraction_From_True (A (1), A (2), A (3)));
      end if;
   end Call;

   --  The f32 tolerance: rounding of f32 arguments and results is far above
   --  the f64 bound of the row.
   function Float_Tol (Func : String) return Long_Float is
     (if Func'Length >= 10 and then Func (Func'First .. Func'First + 9) =
        "refraction" then 1.0E-2 else 1.0E-3);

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

   procedure Test_Illumination
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Replay ("phase_angle", 35);
      Replay ("illuminated_fraction", 14);
      Replay ("bright_limb_angle", 24);
   end Test_Illumination;

   procedure Test_Parallax (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay ("geocentric_observer", 90);
      Replay ("topocentric_equatorial", 254);
   end Test_Parallax;

   procedure Test_Refraction (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay ("refraction_from_apparent", 67);
      Replay ("refraction_from_true", 67);
   end Test_Refraction;

   --  Rust tests of the modules: full, new and half Moon, limb, observer.
   procedure Test_Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      New_Moon : constant I.Result := I.Phase_Angle (0.0, 1.5E8, 4.0E5);
      Full     : constant I.Result := I.Illuminated_Fraction (0.0);
      Half     : constant I.Result := I.Illuminated_Fraction (Pi / 2.0);
      Limb     : constant I.Result :=
        I.Bright_Limb_Angle (1.0, 0.4, 1.0, 0.0);
      Ref      : constant R.Result :=
        R.Refraction_From_Apparent (0.0, 1010.0, 10.0);
      Obs      : constant P.Observer_Results.Result :=
        P.Geocentric_Observer (0.0, 0.0);
   begin
      Assert (New_Moon.Ok and then not Far (New_Moon.Value, Pi, Eps),
              "new Moon phase angle is pi");
      Assert (Full.Ok and then not Far (Full.Value, 1.0, Eps), "full Moon");
      Assert (Half.Ok and then not Far (Half.Value, 0.5, Eps), "half Moon");
      Assert (Limb.Ok and then abs Limb.Value < Eps, "limb angle is 0");
      Assert (Ref.Ok and then Ref.Value > 0.0 and then Ref.Value < 0.02,
              "horizon refraction is positive and small");
      Assert (Obs.Ok and then not Far (Obs.Value.Rho_Cos, 1.0, Eps)
              and then abs Obs.Value.Rho_Sin < Eps, "observer on equator");
   end Test_Properties;

   procedure Test_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Big : Real := Real'Last;
      A : I.Result;
      B : P.Equatorial_Results.Result;
      C : R.Result;
   begin
      Big := Big * Real'Max (2.0, Big / Big);
      A := I.Phase_Angle (4.0, Big, 0.0);
      Assert (not A.Ok and then Ricemath_Sky.Image (A.Fault.Name) =
              "elongation", "elongation first");
      A := I.Phase_Angle (1.0, 1.0, 0.0);
      Assert (not A.Ok and then Ricemath_Sky.Image (A.Fault.Name) =
              "moon_distance_km", "moon distance last");
      A := I.Illuminated_Fraction (-0.1);
      Assert (not A.Ok and then Ricemath_Sky.Error_Text (A.Fault) =
              "invalid input phase_angle: must be finite and in [0, pi]",
              "error text");
      B := P.Topocentric_Equatorial (0.0, 0.0, 100.0, 5.0, 0.0, 0.0);
      Assert (not B.Ok and then Ricemath_Sky.Image (B.Fault.Name) =
              "distance_km", "distance before latitude");
      C := R.Refraction_From_True (0.1, -1.0, -300.0);
      Assert (not C.Ok and then Ricemath_Sky.Image (C.Fault.Name) =
              "pressure_hpa", "pressure before temperature");
   end Test_Errors;

   overriding procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Illumination'Unrestricted_Access,
                        "replay illumination");
      Register_Routine (T, Test_Parallax'Unrestricted_Access,
                        "replay parallax");
      Register_Routine (T, Test_Refraction'Unrestricted_Access,
                        "replay refraction");
      Register_Routine (T, Test_Properties'Unrestricted_Access,
                        "properties");
      Register_Routine (T, Test_Errors'Unrestricted_Access,
                        "errors and their order");
   end Register_Tests;

   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format
        ("Illumination, parallax, refraction, digits"
         & Integer'Image (Real'Digits));
   end Name;

end Sky_Tests;
