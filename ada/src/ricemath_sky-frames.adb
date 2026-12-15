with Ricemath_Sky.Math;
package body Ricemath_Sky.Frames
  with SPARK_Mode => Off  --  float order of operations
is

   package M is new Ricemath_Sky.Math (Real);

   --  A constant that Rust builds from an f64.
   function C (X : Long_Float) return Real is (Real (X));

   Arcsec  : constant Real := C (Sky.Pi_64 / 648_000.0);
   Half_Pi : constant Real := C (Sky.Pi_64 / 2.0);

   function Sin (X : Real) return Real is (M.Elementary.Sin (X));
   function Cos (X : Real) return Real is (M.Elementary.Cos (X));
   function Atan2 (Y, X : Real) return Real is (M.Atan2 (Y, X));
   function Hypot (X, Y : Real) return Real is (M.Hypot (X, Y));
   function Wrap_Tau (X : Real) return Real is (M.Wrap_Tau (X));
   function Deg (X : Long_Float) return Real is (M.Deg_To_Rad (C (X)));

   type Error_List is array (Positive range <>) of Error;

   --  The first error of the list, or Ok. The checks have no side effect.
   function First (Es : Error_List) return Error is
   begin
      for E of Es loop
         if E.Kind /= Ok then
            return E;
         end if;
      end loop;
      return (Kind => Ok);
   end First;

   function Is_Finite (X : Real) return Boolean is
     (X = X and then abs X <= Real'Last);

   function Check_Finite (Name : String; V : Real) return Error is
     (if Is_Finite (V) then (Kind => Ok)
      else Invalid (Name, "must be finite"));

   function Check_Latitude (Name : String; V : Real) return Error is
     (if Is_Finite (V) and then V >= -Half_Pi and then V <= Half_Pi
      then (Kind => Ok)
      else Invalid (Name, "must be finite and in [-pi/2, pi/2]"));

   function Check_Jd (Name : String; Jd : Real) return Error is
     (if Is_Finite (Jd) and then abs (Jd - Sky.J2000) <= Sky.Jd_Span
      then (Kind => Ok)
      else Invalid
        (Name, "must be finite and within 365250 days of J2000.0"));

   function Centuries (Jd : Real) return Real is
     ((Jd - Sky.J2000) / Sky.Days_Per_Julian_Century);

   --  Longitude-type and latitude-type angles of a vector (x, y, z).
   function Angles (X, Y, Z : Real) return Sky.Equatorial is
     (Wrap_Tau (Atan2 (Y, X)), Atan2 (Z, Hypot (X, Y)));

   function Mean_Obliquity (Jd_Tt : Real) return Real_Results.Result is
      E : constant Error := Check_Jd ("jd_tt", Jd_Tt);
      T : constant Real := Centuries (Jd_Tt);
   begin
      if E.Kind /= Ok then
         return (Ok => False, Fault => E);
      end if;
      return
        (Ok    => True,
         Value =>
           (((C (0.001_813) * T - C (0.000_59)) * T - C (46.815_0)) * T
            + C (84_381.448)) * Arcsec);
   end Mean_Obliquity;

   function Nutation (Jd_Tt : Real) return Nutation_Results.Result is
      E : constant Error := Check_Jd ("jd_tt", Jd_Tt);
      T : constant Real := Centuries (Jd_Tt);
   begin
      if E.Kind /= Ok then
         return (Ok => False, Fault => E);
      end if;
      declare
         Omega : constant Real :=
           M.Deg_To_Rad
             (((T / C (450_000.0) + C (0.002_070_8)) * T
               - C (1_934.136_261)) * T + C (125.044_52));
         Sun   : constant Real :=
           M.Deg_To_Rad (C (36_000.769_8) * T + C (280.466_5));
         Moon  : constant Real :=
           M.Deg_To_Rad (C (481_267.881_3) * T + C (218.316_5));
         Dpsi  : constant Real :=
           -C (17.20) * Sin (Omega) - C (1.32) * Sin (C (2.0) * Sun)
           - C (0.23) * Sin (C (2.0) * Moon)
           + C (0.21) * Sin (C (2.0) * Omega);
         Deps  : constant Real :=
           C (9.20) * Cos (Omega) + C (0.57) * Cos (C (2.0) * Sun)
           + C (0.10) * Cos (C (2.0) * Moon)
           - C (0.09) * Cos (C (2.0) * Omega);
      begin
         return (Ok => True, Value => (Dpsi * Arcsec, Deps * Arcsec));
      end;
   end Nutation;

   function Ecliptic_To_Equatorial
     (Longitude, Latitude, Obliquity : Real)
      return Equatorial_Results.Result
   is
      E : constant Error :=
        First ([Check_Finite ("longitude", Longitude),
                Check_Latitude ("latitude", Latitude),
                Check_Latitude ("obliquity", Obliquity)]);
   begin
      if E.Kind /= Ok then
         return (Ok => False, Fault => E);
      end if;
      declare
         Sl : constant Real := Sin (Longitude);
         Cl : constant Real := Cos (Longitude);
         Sb : constant Real := Sin (Latitude);
         Cb : constant Real := Cos (Latitude);
         Se : constant Real := Sin (Obliquity);
         Ce : constant Real := Cos (Obliquity);
      begin
         return (Ok    => True,
                 Value => Angles (Cb * Cl, Cb * Sl * Ce - Sb * Se,
                                  Sb * Ce + Cb * Se * Sl));
      end;
   end Ecliptic_To_Equatorial;

   function Equatorial_To_Ecliptic
     (Right_Ascension, Declination, Obliquity : Real)
      return Ecliptic_Results.Result
   is
      E : constant Error :=
        First ([Check_Finite ("right_ascension", Right_Ascension),
                Check_Latitude ("declination", Declination),
                Check_Latitude ("obliquity", Obliquity)]);
   begin
      if E.Kind /= Ok then
         return (Ok => False, Fault => E);
      end if;
      declare
         Sa : constant Real := Sin (Right_Ascension);
         Ca : constant Real := Cos (Right_Ascension);
         Sd : constant Real := Sin (Declination);
         Cd : constant Real := Cos (Declination);
         Se : constant Real := Sin (Obliquity);
         Ce : constant Real := Cos (Obliquity);
         Q  : constant Sky.Equatorial :=
           Angles (Cd * Ca, Cd * Sa * Ce + Sd * Se, Sd * Ce - Cd * Sa * Se);
      begin
         return (Ok    => True,
                 Value => (Q.Right_Ascension, Q.Declination));
      end;
   end Equatorial_To_Ecliptic;

   function Equatorial_To_Horizontal
     (Hour_Angle, Declination, Latitude : Real)
      return Horizontal_Results.Result
   is
      E : constant Error :=
        First ([Check_Finite ("hour_angle", Hour_Angle),
                Check_Latitude ("declination", Declination),
                Check_Latitude ("latitude", Latitude)]);
   begin
      if E.Kind /= Ok then
         return (Ok => False, Fault => E);
      end if;
      declare
         Sh : constant Real := Sin (Hour_Angle);
         Ch : constant Real := Cos (Hour_Angle);
         Sd : constant Real := Sin (Declination);
         Cd : constant Real := Cos (Declination);
         Sp : constant Real := Sin (Latitude);
         Cp : constant Real := Cos (Latitude);
         Q  : constant Sky.Equatorial :=
           Angles (Sd * Cp - Cd * Sp * Ch, -Cd * Sh, Sp * Sd + Cp * Cd * Ch);
      begin
         return (Ok    => True,
                 Value => (Q.Right_Ascension, Q.Declination));
      end;
   end Equatorial_To_Horizontal;

   function Horizontal_To_Equatorial
     (Azimuth, Altitude, Latitude : Real)
      return Hour_Angle_Results.Result
   is
      E : constant Error :=
        First ([Check_Finite ("azimuth", Azimuth),
                Check_Latitude ("altitude", Altitude),
                Check_Latitude ("latitude", Latitude)]);
   begin
      if E.Kind /= Ok then
         return (Ok => False, Fault => E);
      end if;
      declare
         Sa     : constant Real := Sin (Azimuth);
         Ca     : constant Real := Cos (Azimuth);
         Sh     : constant Real := Sin (Altitude);
         Sp_Alt : constant Real := Cos (Altitude);
         Sp     : constant Real := Sin (Latitude);
         Cp     : constant Real := Cos (Latitude);
         X      : constant Real := Sp_Alt * Ca;
         Y      : constant Real := Sp_Alt * Sa;
         Sd     : constant Real := Cp * X + Sp * Sh;
         Ch_Dec : constant Real := -Sp * X + Cp * Sh;
      begin
         return (Ok    => True,
                 Value => (Wrap_Tau (Atan2 (-Y, Ch_Dec)),
                           Atan2 (Sd, Hypot (Y, Ch_Dec))));
      end;
   end Horizontal_To_Equatorial;

   function Parallactic_Angle
     (Hour_Angle, Declination, Latitude : Real) return Real_Results.Result
   is
      E : constant Error :=
        First ([Check_Finite ("hour_angle", Hour_Angle),
                Check_Latitude ("declination", Declination),
                Check_Latitude ("latitude", Latitude)]);
   begin
      if E.Kind /= Ok then
         return (Ok => False, Fault => E);
      end if;
      declare
         Sh : constant Real := Sin (Hour_Angle);
         Ch : constant Real := Cos (Hour_Angle);
         Sd : constant Real := Sin (Declination);
         Cd : constant Real := Cos (Declination);
         Sp : constant Real := Sin (Latitude);
         Cp : constant Real := Cos (Latitude);
      begin
         return (Ok    => True,
                 Value => Atan2 (Sh * Cp, Sp * Cd - Cp * Sd * Ch));
      end;
   end Parallactic_Angle;

   function Greenwich_Mean_Sidereal_Time
     (Jd_Ut1 : Real) return Real_Results.Result
   is
      E : constant Error := Check_Jd ("jd_ut1", Jd_Ut1);
      D : constant Real := Jd_Ut1 - Sky.J2000;
      T : constant Real := D / Sky.Days_Per_Julian_Century;
   begin
      if E.Kind /= Ok then
         return (Ok => False, Fault => E);
      end if;
      declare
         Fraction : constant Real := D - M.Floor (D);
         Theta    : constant Real :=
           (C (280.460_618_37) + C (360.0) * Fraction)
           + C (0.985_647_366_29) * D
           + T * T * (C (0.000_387_933) - T / C (38_710_000.0));
      begin
         return (Ok => True, Value => Wrap_Tau (M.Deg_To_Rad (Theta)));
      end;
   end Greenwich_Mean_Sidereal_Time;

   function Greenwich_Apparent_Sidereal_Time
     (Jd_Ut1, Jd_Tt : Real) return Real_Results.Result
   is
      Mean : constant Real_Results.Result :=
        Greenwich_Mean_Sidereal_Time (Jd_Ut1);
   begin
      if not Mean.Ok then
         return Mean;
      end if;
      declare
         N : constant Nutation_Results.Result := Nutation (Jd_Tt);
         O : constant Real_Results.Result := Mean_Obliquity (Jd_Tt);
      begin
         if not N.Ok then
            return (Ok => False, Fault => N.Fault);
         end if;
         if not O.Ok then
            return O;
         end if;
         declare
            Eps : constant Real := O.Value + N.Value.Obliquity;
         begin
            return (Ok    => True,
                    Value => Wrap_Tau
                      (Mean.Value + N.Value.Longitude * Cos (Eps)));
         end;
      end;
   end Greenwich_Apparent_Sidereal_Time;

   function Angular_Separation
     (Ra1, Dec1, Ra2, Dec2 : Real) return Real_Results.Result
   is
      E : constant Error :=
        First ([Check_Finite ("ra1", Ra1), Check_Latitude ("dec1", Dec1),
                Check_Finite ("ra2", Ra2), Check_Latitude ("dec2", Dec2)]);
   begin
      if E.Kind /= Ok then
         return (Ok => False, Fault => E);
      end if;
      declare
         Da  : constant Real := Ra2 - Ra1;
         S1  : constant Real := Sin (Dec1);
         C1  : constant Real := Cos (Dec1);
         S2  : constant Real := Sin (Dec2);
         C2  : constant Real := Cos (Dec2);
         Sa  : constant Real := Sin (Da);
         Ca  : constant Real := Cos (Da);
         Num : constant Real := Hypot (C2 * Sa, C1 * S2 - S1 * C2 * Ca);
      begin
         return (Ok    => True,
                 Value => Atan2 (Num, S1 * S2 + C1 * C2 * Ca));
      end;
   end Angular_Separation;

   function Precess_Equatorial
     (Right_Ascension, Declination, Jd_Tt_From, Jd_Tt_To : Real)
      return Equatorial_Results.Result
   is
      E : constant Error :=
        First ([Check_Finite ("right_ascension", Right_Ascension),
                Check_Latitude ("declination", Declination),
                Check_Jd ("jd_tt_from", Jd_Tt_From),
                Check_Jd ("jd_tt_to", Jd_Tt_To)]);
   begin
      if E.Kind /= Ok then
         return (Ok => False, Fault => E);
      end if;
      declare
         T0   : constant Real := Centuries (Jd_Tt_From);
         T    : constant Real := Centuries (Jd_Tt_To) - T0;
         Base : constant Real :=
           (-C (0.000_139) * T0 + C (1.396_56)) * T0 + C (2_306.218_1);
         Zeta : constant Real :=
           (((C (0.017_998) * T + (C (0.301_88) - C (0.000_344) * T0)) * T)
            + Base) * T * Arcsec;
         Z    : constant Real :=
           (((C (0.018_203) * T + (C (1.094_68) + C (0.000_066) * T0)) * T)
            + Base) * T * Arcsec;
         Theta_Base : constant Real :=
           (-C (0.000_217) * T0 - C (0.853_30)) * T0 + C (2_004.310_9);
         Theta : constant Real :=
           (((-C (0.041_833) * T - (C (0.426_65) + C (0.000_217) * T0)) * T)
            + Theta_Base) * T * Arcsec;
         Sd : constant Real := Sin (Declination);
         Cd : constant Real := Cos (Declination);
         A  : constant Real := Right_Ascension + Zeta;
         X1 : constant Real := Cd * Cos (A);
         Y1 : constant Real := Cd * Sin (A);
         St : constant Real := Sin (Theta);
         Ct : constant Real := Cos (Theta);
         X2 : constant Real := Ct * X1 - St * Sd;
         Z2 : constant Real := St * X1 + Ct * Sd;
         Sz : constant Real := Sin (Z);
         Cz : constant Real := Cos (Z);
      begin
         return (Ok    => True,
                 Value => Angles (Cz * X2 - Sz * Y1, Sz * X2 + Cz * Y1, Z2));
      end;
   end Precess_Equatorial;

   --  The three constants of the galactic frame, degrees.
   Pole_Ra_Deg  : constant Long_Float := 192.859_48;
   Pole_Dec_Deg : constant Long_Float := 27.128_25;
   Ncp_Lon_Deg  : constant Long_Float := 122.931_92;

   function Equatorial_To_Galactic
     (Right_Ascension, Declination : Real) return Galactic_Results.Result
   is
      E : constant Error :=
        First ([Check_Finite ("right_ascension", Right_Ascension),
                Check_Latitude ("declination", Declination)]);
   begin
      if E.Kind /= Ok then
         return (Ok => False, Fault => E);
      end if;
      declare
         Ap : constant Real := Deg (Pole_Ra_Deg);
         Dp : constant Real := Deg (Pole_Dec_Deg);
         Sd : constant Real := Sin (Declination);
         Cd : constant Real := Cos (Declination);
         Da : constant Real := Right_Ascension - Ap;
         X1 : constant Real := Cd * Cos (Da);
         Y1 : constant Real := Cd * Sin (Da);
         Sp : constant Real := Sin (Dp);
         Cp : constant Real := Cos (Dp);
         X2 : constant Real := X1 * Sp - Sd * Cp;
         Z2 : constant Real := X1 * Cp + Sd * Sp;
      begin
         return (Ok    => True,
                 Value => (Wrap_Tau (Deg (Ncp_Lon_Deg) - Atan2 (Y1, -X2)),
                           Atan2 (Z2, Hypot (X2, Y1))));
      end;
   end Equatorial_To_Galactic;

   function Galactic_To_Equatorial
     (Longitude, Latitude : Real) return Equatorial_Results.Result
   is
      E : constant Error :=
        First ([Check_Finite ("longitude", Longitude),
                Check_Latitude ("latitude", Latitude)]);
   begin
      if E.Kind /= Ok then
         return (Ok => False, Fault => E);
      end if;
      declare
         Ap  : constant Real := Deg (Pole_Ra_Deg);
         Dp  : constant Real := Deg (Pole_Dec_Deg);
         Phi : constant Real := Deg (Ncp_Lon_Deg) - Longitude;
         Sb  : constant Real := Sin (Latitude);
         Cb  : constant Real := Cos (Latitude);
         X2  : constant Real := -Cb * Cos (Phi);
         Y2  : constant Real := Cb * Sin (Phi);
         Sp  : constant Real := Sin (Dp);
         Cp  : constant Real := Cos (Dp);
         X1  : constant Real := X2 * Sp + Sb * Cp;
         Z1  : constant Real := Sb * Sp - X2 * Cp;
         Sa  : constant Real := Sin (Ap);
         Ca  : constant Real := Cos (Ap);
      begin
         return (Ok    => True,
                 Value => Angles (X1 * Ca - Y2 * Sa, X1 * Sa + Y2 * Ca, Z1));
      end;
   end Galactic_To_Equatorial;

end Ricemath_Sky.Frames;
