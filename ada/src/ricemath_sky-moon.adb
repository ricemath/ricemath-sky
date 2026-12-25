with Ada.Strings.Fixed;
with Ricemath_Sky.Math;
with Ricemath_Sky.Time;
with Ricemath_Sky.Parallax;
package body Ricemath_Sky.Moon with SPARK_Mode => Off is  --  float math
   package M is new Ricemath_Sky.Math (Real);
   package Tm is new Ricemath_Sky.Time (Real, Sky);
   package P is new Ricemath_Sky.Parallax (Real, Sky);
   function C (X : Long_Float) return Real is (Real (X));
   function Local_Error (Jd, Dt, Lat, Lon : Real) return Error is
     (F.First ([F.Check_Jd ("jd_ut1", Jd), Tm.Check_Delta_T (Dt),
                F.Check_Latitude ("latitude", Lat),
                F.Check_Finite ("longitude", Lon)]));
   function Sin (X : Real) return Real renames M.Elementary.Sin;
   function Cos (X : Real) return Real renames M.Elementary.Cos;
   function Sin_Deg (X : Real) return Real is (Sin (M.Deg_To_Rad (X)));
   type Term is array (1 .. 6) of Integer;
   type Terms is array (Positive range <>) of Term;
   Longitude_Distance : constant Terms :=
     [
      [0, 0, 1, 0, 6288774, -20905355], [2, 0, -1, 0, 1274027, -3699111],
      [2, 0, 0, 0, 658314, -2955968], [0, 0, 2, 0, 213618, -569925],
      [0, 1, 0, 0, -185116, 48888], [0, 0, 0, 2, -114332, -3149],
      [2, 0, -2, 0, 58793, 246158], [2, -1, -1, 0, 57066, -152138],
      [2, 0, 1, 0, 53322, -170733], [2, -1, 0, 0, 45758, -204586],
      [0, 1, -1, 0, -40923, -129620], [1, 0, 0, 0, -34720, 108743],
      [0, 1, 1, 0, -30383, 104755], [2, 0, 0, -2, 15327, 10321],
      [0, 0, 1, 2, -12528, 0], [0, 0, 1, -2, 10980, 79661],
      [4, 0, -1, 0, 10675, -34782], [0, 0, 3, 0, 10034, -23210],
      [4, 0, -2, 0, 8548, -21636], [2, 1, -1, 0, -7888, 24208],
      [2, 1, 0, 0, -6766, 30824], [1, 0, -1, 0, -5163, -8379],
      [1, 1, 0, 0, 4987, -16675], [2, -1, 1, 0, 4036, -12831],
      [2, 0, 2, 0, 3994, -10445], [4, 0, 0, 0, 3861, -11650],
      [2, 0, -3, 0, 3665, 14403], [0, 1, -2, 0, -2689, -7003],
      [2, 0, -1, 2, -2602, 0], [2, -1, -2, 0, 2390, 10056],
      [1, 0, 1, 0, -2348, 6322], [2, -2, 0, 0, 2236, -9884],
      [0, 1, 2, 0, -2120, 5751], [0, 2, 0, 0, -2069, 0],
      [2, -2, -1, 0, 2048, -4950], [2, 0, 1, -2, -1773, 4130],
      [2, 0, 0, 2, -1595, 0], [4, -1, -1, 0, 1215, -3958],
      [0, 0, 2, 2, -1110, 0], [3, 0, -1, 0, -892, 3258],
      [2, 1, 1, 0, -810, 2616], [4, -1, -2, 0, 759, -1897],
      [0, 2, -1, 0, -713, -2117], [2, 2, -1, 0, -700, 2354],
      [2, 1, -2, 0, 691, 0], [2, -1, 0, -2, 596, 0], [4, 0, 1, 0, 549, -1423],
      [0, 0, 4, 0, 537, -1117], [4, -1, 0, 0, 520, -1571],
      [1, 0, -2, 0, -487, -1739], [2, 1, 0, -2, -399, 0],
      [0, 0, 2, -2, -381, -4421], [1, 1, 1, 0, 351, 0], [3, 0, -2, 0, -340, 0],
      [4, 0, -3, 0, 330, 0], [2, -1, 2, 0, 327, 0], [0, 2, 1, 0, -323, 1165],
      [1, 1, -1, 0, 299, 0], [2, 0, 3, 0, 294, 0], [2, 0, -1, -2, 0, 8752]
     ];
   Latitude_Terms : constant Terms :=
     [
      [0, 0, 0, 1, 5128122, 0], [0, 0, 1, 1, 280602, 0],
      [0, 0, 1, -1, 277693, 0], [2, 0, 0, -1, 173237, 0],
      [2, 0, -1, 1, 55413, 0], [2, 0, -1, -1, 46271, 0],
      [2, 0, 0, 1, 32573, 0], [0, 0, 2, 1, 17198, 0], [2, 0, 1, -1, 9266, 0],
      [0, 0, 2, -1, 8822, 0], [2, -1, 0, -1, 8216, 0], [2, 0, -2, -1, 4324, 0],
      [2, 0, 1, 1, 4200, 0], [2, 1, 0, -1, -3359, 0], [2, -1, -1, 1, 2463, 0],
      [2, -1, 0, 1, 2211, 0], [2, -1, -1, -1, 2065, 0],
      [0, 1, -1, -1, -1870, 0], [4, 0, -1, -1, 1828, 0],
      [0, 1, 0, 1, -1794, 0], [0, 0, 0, 3, -1749, 0], [0, 1, -1, 1, -1565, 0],
      [1, 0, 0, 1, -1491, 0], [0, 1, 1, 1, -1475, 0], [0, 1, 1, -1, -1410, 0],
      [0, 1, 0, -1, -1344, 0], [1, 0, 0, -1, -1335, 0], [0, 0, 3, 1, 1107, 0],
      [4, 0, 0, -1, 1021, 0], [4, 0, -1, 1, 833, 0], [0, 0, 1, -3, 777, 0],
      [4, 0, -2, 1, 671, 0], [2, 0, 0, -3, 607, 0], [2, 0, 2, -1, 596, 0],
      [2, -1, 1, -1, 491, 0], [2, 0, -2, 1, -451, 0], [0, 0, 3, -1, 439, 0],
      [2, 0, 2, 1, 422, 0], [2, 0, -3, -1, 421, 0], [2, 1, -1, 1, -366, 0],
      [2, 1, 0, 1, -351, 0], [4, 0, 0, 1, 331, 0], [2, -1, 1, 1, 315, 0],
      [2, -2, 0, -1, 302, 0], [0, 0, 1, 3, -283, 0], [2, 1, 1, -1, -229, 0],
      [1, 1, 0, -1, 223, 0], [1, 1, 0, 1, 223, 0], [0, 1, -2, -1, -220, 0],
      [2, 1, -1, -1, -220, 0], [1, 0, 1, 1, -185, 0], [2, -1, -2, -1, 181, 0],
      [0, 1, 2, 1, -177, 0], [4, 0, -2, -1, 176, 0], [4, -1, -1, -1, 166, 0],
      [1, 0, 1, -1, -164, 0], [4, 0, 1, -1, 132, 0], [1, 0, -1, -1, -119, 0],
      [4, -1, 0, -1, 115, 0], [2, -2, 0, 1, 107, 0]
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
     (if Solar = 0 then 1.0 elsif abs Solar = 1 then E else E * E);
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
      E : constant Error :=
        Local_Error (Jd_Ut1, Delta_T, Latitude, Longitude);
      Observer : constant P.Observer_Results.Result :=
        P.Geocentric_Observer (Latitude, Height_M);
      Tt : constant Tm.Real_Results.Result := Tm.Tt_From_Ut1 (Jd_Ut1, Delta_T);
   begin
      if E.Kind /= Ok then
         return (Ok => False, Fault => E);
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

   --  Numeric-gradient overloads (see the spec).
   package U renames F.U;
   U_Tau     : constant Real := Real (2.0 * Sky.Pi_64);
   U_Half_Pi : constant Real := Real (Sky.Pi_64 / 2.0);
   U_Inf     : constant Real := Real'Last;
   U_Jd_Lo   : constant Real := Sky.J2000 - Sky.Jd_Span;
   U_Jd_Hi   : constant Real := Sky.J2000 + Sky.Jd_Span;

   function U_Name (S : String) return U.Text is (U.Name_Of (S));

   function Raise_Fault (E : Error) return U.Gradient_Array is
   begin
      raise U.Binding_Error with Error_Text (E);
      return [0.0];
   end Raise_Fault;

   procedure Check_Std (Sd : U.Gradient_Array; Nm : U.Name_Array) is
   begin
      for I in Sd'Range loop
         if not U.Is_Valid_Std (Sd (I)) then
            raise U.Binding_Error with
              "std_dev of " & Ada.Strings.Fixed.Trim
                (Nm (I), Ada.Strings.Right)
              & " must be finite and at least 0";
         end if;
      end loop;
   end Check_Std;

   function Moon_Position
     (Jd_Tt : Measured; Corr : Matrix := F.U.No_Corr)
      return Position_Propagated
   is
      Pl : constant Position_Results.Result := Moon_Position (Jd_Tt.Value);

      function Ev (X : U.Gradient_Array) return U.Gradient_Array is
         R : constant Position_Results.Result := Moon_Position (X (X'First));
      begin
         if not R.Ok then
            return Raise_Fault (R.Fault);
         end if;
         return [R.Value.Longitude, R.Value.Latitude, R.Value.Distance,
                 R.Value.Parallax, R.Value.Apparent_Longitude,
                 R.Value.Right_Ascension, R.Value.Declination];
      end Ev;

      function One (Index : Positive; Raw, Wrap : Real) return Propagated is
        (U.Num_Propagate
           (Ev'Access, Index, Raw, [Jd_Tt.Value], [Jd_Tt.Std_Dev], [0.01],
            Wrap, [U_Jd_Lo], [U_Jd_Hi], [U_Name ("jd_tt")], Corr));
   begin
      if not Pl.Ok then
         raise U.Binding_Error with Error_Text (Pl.Fault);
      end if;
      Check_Std ([Jd_Tt.Std_Dev], [U_Name ("jd_tt")]);
      return
        (Longitude          => One (1, Pl.Value.Longitude, U_Tau),
         Latitude           => One (2, Pl.Value.Latitude, 0.0),
         Distance           => One (3, Pl.Value.Distance, 0.0),
         Parallax           => One (4, Pl.Value.Parallax, 0.0),
         Apparent_Longitude => One (5, Pl.Value.Apparent_Longitude, U_Tau),
         Right_Ascension    => One (6, Pl.Value.Right_Ascension, U_Tau),
         Declination        => One (7, Pl.Value.Declination, 0.0));
   end Moon_Position;

   Obs_X_Step : constant U.Gradient_Array (1 .. 5) :=
     [0.01, 1.0, 1.0E-4, 1.0E-4, 10.0];

   function Obs_Lo return U.Gradient_Array is
     ([U_Jd_Lo, -Real (1.0E6), -U_Half_Pi, -U_Inf, -Real (10_000.0)]);
   function Obs_Hi return U.Gradient_Array is
     ([U_Jd_Hi, Real (1.0E6), U_Half_Pi, U_Inf, Real (100_000.0)]);
   function Obs_Names return U.Name_Array is
     ([U_Name ("jd_ut1"), U_Name ("delta_t"), U_Name ("latitude"),
       U_Name ("longitude"), U_Name ("height_m")]);

   function Moon_Topocentric
     (Jd_Ut1, Delta_T, Latitude, Longitude, Height_M : Measured;
      Corr : Matrix := F.U.No_Corr) return F.Pair
   is
      P : constant F.Equatorial_Results.Result :=
        Moon_Topocentric
          (Jd_Ut1.Value, Delta_T.Value, Latitude.Value, Longitude.Value,
           Height_M.Value);

      function Ev (X : U.Gradient_Array) return U.Gradient_Array is
         R : constant F.Equatorial_Results.Result :=
           Moon_Topocentric
             (X (X'First), X (X'First + 1), X (X'First + 2),
              X (X'First + 3), X (X'First + 4));
      begin
         if not R.Ok then
            return Raise_Fault (R.Fault);
         end if;
         return [R.Value.Right_Ascension, R.Value.Declination];
      end Ev;

      X  : constant U.Gradient_Array (1 .. 5) :=
        [Jd_Ut1.Value, Delta_T.Value, Latitude.Value, Longitude.Value,
         Height_M.Value];
      Sd : constant U.Gradient_Array (1 .. 5) :=
        [Jd_Ut1.Std_Dev, Delta_T.Std_Dev, Latitude.Std_Dev,
         Longitude.Std_Dev, Height_M.Std_Dev];
   begin
      if not P.Ok then
         raise U.Binding_Error with Error_Text (P.Fault);
      end if;
      Check_Std (Sd, Obs_Names);
      declare
         A : constant Propagated :=
           U.Num_Propagate
             (Ev'Access, 1, P.Value.Right_Ascension, X, Sd, Obs_X_Step,
              U_Tau, Obs_Lo, Obs_Hi, Obs_Names, Corr);
         B : constant Propagated :=
           U.Num_Propagate
             (Ev'Access, 2, P.Value.Declination, X, Sd, Obs_X_Step, 0.0,
              Obs_Lo, Obs_Hi, Obs_Names, Corr);
      begin
         return (N => 5, A => A, B => B);
      end;
   end Moon_Topocentric;

   function Moon_Horizontal
     (Jd_Ut1, Delta_T, Latitude, Longitude, Height_M : Measured;
      Corr : Matrix := F.U.No_Corr) return F.Pair
   is
      P : constant F.Horizontal_Results.Result :=
        Moon_Horizontal
          (Jd_Ut1.Value, Delta_T.Value, Latitude.Value, Longitude.Value,
           Height_M.Value);

      function Ev (X : U.Gradient_Array) return U.Gradient_Array is
         R : constant F.Horizontal_Results.Result :=
           Moon_Horizontal
             (X (X'First), X (X'First + 1), X (X'First + 2),
              X (X'First + 3), X (X'First + 4));
      begin
         if not R.Ok then
            return Raise_Fault (R.Fault);
         end if;
         return [R.Value.Azimuth, R.Value.Altitude];
      end Ev;

      X  : constant U.Gradient_Array (1 .. 5) :=
        [Jd_Ut1.Value, Delta_T.Value, Latitude.Value, Longitude.Value,
         Height_M.Value];
      Sd : constant U.Gradient_Array (1 .. 5) :=
        [Jd_Ut1.Std_Dev, Delta_T.Std_Dev, Latitude.Std_Dev,
         Longitude.Std_Dev, Height_M.Std_Dev];
   begin
      if not P.Ok then
         raise U.Binding_Error with Error_Text (P.Fault);
      end if;
      Check_Std (Sd, Obs_Names);
      if abs (U_Half_Pi - abs P.Value.Altitude) < Real (1.0E-9)
        and then (for some I in Sd'Range => Sd (I) > 0.0)
      then
         raise U.Binding_Error with
           "unavailable: the azimuth has no slope at the zenith";
      end if;
      declare
         A : constant Propagated :=
           U.Num_Propagate
             (Ev'Access, 1, P.Value.Azimuth, X, Sd, Obs_X_Step, U_Tau,
              Obs_Lo, Obs_Hi, Obs_Names, Corr);
         B : constant Propagated :=
           U.Num_Propagate
             (Ev'Access, 2, P.Value.Altitude, X, Sd, Obs_X_Step, 0.0,
              Obs_Lo, Obs_Hi, Obs_Names, Corr);
      begin
         return (N => 5, A => A, B => B);
      end;
   end Moon_Horizontal;
end Ricemath_Sky.Moon;
