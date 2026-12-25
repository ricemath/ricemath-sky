with Ada.Exceptions;
with Ada.Numerics.Generic_Elementary_Functions;
with AUnit.Assertions;
with Ricemath_Sky.Types;
with Ricemath_Sky.Refraction;
with Ricemath_Sky.Time;
with Ricemath_Sky.Frames;
with Ricemath_Sky.Illumination;
with Ricemath_Sky.Sun;
with Ricemath_Sky.Moon;
with Ricemath_Sky.Parallax;
with Ricemath_Sky.Phases;
with Ricemath_Sky.Sun_Events;

package body Uncertain_Tests is

   use AUnit.Assertions;

   package Sky is new Ricemath_Sky.Types (Long_Float);
   package R is new Ricemath_Sky.Refraction (Long_Float, Sky);
   package Tm is new Ricemath_Sky.Time (Long_Float, Sky);
   package Fr is new Ricemath_Sky.Frames (Long_Float, Sky);
   package Sn is new Ricemath_Sky.Sun (Long_Float, Sky);
   package Il is new Ricemath_Sky.Illumination (Long_Float, Sky);
   package Mn is new Ricemath_Sky.Moon (Long_Float, Sky);
   package Pa is new Ricemath_Sky.Parallax (Long_Float, Sky);
   package Ph is new Ricemath_Sky.Phases (Long_Float, Sky);
   package Se is new Ricemath_Sky.Sun_Events (Long_Float, Sky);
   use R.U;

   --  Plain literals still compile (no qualified expression) and the
   --  uncertain value has the bits of the plain value.
   procedure Test_Plain_And_Value (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Plain : constant R.Result :=
        R.Refraction_From_Apparent (0.1, 1010.0, 10.0);
      Unc   : constant R.Propagated :=
        R.Refraction_From_Apparent ((0.1, 0.0), (1010.0, 0.0), (10.0, 0.0));
      Two   : constant R.Propagated :=
        R.Refraction_From_True ((0.1, 0.001), (1010.0, 1.0), (10.0, 0.5));
   begin
      Assert (Plain.Ok and then Value (Unc) = Plain.Value, "same bits");
      Assert (Unc.Std_Dev = 0.0, "exact inputs give std_dev 0");
      Assert (Two.Std_Dev > 0.0 and then Image (Two.Note) = "",
              "std_dev positive and no note: " & Image (Two.Note));
   end Test_Plain_And_Value;

   procedure Test_Near_Limit (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      P : constant R.Propagated :=
        R.Refraction_From_Apparent ((0.1, 0.001), (1.0, 1.0), (10.0, 0.5));
   begin
      Assert (Image (P.Note) = "near_limit: pressure_hpa",
              "near_limit names the input: " & Image (P.Note));
      Assert (Value (P) >= 0.0, "full result");
   end Test_Near_Limit;

   procedure Test_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Raised : Boolean := False;
      Bad    : array (1 .. 3) of Long_Float := [-1.0, 0.0, 0.0];
   begin
      Bad (2) := 1.0 / Bad (3);
      Bad (3) := Bad (3) / Bad (3);
      for B of Bad loop
         Raised := False;
         begin
            declare
               P : constant R.Propagated :=
                 R.Refraction_From_True ((0.1, B), (1010.0, 0.0), (10.0, 0.0));
            begin
               Assert (Value (P) < 0.0, "unreachable");
            end;
         exception
            when E : Binding_Error =>
               Raised := True;
               Assert (Ada.Exceptions.Exception_Message (E) (1 .. 11)
                       = "std_dev of ", "names std_dev");
         end;
         Assert (Raised, "bad std_dev raises");
      end loop;
      Raised := False;
      begin
         declare
            P : constant R.Propagated :=
              R.Refraction_From_True ((5.0, 0.0), (1010.0, 0.0), (10.0, 0.0));
         begin
            Assert (Value (P) < 0.0, "unreachable");
         end;
      exception
         when Binding_Error => Raised := True;
      end;
      Assert (Raised, "core error raises");
   end Test_Errors;

   function Sqrt_Of (X : Long_Float) return Long_Float is
      package E is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   begin
      return E.Sqrt (X);
   end Sqrt_Of;

   --  Time overloads: same bits as the plain call, exact gradient, one
   --  correlated case, one seam case, one near-limit case.
   procedure Test_Time (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use type Tm.U.Note_Kind;
      Jd   : constant Long_Float := 2_451_545.0;
      Plain : constant Tm.Real_Results.Result := Tm.Tt_From_Ut1 (Jd, 69.0);
      Unc  : constant Tm.Propagated :=
        Tm.Tt_From_Ut1 ((Jd, 0.5), (69.0, 2.0));
      Cor  : constant Tm.Propagated :=
        Tm.Tt_From_Ut1 ((Jd, 0.5), (69.0, 86_400.0),
                        [[1.0, 1.0], [1.0, 1.0]]);
      Dt   : constant Tm.Propagated := Tm.Delta_T ((2020.0, 0.5));
      Pj   : constant Tm.Real_Results.Result := Tm.Julian_Day (2000, 1, 1.5);
      Uj   : constant Tm.Propagated := Tm.Julian_Day (2000, 1, (1.5, 0.01));
      Raised : Boolean := False;
   begin
      Assert (Plain.Ok and then Tm.U.Value (Unc) = Plain.Value, "bits");
      Assert (Unc.Gradient (1) = 1.0
              and then Unc.Gradient (2) = 1.0 / 86_400.0,
              "gradient of tt_from_ut1");
      Assert (abs (Unc.Std_Dev - Sqrt_Of (0.25 + 4.0 / 86_400.0 ** 2))
              < 1.0E-12, "std_dev independent");
      Assert (abs (Cor.Std_Dev - 1.5) < 1.0E-12, "full correlation: sum");
      Assert (Unc.Note.Kind = Tm.U.None, "no note");
      Assert (abs (Dt.Gradient (1) - 0.545_73)
                  < 1.0E-12
              and then abs (Dt.Std_Dev - 0.272_865) < 1.0E-12,
              "delta_t slope");
      Assert (Pj.Ok and then Tm.U.Value (Uj) = Pj.Value
              and then Uj.Gradient (1) = 1.0 and then Uj.Std_Dev = 0.01,
              "julian_day");
      --  Near limit: the year range edge.
      Assert (Tm.U.Image (Tm.Delta_T ((9999.0, 1.0)).Note)
              = "near_limit: year", "near limit year");
      --  Seam: the step at 1900 is a jump, so the value is unavailable.
      begin
         declare
            S : constant Tm.Propagated := Tm.Delta_T ((1900.0, 0.5));
         begin
            Assert (S.Std_Dev < 0.0, "unreachable");
         end;
      exception
         when Tm.U.Binding_Error => Raised := True;
      end;
      Assert (Raised, "jump at the 1900 seam");
      --  A bad correlation matrix raises.
      Raised := False;
      begin
         declare
            S : constant Tm.Propagated :=
              Tm.Tt_From_Ut1 ((Jd, 0.5), (69.0, 2.0),
                              [[1.0, 2.0], [2.0, 1.0]]);
         begin
            Assert (S.Std_Dev < 0.0, "unreachable");
         end;
      exception
         when Tm.U.Binding_Error => Raised := True;
      end;
      Assert (Raised, "bad correlation raises");
   end Test_Time;

   --  Frames overloads: same bits as the plain call, gradient equal to a
   --  central difference of the plain call, a correlated case, a near-limit
   --  case and the unavailable output at the zenith.
   procedure Test_Frames (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use type Fr.U.Note_Kind;
      H : constant Long_Float := 1.0E-6;
      L : constant Long_Float := 1.0;
      B : constant Long_Float := 0.3;
      E : constant Long_Float := 0.409;
      Plain : constant Fr.Equatorial_Results.Result :=
        Fr.Ecliptic_To_Equatorial (L, B, E);
      P : constant Fr.Pair :=
        Fr.Ecliptic_To_Equatorial ((L, 1.0E-6), (B, 1.0E-6), (E, 1.0E-6));
      Ra_Up : constant Fr.Equatorial_Results.Result :=
        Fr.Ecliptic_To_Equatorial (L + H, B, E);
      Ra_Dn : constant Fr.Equatorial_Results.Result :=
        Fr.Ecliptic_To_Equatorial (L - H, B, E);
      Dc_Up : constant Fr.Equatorial_Results.Result :=
        Fr.Ecliptic_To_Equatorial (L, B, E + H);
      Dc_Dn : constant Fr.Equatorial_Results.Result :=
        Fr.Ecliptic_To_Equatorial (L, B, E - H);
      Mo : constant Fr.Propagated := Fr.Mean_Obliquity ((2_451_545.0, 1.0));
      Nu : constant Fr.Pair := Fr.Nutation ((2_451_545.0, 1.0));
      Sep : constant Fr.Propagated :=
        Fr.Angular_Separation ((1.0, 0.01), (0.2, 0.01), (1.3, 0.01),
                               (0.4, 0.01), [[1.0, 0.0, 1.0, 0.0],
                                             [0.0, 1.0, 0.0, 0.0],
                                             [1.0, 0.0, 1.0, 0.0],
                                             [0.0, 0.0, 0.0, 1.0]]);
      Sep_Plain : constant Fr.Real_Results.Result :=
        Fr.Angular_Separation (1.0, 0.2, 1.3, 0.4);
      Raised : Boolean := False;
   begin
      Assert (Plain.Ok and then Fr.U.Value (P.A) = Plain.Value.Right_Ascension
              and then Fr.U.Value (P.B) = Plain.Value.Declination,
              "frames bits");
      Assert (abs (P.A.Gradient (1) - (Ra_Up.Value.Right_Ascension
                                       - Ra_Dn.Value.Right_Ascension)
                                      / (2.0 * H)) < 1.0E-6
              and then abs (P.B.Gradient (3) - (Dc_Up.Value.Declination
                                                - Dc_Dn.Value.Declination)
                                               / (2.0 * H)) < 1.0E-6,
              "frames gradient against central difference");
      Assert (P.A.Std_Dev > 0.0 and then P.A.Note.Kind = Fr.U.None,
              "frames std_dev and no note");
      --  mean obliquity slope: -46.815 arcsec per century.
      Assert (abs (Mo.Gradient (1) + 46.815 * Sky.Pi_64 / 648_000.0
                                      / 36_525.0) < 1.0E-15,
              "mean obliquity slope");
      Assert (Nu.A.N = 1 and then Nu.B.Std_Dev >= 0.0, "nutation pair");
      Assert (Sep_Plain.Ok and then Fr.U.Value (Sep) = Sep_Plain.Value,
              "separation bits");
      --  ra1 and ra2 fully correlated: the difference is exact, so the
      --  std_dev is smaller than the independent one.
      Assert (Sep.Std_Dev
              < Fr.Angular_Separation ((1.0, 0.01), (0.2, 0.01), (1.3, 0.01),
                                       (0.4, 0.01)).Std_Dev,
              "correlation lowers the std_dev");
      --  Near limit: a declination close to the pole.
      Assert (Fr.U.Image (Fr.Equatorial_To_Galactic
                            ((1.0, 0.0), (1.56, 0.01)).A.Note)
              = "near_limit: declination", "near limit declination");
      --  The zenith has no slope for the azimuth: unavailable.
      begin
         declare
            Z : constant Fr.Pair :=
              Fr.Equatorial_To_Horizontal ((0.0, 0.01), (0.5, 0.0),
                                           (0.5, 0.0));
         begin
            Assert (Z.A.Std_Dev < 0.0, "unreachable");
         end;
      exception
         when Fr.U.Binding_Error => Raised := True;
      end;
      Assert (Raised, "azimuth at the zenith is unavailable");
   end Test_Frames;

   --  Galactic_To_Equatorial and the illumination overloads: same bits as
   --  the plain call, gradient equal to a central difference, a correlated
   --  case, a near-limit case and the unavailable output.
   procedure Test_Illumination (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      H : constant Long_Float := 1.0E-6;
      Raised : Boolean := False;
      G  : constant Fr.Pair :=
        Fr.Galactic_To_Equatorial ((2.0, 1.0E-6), (0.3, 1.0E-6));
      Gp : constant Fr.Equatorial_Results.Result :=
        Fr.Galactic_To_Equatorial (2.0, 0.3);
      Gu : constant Fr.Equatorial_Results.Result :=
        Fr.Galactic_To_Equatorial (2.0 + H, 0.3);
      Gd : constant Fr.Equatorial_Results.Result :=
        Fr.Galactic_To_Equatorial (2.0 - H, 0.3);
      Pa : constant Il.Propagated :=
        Il.Phase_Angle ((1.0, 1.0E-6), (149_597_870.7, 1.0),
                        (384_400.0, 1.0));
      Pp : constant Il.Result :=
        Il.Phase_Angle (1.0, 149_597_870.7, 384_400.0);
      Pu : constant Il.Result :=
        Il.Phase_Angle (1.0 + H, 149_597_870.7, 384_400.0);
      Pd : constant Il.Result :=
        Il.Phase_Angle (1.0 - H, 149_597_870.7, 384_400.0);
      Fu : constant Il.Result := Il.Illuminated_Fraction (0.5 + H);
      Fd : constant Il.Result := Il.Illuminated_Fraction (0.5 - H);
      Fr1 : constant Il.Propagated := Il.Illuminated_Fraction ((0.5, 0.01));
      Fn : constant Il.Propagated := Il.Illuminated_Fraction ((3.13, 0.01));
      Bu : constant Il.Result := Il.Bright_Limb_Angle (1.0, 0.2, 1.3 + H, 0.1);
      Bd : constant Il.Result := Il.Bright_Limb_Angle (1.0, 0.2, 1.3 - H, 0.1);
      Bl : constant Il.Propagated :=
        Il.Bright_Limb_Angle ((1.0, 0.01), (0.2, 0.01), (1.3, 0.01),
                              (0.1, 0.01));
      Bc : constant Il.Propagated :=
        Il.Bright_Limb_Angle ((1.0, 0.01), (0.2, 0.01), (1.3, 0.01),
                              (0.1, 0.01),
                              [[1.0, 0.0, 1.0, 0.0], [0.0, 1.0, 0.0, 0.0],
                               [1.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]);
   begin
      Assert (Gp.Ok and then Fr.U.Value (G.A) = Gp.Value.Right_Ascension
              and then Fr.U.Value (G.B) = Gp.Value.Declination,
              "galactic bits");
      Assert (abs (G.A.Gradient (1) - (Gu.Value.Right_Ascension
                                       - Gd.Value.Right_Ascension)
                                      / (2.0 * H)) < 1.0E-6,
              "galactic gradient");
      Assert (Pp.Ok and then Il.U.Value (Pa) = Pp.Value, "phase bits");
      Assert (abs (Pa.Gradient (1) - (Pu.Value - Pd.Value) / (2.0 * H))
              < 1.0E-6, "phase gradient");
      Assert (Il.U.Image (Pa.Note) = "", "phase no note");
      Assert (abs (Fr1.Gradient (1) - (Fu.Value - Fd.Value) / (2.0 * H))
              < 1.0E-6, "fraction gradient");
      Assert (Il.U.Image (Fn.Note) = "near_limit: phase_angle",
              "fraction near limit: " & Il.U.Image (Fn.Note));
      Assert (abs (Bl.Gradient (3) - (Bu.Value - Bd.Value) / (2.0 * H))
              < 1.0E-6, "limb gradient");
      Assert (Bc.Std_Dev < Bl.Std_Dev, "limb correlation lowers std_dev");
      begin
         declare
            Z : constant Il.Propagated :=
              Il.Bright_Limb_Angle ((1.0, 0.01), (0.2, 0.0), (1.0, 0.0),
                                    (0.2, 0.0));
         begin
            Assert (Z.Std_Dev < 0.0, "unreachable");
         end;
      exception
         when Il.U.Binding_Error => Raised := True;
      end;
      Assert (Raised, "coincident directions are unavailable");
   end Test_Illumination;

   --  Sun_Position overload: same bits as the plain call, each of the five
   --  gradients equal to a central difference, a near-limit case, a bad
   --  std_dev and a correlated 1 x 1 matrix.
   procedure Test_Sun (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Jd : constant Long_Float := 2_459_000.5;
      H  : constant Long_Float := 0.01;
      P  : constant Sn.Position_Propagated := Sn.Sun_Position ((Jd, 0.1));
      Pl : constant Sn.Position_Results.Result := Sn.Sun_Position (Jd);
      Up : constant Sn.Position_Results.Result := Sn.Sun_Position (Jd + H);
      Dn : constant Sn.Position_Results.Result := Sn.Sun_Position (Jd - H);
      Edge : constant Sn.Position_Propagated :=
        Sn.Sun_Position ((Sky.J2000 + Sky.Jd_Span - 0.5, 1.0));
      Raised : Boolean := False;

      function Close (G, Hi, Lo : Long_Float) return Boolean is
        (abs (G - (Hi - Lo) / (2.0 * H)) < 1.0E-6);
   begin
      Assert (Pl.Ok and then Sn.F.U.Value (P.True_Longitude)
                              = Pl.Value.True_Longitude
              and then Sn.F.U.Value (P.Declination) = Pl.Value.Declination
              and then Sn.F.U.Value (P.Distance) = Pl.Value.Distance,
              "sun bits");
      Assert (Close (P.True_Longitude.Gradient (1), Up.Value.True_Longitude,
                     Dn.Value.True_Longitude)
              and then Close (P.Apparent_Longitude.Gradient (1),
                              Up.Value.Apparent_Longitude,
                              Dn.Value.Apparent_Longitude)
              and then Close (P.Distance.Gradient (1), Up.Value.Distance,
                              Dn.Value.Distance)
              and then Close (P.Right_Ascension.Gradient (1),
                              Up.Value.Right_Ascension,
                              Dn.Value.Right_Ascension)
              and then Close (P.Declination.Gradient (1),
                              Up.Value.Declination, Dn.Value.Declination),
              "sun gradients against central difference");
      Assert (abs (P.Right_Ascension.Std_Dev
                   - 0.1 * abs (P.Right_Ascension.Gradient (1))) < 1.0E-12,
              "sun std_dev");
      Assert (Sn.F.U.Image (Edge.Distance.Note) = "near_limit: jd_tt",
              "sun near limit: " & Sn.F.U.Image (Edge.Distance.Note));
      begin
         declare
            B : constant Sn.Position_Propagated :=
              Sn.Sun_Position ((Jd, -1.0));
         begin
            Assert (B.Distance.Std_Dev < 0.0, "unreachable");
         end;
      exception
         when Sn.F.U.Binding_Error => Raised := True;
      end;
      Assert (Raised, "bad std_dev raises");
   end Test_Sun;

   --  Part 1 overloads (moon, parallax, phases, sun events): same bits as
   --  the plain call, a gradient equal to an independent central difference
   --  with a different step, a correlated case, a near-limit case and the
   --  zenith case.
   procedure Test_Part_One (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Jd  : constant Long_Float := 2_459_000.5;
      H   : constant Long_Float := 0.02;
      Tau : constant Long_Float := 2.0 * Sky.Pi_64;

      function Wrapd (D : Long_Float) return Long_Float is
        (D - Tau * Long_Float'Rounding (D / Tau));

      --  Moon_Position
      Mp : constant Mn.Position_Propagated := Mn.Moon_Position ((Jd, 0.1));
      Pl : constant Mn.Position_Results.Result := Mn.Moon_Position (Jd);
      Up : constant Mn.Position_Results.Result := Mn.Moon_Position (Jd + H);
      Dn : constant Mn.Position_Results.Result := Mn.Moon_Position (Jd - H);
      Edge : constant Mn.Position_Propagated :=
        Mn.Moon_Position ((Sky.J2000 + Sky.Jd_Span - 0.5, 1.0));

      --  Moon_Illumination
      Il_P : constant Ph.Illumination_Propagated :=
        Ph.Moon_Illumination ((Jd, 0.1));
      Il_U : constant Ph.Illumination_Results.Result :=
        Ph.Moon_Illumination (Jd + H);
      Il_D : constant Ph.Illumination_Results.Result :=
        Ph.Moon_Illumination (Jd - H);
      Il_0 : constant Ph.Illumination_Results.Result :=
        Ph.Moon_Illumination (Jd);

      --  Equation_Of_Time and Sun_Hour_Angle
      Eq : constant Sn.Propagated := Sn.Equation_Of_Time ((Jd, 0.1));
      Eq0 : constant Sn.F.Real_Results.Result := Sn.Equation_Of_Time (Jd);
      Equ : constant Sn.F.Real_Results.Result := Sn.Equation_Of_Time (Jd + H);
      Eqd : constant Sn.F.Real_Results.Result := Sn.Equation_Of_Time (Jd - H);
      Lon : constant Long_Float := 0.3;
      Ha : constant Sn.Propagated :=
        Sn.Sun_Hour_Angle ((Jd, 0.001), (69.0, 1.0), (Lon, 0.01));
      Ha0 : constant Sn.F.Real_Results.Result :=
        Sn.Sun_Hour_Angle (Jd, 69.0, Lon);
      Hau : constant Sn.F.Real_Results.Result :=
        Sn.Sun_Hour_Angle (Jd, 69.0, Lon + 0.001);
      Had : constant Sn.F.Real_Results.Result :=
        Sn.Sun_Hour_Angle (Jd, 69.0, Lon - 0.001);

      --  Sun_Horizontal, Moon_Horizontal, Moon_Topocentric
      Lat : constant Long_Float := 0.7;
      Sh : constant Sn.F.Pair :=
        Sn.Sun_Horizontal ((Jd, 0.001), (69.0, 1.0), (Lat, 0.01),
                           (Lon, 0.01));
      Sh0 : constant Sn.F.Horizontal_Results.Result :=
        Sn.Sun_Horizontal (Jd, 69.0, Lat, Lon);
      Shu : constant Sn.F.Horizontal_Results.Result :=
        Sn.Sun_Horizontal (Jd, 69.0, Lat + 0.001, Lon);
      Shd : constant Sn.F.Horizontal_Results.Result :=
        Sn.Sun_Horizontal (Jd, 69.0, Lat - 0.001, Lon);
      Mh : constant Mn.F.Pair :=
        Mn.Moon_Horizontal ((Jd, 0.001), (69.0, 1.0), (Lat, 0.01),
                            (Lon, 0.01), (100.0, 10.0));
      Mh0 : constant Mn.F.Horizontal_Results.Result :=
        Mn.Moon_Horizontal (Jd, 69.0, Lat, Lon, 100.0);
      Mhu : constant Mn.F.Horizontal_Results.Result :=
        Mn.Moon_Horizontal (Jd, 69.0, Lat, Lon + 0.001, 100.0);
      Mhd : constant Mn.F.Horizontal_Results.Result :=
        Mn.Moon_Horizontal (Jd, 69.0, Lat, Lon - 0.001, 100.0);
      Mt : constant Mn.F.Pair :=
        Mn.Moon_Topocentric ((Jd, 0.001), (69.0, 1.0), (Lat, 0.01),
                             (Lon, 0.01), (100.0, 10.0));
      Mt0 : constant Mn.F.Equatorial_Results.Result :=
        Mn.Moon_Topocentric (Jd, 69.0, Lat, Lon, 100.0);
      Mtu : constant Mn.F.Equatorial_Results.Result :=
        Mn.Moon_Topocentric (Jd, 69.0, Lat + 0.001, Lon, 100.0);
      Mtd : constant Mn.F.Equatorial_Results.Result :=
        Mn.Moon_Topocentric (Jd, 69.0, Lat - 0.001, Lon, 100.0);

      --  Geocentric_Observer, Topocentric_Equatorial
      Go : constant Pa.F.Pair :=
        Pa.Geocentric_Observer ((Lat, 0.01), (100.0, 10.0));
      Go0 : constant Pa.Observer_Results.Result :=
        Pa.Geocentric_Observer (Lat, 100.0);
      Gou : constant Pa.Observer_Results.Result :=
        Pa.Geocentric_Observer (Lat + 0.001, 100.0);
      God : constant Pa.Observer_Results.Result :=
        Pa.Geocentric_Observer (Lat - 0.001, 100.0);
      Te : constant Pa.F.Pair :=
        Pa.Topocentric_Equatorial
          ((1.0, 0.001), (0.2, 0.001), (384_400.0, 10.0), (Lat, 0.01),
           (100.0, 10.0), (2.0, 0.001));
      Te0 : constant Pa.Equatorial_Results.Result :=
        Pa.Topocentric_Equatorial (1.0, 0.2, 384_400.0, Lat, 100.0, 2.0);
      Teu : constant Pa.Equatorial_Results.Result :=
        Pa.Topocentric_Equatorial (1.0, 0.2, 384_400.0, Lat, 100.0, 2.001);
      Ted : constant Pa.Equatorial_Results.Result :=
        Pa.Topocentric_Equatorial (1.0, 0.2, 384_400.0, Lat, 100.0, 1.999);

      Raised : Boolean := False;

      function Close (G, Hi, Lo, Step : Long_Float; Wrap : Boolean := False)
        return Boolean
      is
         D : constant Long_Float :=
           (if Wrap then Wrapd (Hi - Lo) else Hi - Lo);
      begin
         return abs (G - D / (2.0 * Step)) < 1.0E-5 * (1.0 + abs G);
      end Close;
   begin
      --  bits
      Assert (Pl.Ok and then Mn.F.U.Value (Mp.Longitude) = Pl.Value.Longitude
              and then Mn.F.U.Value (Mp.Distance) = Pl.Value.Distance
              and then Mn.F.U.Value (Mp.Declination) = Pl.Value.Declination,
              "moon position bits");
      Assert (Il_0.Ok and then Ph.F.U.Value (Il_P.Illuminated_Fraction)
                               = Il_0.Value.Illuminated_Fraction
              and then Ph.F.U.Value (Il_P.Elongation)
                       = Il_0.Value.Elongation,
              "moon illumination bits");
      Assert (Eq0.Ok and then Sn.F.U.Value (Eq) = Eq0.Value,
              "equation of time bits");
      Assert (Ha0.Ok and then Sn.F.U.Value (Ha) = Ha0.Value,
              "hour angle bits");
      Assert (Sh0.Ok and then Sn.F.U.Value (Sh.A) = Sh0.Value.Azimuth
              and then Sn.F.U.Value (Sh.B) = Sh0.Value.Altitude,
              "sun horizontal bits");
      Assert (Mh0.Ok and then Mn.F.U.Value (Mh.A) = Mh0.Value.Azimuth
              and then Mn.F.U.Value (Mh.B) = Mh0.Value.Altitude,
              "moon horizontal bits");
      Assert (Mt0.Ok and then Mn.F.U.Value (Mt.A) = Mt0.Value.Right_Ascension
              and then Mn.F.U.Value (Mt.B) = Mt0.Value.Declination,
              "moon topocentric bits");
      Assert (Go0.Ok and then Pa.F.U.Value (Go.A) = Go0.Value.Rho_Sin
              and then Pa.F.U.Value (Go.B) = Go0.Value.Rho_Cos,
              "observer bits");
      Assert (Te0.Ok and then Pa.F.U.Value (Te.A) = Te0.Value.Right_Ascension
              and then Pa.F.U.Value (Te.B) = Te0.Value.Declination,
              "topocentric equatorial bits");

      --  gradients against an independent central difference
      Assert (Close (Mp.Longitude.Gradient (1), Up.Value.Longitude,
                     Dn.Value.Longitude, H, True)
              and then Close (Mp.Distance.Gradient (1), Up.Value.Distance,
                              Dn.Value.Distance, H)
              and then Close (Mp.Right_Ascension.Gradient (1),
                              Up.Value.Right_Ascension,
                              Dn.Value.Right_Ascension, H, True)
              and then Close (Mp.Declination.Gradient (1),
                              Up.Value.Declination, Dn.Value.Declination, H),
              "moon position gradients");
      Assert (Close (Il_P.Illuminated_Fraction.Gradient (1),
                     Il_U.Value.Illuminated_Fraction,
                     Il_D.Value.Illuminated_Fraction, H)
              and then Close (Il_P.Elongation.Gradient (1),
                              Il_U.Value.Elongation, Il_D.Value.Elongation,
                              H),
              "moon illumination gradients");
      Assert (Close (Eq.Gradient (1), Equ.Value, Eqd.Value, H, True),
              "equation of time gradient");
      Assert (Close (Ha.Gradient (3), Hau.Value, Had.Value, 0.001, True)
              and then abs (Ha.Gradient (1) - 6.2831853 - 0.0171) < 0.0206
              and then abs (Ha.Gradient (3) - 1.0) < 1.0E-9,
              "hour angle gradients (longitude 1, jd_ut1 about a turn a day)");
      Assert (Close (Sh.A.Gradient (3), Shu.Value.Azimuth, Shd.Value.Azimuth,
                     0.001, True)
              and then Close (Sh.B.Gradient (3), Shu.Value.Altitude,
                              Shd.Value.Altitude, 0.001),
              "sun horizontal gradients");
      Assert (Close (Mh.A.Gradient (4), Mhu.Value.Azimuth, Mhd.Value.Azimuth,
                     0.001, True)
              and then Close (Mh.B.Gradient (4), Mhu.Value.Altitude,
                              Mhd.Value.Altitude, 0.001),
              "moon horizontal gradients");
      Assert (Close (Mt.A.Gradient (3), Mtu.Value.Right_Ascension,
                     Mtd.Value.Right_Ascension, 0.001, True)
              and then Close (Mt.B.Gradient (3), Mtu.Value.Declination,
                              Mtd.Value.Declination, 0.001),
              "moon topocentric gradients");
      Assert (Close (Go.A.Gradient (1), Gou.Value.Rho_Sin, God.Value.Rho_Sin,
                     0.001)
              and then Close (Go.B.Gradient (1), Gou.Value.Rho_Cos,
                              God.Value.Rho_Cos, 0.001),
              "observer gradients");
      Assert (Close (Te.A.Gradient (6), Teu.Value.Right_Ascension,
                     Ted.Value.Right_Ascension, 0.001, True)
              and then Close (Te.B.Gradient (6), Teu.Value.Declination,
                              Ted.Value.Declination, 0.001),
              "topocentric equatorial gradients");

      --  full gradient and correlation: perfectly correlated hour angle
      --  inputs jd_ut1 and longitude add their slopes before squaring.
      declare
         C : constant Sn.Matrix (1 .. 3, 1 .. 3) :=
           [[1.0, 0.0, 1.0], [0.0, 1.0, 0.0], [1.0, 0.0, 1.0]];
         Hc : constant Sn.Propagated :=
           Sn.Sun_Hour_Angle ((Jd, 0.001), (69.0, 1.0), (Lon, 0.01), C);
         Expect : constant Long_Float :=
           abs (Ha.Gradient (1) * 0.001 + Ha.Gradient (3) * 0.01);
         Plain : constant Long_Float := Ha.Std_Dev;
      begin
         Assert (Hc.Std_Dev > Plain * 0.99
                 and then abs (Hc.Std_Dev ** 2
                   - (Expect ** 2
                      + (Ha.Gradient (2) * 1.0) ** 2)) < 1.0E-9,
                 "correlation uses the full gradient");
      end;
      Assert (abs (Ha.Std_Dev ** 2
                   - ((Ha.Gradient (1) * 0.001) ** 2
                      + (Ha.Gradient (2) * 1.0) ** 2
                      + (Ha.Gradient (3) * 0.01) ** 2)) < 1.0E-12,
              "identity correlation variance");

      --  near limit
      Assert (Mn.F.U.Image (Edge.Longitude.Note) = "near_limit: jd_tt",
              "moon near limit: " & Mn.F.U.Image (Edge.Longitude.Note));
      Assert (Pa.F.U.Image (Pa.Geocentric_Observer
                ((1.5707, 0.01), (100.0, 1.0)).A.Note)
              = "near_limit: latitude",
              "observer near limit");

      --  a core error and a bad std_dev raise
      begin
         declare
            B : constant Mn.Position_Propagated :=
              Mn.Moon_Position ((1.0E9, 0.1));
         begin
            Assert (B.Distance.Std_Dev < 0.0, "unreachable");
         end;
      exception
         when Mn.F.U.Binding_Error => Raised := True;
      end;
      Assert (Raised, "moon core error raises");
      Raised := False;
      begin
         declare
            B : constant Sn.Propagated :=
              Sn.Equation_Of_Time ((Jd, -1.0));
         begin
            Assert (B.Std_Dev < 0.0, "unreachable");
         end;
      exception
         when Sn.F.U.Binding_Error => Raised := True;
      end;
      Assert (Raised, "bad std_dev raises");
   end Test_Part_One;


   --  Part 2: Next_Moon_Quarter and Next_Solar_Longitude.
   procedure Test_Part_Two (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Jd : constant Long_Float := 2_459_000.5;
      Q  : constant Ph.Quarter_Results.Result := Ph.Next_Moon_Quarter (Jd);
      Uq : constant Ph.Quarter_Propagated :=
        Ph.Next_Moon_Quarter ((Jd, 0.001));
      Raised : Boolean := False;
      Lon : constant Long_Float := 1.0;
      Sl  : constant Se.F.Real_Results.Result :=
        Se.Next_Solar_Longitude (Jd, Lon);
      Corr : constant Se.Matrix (1 .. 2, 1 .. 2) :=
        [[1.0, 0.5], [0.5, 1.0]];
      Us : constant Se.Propagated := Se.Next_Solar_Longitude
        ((Jd, 0.0), (Lon, 0.001), Corr);
      Uc : constant Se.Propagated := Se.Next_Solar_Longitude
        ((Jd, 0.01), (Lon, 0.001), Corr);
   begin
      --  Same bits, zero slope for the start day.
      Assert (Uq.Jd_Tt.Raw = Q.Value.Jd_Tt, "quarter value bits");
      Assert (Sky."=" (Uq.Quarter, Q.Value.Phase), "quarter kind");
      Assert (Uq.Jd_Tt.Std_Dev = 0.0 and then Uq.Jd_Tt.Gradient (1) = 0.0,
              "quarter std_dev is 0");
      --  Seam: the event is within 2 std_dev of the start day.
      begin
         declare
            B : constant Ph.Quarter_Propagated :=
              Ph.Next_Moon_Quarter ((Q.Value.Jd_Tt - 0.001, 0.01));
         begin
            Assert (B.Jd_Tt.Std_Dev < 0.0, "unreachable");
         end;
      exception
         when Ph.F.U.Binding_Error => Raised := True;
      end;
      Assert (Raised, "quarter seam is unavailable");
      --  Near limit: the start day is near the range edge.
      declare
         E : constant Ph.Quarter_Propagated := Ph.Next_Moon_Quarter
           ((Sky.J2000 + Sky.Jd_Span - 30.0, 0.001));
      begin
         Assert (Ph.F.U."=" (E.Jd_Tt.Note.Kind, Ph.F.U.None),
              "no warning inside");
      end;
      Assert (Sl.Ok and then Us.Raw = Sl.Value, "solar longitude bits");
      --  Slope of the apparent solar longitude is about 0.0172 rad/day.
      Assert (Us.Gradient (1) = 0.0, "start day slope is 0");
      Assert (abs (Us.Gradient (2) - 58.1) < 3.0, "longitude slope");
      Assert (abs (Us.Std_Dev - 0.001 * Us.Gradient (2)) < 1.0E-12,
              "std_dev uses the gradient");
      Assert (Uc.Std_Dev = Us.Std_Dev, "start day slope 0 keeps std_dev");
      Raised := False;
      begin
         declare
            B : constant Se.Propagated := Se.Next_Solar_Longitude
              ((Jd, -1.0), (Lon, 0.0));
         begin
            Assert (B.Std_Dev < 0.0, "unreachable");
         end;
      exception
         when Se.F.U.Binding_Error => Raised := True;
      end;
      Assert (Raised, "bad std_dev raises");
   end Test_Part_Two;

   overriding procedure Register_Tests (T : in out Test) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Plain_And_Value'Unrestricted_Access, "plain and value");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Near_Limit'Unrestricted_Access, "near limit");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Errors'Unrestricted_Access, "errors");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Time'Unrestricted_Access, "time overloads");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Frames'Unrestricted_Access, "frames overloads");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Illumination'Unrestricted_Access, "illumination overloads");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Sun'Unrestricted_Access, "sun overloads");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Part_One'Unrestricted_Access, "part 1 overloads");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Part_Two'Unrestricted_Access, "part 2 overloads");
   end Register_Tests;

   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Uncertain refraction");
   end Name;

end Uncertain_Tests;
