with Ricemath_Sky.Math;
with Ricemath_Sky.Time;
with Ricemath_Sky.Parallax;
package body Ricemath_Sky.Moon
  with SPARK_Mode => Off  --  float order of operations
is
   package M is new Ricemath_Sky.Math (Real);
   package Tm is new Ricemath_Sky.Time (Real, Sky);
   package P is new Ricemath_Sky.Parallax (Real, Sky);
   function C (X : Long_Float) return Real is (Real (X));
   function Check_Ut1 (Jd : Real) return Error is
     (if Jd = Jd and then abs Jd <= Real'Last
         and then abs (Jd - Sky.J2000) <= Sky.Jd_Span
      then (Kind => Ok) else Invalid
        ("jd_ut1", "must be finite and within 365250 days of J2000.0"));
   function Sin (X : Real) return Real renames M.Elementary.Sin;
   function Cos (X : Real) return Real renames M.Elementary.Cos;
   function Sin_Deg (X : Real) return Real is (Sin (M.Deg_To_Rad (X)));
   type Term is array (1 .. 6) of Integer;
   type Terms is array (Positive range <>) of Term;
   Longitude_Distance : constant Terms :=
     [
      [0, 0, 1, 0, 6_288_774, -20_905_355],
      [2, 0, -1, 0, 1_274_027, -3_699_111],
      [2, 0, 0, 0, 658_314, -2_955_968],
      [0, 0, 2, 0, 213_618, -569_925],
      [0, 1, 0, 0, -185_116, 48_888],
      [0, 0, 0, 2, -114_332, -3_149],
      [2, 0, -2, 0, 58_793, 246_158],
      [2, -1, -1, 0, 57_066, -152_138],
      [2, 0, 1, 0, 53_322, -170_733],
      [2, -1, 0, 0, 45_758, -204_586],
      [0, 1, -1, 0, -40_923, -129_620],
      [1, 0, 0, 0, -34_720, 108_743],
      [0, 1, 1, 0, -30_383, 104_755],
      [2, 0, 0, -2, 15_327, 10_321],
      [0, 0, 1, 2, -12_528, 0],
      [0, 0, 1, -2, 10_980, 79_661],
      [4, 0, -1, 0, 10_675, -34_782],
      [0, 0, 3, 0, 10_034, -23_210],
      [4, 0, -2, 0, 8_548, -21_636],
      [2, 1, -1, 0, -7_888, 24_208],
      [2, 1, 0, 0, -6_766, 30_824],
      [1, 0, -1, 0, -5_163, -8_379],
      [1, 1, 0, 0, 4_987, -16_675],
      [2, -1, 1, 0, 4_036, -12_831],
      [2, 0, 2, 0, 3_994, -10_445],
      [4, 0, 0, 0, 3_861, -11_650],
      [2, 0, -3, 0, 3_665, 14_403],
      [0, 1, -2, 0, -2_689, -7_003],
      [2, 0, -1, 2, -2_602, 0],
      [2, -1, -2, 0, 2_390, 10_056],
      [1, 0, 1, 0, -2_348, 6_322],
      [2, -2, 0, 0, 2_236, -9_884],
      [0, 1, 2, 0, -2_120, 5_751],
      [0, 2, 0, 0, -2_069, 0],
      [2, -2, -1, 0, 2_048, -4_950],
      [2, 0, 1, -2, -1_773, 4_130],
      [2, 0, 0, 2, -1_595, 0],
      [4, -1, -1, 0, 1_215, -3_958],
      [0, 0, 2, 2, -1_110, 0],
      [3, 0, -1, 0, -892, 3_258],
      [2, 1, 1, 0, -810, 2_616],
      [4, -1, -2, 0, 759, -1_897],
      [0, 2, -1, 0, -713, -2_117],
      [2, 2, -1, 0, -700, 2_354],
      [2, 1, -2, 0, 691, 0],
      [2, -1, 0, -2, 596, 0],
      [4, 0, 1, 0, 549, -1_423],
      [0, 0, 4, 0, 537, -1_117],
      [4, -1, 0, 0, 520, -1_571],
      [1, 0, -2, 0, -487, -1_739],
      [2, 1, 0, -2, -399, 0],
      [0, 0, 2, -2, -381, -4_421],
      [1, 1, 1, 0, 351, 0],
      [3, 0, -2, 0, -340, 0],
      [4, 0, -3, 0, 330, 0],
      [2, -1, 2, 0, 327, 0],
      [0, 2, 1, 0, -323, 1_165],
      [1, 1, -1, 0, 299, 0],
      [2, 0, 3, 0, 294, 0],
      [2, 0, -1, -2, 0, 8_752]
     ];
   Latitude_Terms : constant Terms :=
     [
      [0, 0, 0, 1, 5_128_122, 0],
      [0, 0, 1, 1, 280_602, 0],
      [0, 0, 1, -1, 277_693, 0],
      [2, 0, 0, -1, 173_237, 0],
      [2, 0, -1, 1, 55_413, 0],
      [2, 0, -1, -1, 46_271, 0],
      [2, 0, 0, 1, 32_573, 0],
      [0, 0, 2, 1, 17_198, 0],
      [2, 0, 1, -1, 9_266, 0],
      [0, 0, 2, -1, 8_822, 0],
      [2, -1, 0, -1, 8_216, 0],
      [2, 0, -2, -1, 4_324, 0],
      [2, 0, 1, 1, 4_200, 0],
      [2, 1, 0, -1, -3_359, 0],
      [2, -1, -1, 1, 2_463, 0],
      [2, -1, 0, 1, 2_211, 0],
      [2, -1, -1, -1, 2_065, 0],
      [0, 1, -1, -1, -1_870, 0],
      [4, 0, -1, -1, 1_828, 0],
      [0, 1, 0, 1, -1_794, 0],
      [0, 0, 0, 3, -1_749, 0],
      [0, 1, -1, 1, -1_565, 0],
      [1, 0, 0, 1, -1_491, 0],
      [0, 1, 1, 1, -1_475, 0],
      [0, 1, 1, -1, -1_410, 0],
      [0, 1, 0, -1, -1_344, 0],
      [1, 0, 0, -1, -1_335, 0],
      [0, 0, 3, 1, 1_107, 0],
      [4, 0, 0, -1, 1_021, 0],
      [4, 0, -1, 1, 833, 0],
      [0, 0, 1, -3, 777, 0],
      [4, 0, -2, 1, 671, 0],
      [2, 0, 0, -3, 607, 0],
      [2, 0, 2, -1, 596, 0],
      [2, -1, 1, -1, 491, 0],
      [2, 0, -2, 1, -451, 0],
      [0, 0, 3, -1, 439, 0],
      [2, 0, 2, 1, 422, 0],
      [2, 0, -3, -1, 421, 0],
      [2, 1, -1, 1, -366, 0],
      [2, 1, 0, 1, -351, 0],
      [4, 0, 0, 1, 331, 0],
      [2, -1, 1, 1, 315, 0],
      [2, -2, 0, -1, 302, 0],
      [0, 0, 1, 3, -283, 0],
      [2, 1, 1, -1, -229, 0],
      [1, 1, 0, -1, 223, 0],
      [1, 1, 0, 1, 223, 0],
      [0, 1, -2, -1, -220, 0],
      [2, 1, -1, -1, -220, 0],
      [1, 0, 1, 1, -185, 0],
      [2, -1, -2, -1, 181, 0],
      [0, 1, 2, 1, -177, 0],
      [4, 0, -2, -1, 176, 0],
      [4, -1, -1, -1, 166, 0],
      [1, 0, 1, -1, -164, 0],
      [4, 0, 1, -1, 132, 0],
      [1, 0, -1, -1, -119, 0],
      [4, -1, 0, -1, 115, 0],
      [2, -2, 0, 1, 107, 0]
     ];
   type Arguments is record
      Mean, D, Solar, Lunar, Node, A1, A2, A3, E : Real;
   end record;
   function Polynomial (T : Real; K0, K1, K2, K3, K4 : Long_Float)
      return Real is
      Higher : constant Real := M.Fma (M.Fma (C (K4), T, C (K3)), T, C (K2));
   begin
      return M.Modulo (M.Fma (M.Fma (Higher, T, C (K1)), T, C (K0)), 360.0);
   end Polynomial;
   function Series_Arguments (T : Real) return Arguments is
     (Polynomial (T, 218.3164477, 481267.88123421, -0.0015786,
                  1.0 / 538841.0, -1.0 / 65194000.0),
      Polynomial (T, 297.8501921, 445267.1114034, -0.0018819,
                  1.0 / 545868.0, -1.0 / 113065000.0),
      Polynomial (T, 357.5291092, 35999.0502909, -0.0001536,
                  1.0 / 24490000.0, 0.0),
      Polynomial (T, 134.9633964, 477198.8675055, 0.0087414,
                  1.0 / 69699.0, -1.0 / 14712000.0),
      Polynomial (T, 93.2720950, 483202.0175233, -0.0036539,
                  -1.0 / 3526000.0, 1.0 / 863310000.0),
      M.Modulo (C (119.75) + C (131.849) * T, 360.0),
      M.Modulo (C (53.09) + C (479264.290) * T, 360.0),
      M.Modulo (C (313.45) + C (481266.484) * T, 360.0),
      M.Fma (M.Fma (C (-0.0000074), T, C (-0.002516)), T, 1.0));
   function Angle (A : Arguments; K : Term) return Real is
     (M.Deg_To_Rad (Real (K (1)) * A.D + Real (K (2)) * A.Solar
                   + Real (K (3)) * A.Lunar + Real (K (4)) * A.Node));
   function Weight (E : Real; Solar : Integer) return Real is
      W : Real := 1.0;
   begin
      for I in 1 .. abs Solar loop
         W := W * E;
      end loop;
      return W;
   end Weight;
   procedure Sums (A : Arguments; L, R, B : out Real) is
   begin
      L := 0.0;
      R := 0.0;
      B := 0.0;
      for K of Longitude_Distance loop
         L := L + Real (K (5)) * Weight (A.E, K (2)) * Sin (Angle (A, K));
         R := R + Real (K (6)) * Weight (A.E, K (2)) * Cos (Angle (A, K));
      end loop;
      L := L + (3958.0 * Sin_Deg (A.A1)
           + 1962.0 * Sin_Deg (A.Mean - A.Node) + 318.0 * Sin_Deg (A.A2));
      for K of Latitude_Terms loop
         B := B + Real (K (5)) * Weight (A.E, K (2)) * Sin (Angle (A, K));
      end loop;
      B := B - 2235.0 * Sin_Deg (A.Mean) + 382.0 * Sin_Deg (A.A3)
        + 175.0 * Sin_Deg (A.A1 - A.Node) + 175.0 * Sin_Deg (A.A1 + A.Node)
        + 127.0 * Sin_Deg (A.Mean - A.Lunar)
        - 115.0 * Sin_Deg (A.Mean + A.Lunar);
   end Sums;
   function Moon_Position (Jd_Tt : Real) return Position_Results.Result is
      Check : constant F.Real_Results.Result := F.Mean_Obliquity (Jd_Tt);
      L, R, B : Real;
   begin
      if not Check.Ok then
         return (Ok => False, Fault => Check.Fault);
      end if;
      declare
         A : constant Arguments := Series_Arguments
           ((Jd_Tt - Sky.J2000) / Sky.Days_Per_Julian_Century);
         N : constant Sky.Nutation := F.Nutation (Jd_Tt).Value;
         V : Sky.Moon_Position;
         Eq : F.Equatorial_Results.Result;
      begin
         Sums (A, L, R, B);
         V.Longitude := M.Wrap_Tau (M.Deg_To_Rad (A.Mean + L / 1.0E6));
         V.Latitude := M.Deg_To_Rad (B / 1.0E6);
         V.Distance := C (385000.56) + R / 1000.0;
         V.Parallax := M.Elementary.Arcsin
           (Sky.Earth_Equatorial_Radius_Km / V.Distance);
         V.Apparent_Longitude := M.Wrap_Tau (V.Longitude + N.Longitude);
         Eq := F.Ecliptic_To_Equatorial
           (V.Apparent_Longitude, V.Latitude, Check.Value + N.Obliquity);
         if not Eq.Ok then
            return (Ok => False, Fault => Eq.Fault);
         end if;
         V.Right_Ascension := Eq.Value.Right_Ascension;
         V.Declination := Eq.Value.Declination;
         return (Ok => True, Value => V);
      end;
   end Moon_Position;
   function Moon_Topocentric
     (Jd_Ut1, Delta_T, Latitude, Longitude, Height_M : Real)
      return F.Equatorial_Results.Result
   is
      Jd_Error : constant Error := Check_Ut1 (Jd_Ut1);
      Tt : constant Tm.Real_Results.Result := Tm.Tt_From_Ut1 (Jd_Ut1, Delta_T);
      Observer : constant P.Observer_Results.Result :=
        P.Geocentric_Observer (Latitude, Height_M);
   begin
      if Jd_Error.Kind /= Ok then
         return (Ok => False, Fault => Jd_Error);
      elsif not Tt.Ok then
         return (Ok => False, Fault => Tt.Fault);
      elsif not Observer.Ok
        and then Image (Observer.Fault.Name) = "latitude"
      then
         return (Ok => False, Fault => Observer.Fault);
      elsif Longitude /= Longitude or else abs Longitude > Real'Last then
         return (Ok => False, Fault =>
           Invalid ("longitude", "must be finite"));
      elsif not Observer.Ok then
         return (Ok => False, Fault => Observer.Fault);
      end if;
      declare
         V : constant Position_Results.Result := Moon_Position (Tt.Value);
         Lst : Real;
         Eq : P.Equatorial_Results.Result;
      begin
         if not V.Ok then
            return (Ok => False, Fault => V.Fault);
         end if;
         Lst := M.Wrap_Tau
           (F.Greenwich_Apparent_Sidereal_Time (Jd_Ut1, Tt.Value).Value
            + M.Wrap_Tau (Longitude));
         Eq := P.Topocentric_Equatorial
           (V.Value.Right_Ascension, V.Value.Declination, V.Value.Distance,
            Latitude, Height_M, Lst);
         return (if Eq.Ok then (Ok => True, Value => Eq.Value)
                 else (Ok => False, Fault => Eq.Fault));
      end;
   end Moon_Topocentric;
   function Moon_Horizontal
     (Jd_Ut1, Delta_T, Latitude, Longitude, Height_M : Real)
      return F.Horizontal_Results.Result
   is
      Q : constant F.Equatorial_Results.Result :=
        Moon_Topocentric (Jd_Ut1, Delta_T, Latitude, Longitude, Height_M);
   begin
      if not Q.Ok then
         return (Ok => False, Fault => Q.Fault);
      end if;
      declare
         Tt : constant Real := Tm.Tt_From_Ut1 (Jd_Ut1, Delta_T).Value;
         Lst : constant Real := M.Wrap_Tau
           (F.Greenwich_Apparent_Sidereal_Time (Jd_Ut1, Tt).Value
            + M.Wrap_Tau (Longitude));
      begin
         return F.Equatorial_To_Horizontal
           (Lst - Q.Value.Right_Ascension, Q.Value.Declination, Latitude);
      end;
   end Moon_Horizontal;
end Ricemath_Sky.Moon;
