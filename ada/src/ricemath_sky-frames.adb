with Ada.Strings.Fixed;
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

   --  The arithmetic of Mean_Obliquity, for the plain and the batch call.
   function Obliquity_Value (Jd_Tt : Real) return Real is
      T : constant Real := Centuries (Jd_Tt);
   begin
      return
        (((C (0.001_813) * T - C (0.000_59)) * T - C (46.815_0)) * T
         + C (84_381.448)) * Arcsec;
   end Obliquity_Value;

   function Mean_Obliquity (Jd_Tt : Real) return Real_Results.Result is
      E : constant Error := Check_Jd ("jd_tt", Jd_Tt);
   begin
      if E.Kind /= Ok then
         return (Ok => False, Fault => E);
      end if;
      return (Ok => True, Value => Obliquity_Value (Jd_Tt));
   end Mean_Obliquity;

   procedure Mean_Obliquity_Batch
     (Jd_Tt : Sky.Real_Array; Output : out Sky.Real_Array;
      Bad_Index : out Integer; Fault : out Error)
   is
      Out_Off : constant Natural := Output'First;
   begin
      Bad_Index := -1;
      Fault := (Kind => Ok);
      for K in 0 .. Jd_Tt'Length - 1 loop
         declare
            A : constant Real := Jd_Tt (Jd_Tt'First + K);
            E : constant Error := Check_Jd ("jd_tt", A);
         begin
            if E.Kind = Ok then
               Output (Out_Off + K) := Obliquity_Value (A);
            else
               Output (Out_Off + K) := M.Nan;
               if Bad_Index < 0 then
                  Bad_Index := K;
                  Fault := E;
               end if;
            end if;
         end;
      end loop;
   end Mean_Obliquity_Batch;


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

   --  The arithmetic of the mean sidereal time, for the plain and batch call.
   function Gmst_Value (Jd_Ut1 : Real) return Real is
      D        : constant Real := Jd_Ut1 - Sky.J2000;
      T        : constant Real := D / Sky.Days_Per_Julian_Century;
      Fraction : constant Real := D - M.Floor (D);
      Theta    : constant Real :=
        (C (280.460_618_37) + C (360.0) * Fraction)
        + C (0.985_647_366_29) * D
        + T * T * (C (0.000_387_933) - T / C (38_710_000.0));
   begin
      return Wrap_Tau (M.Deg_To_Rad (Theta));
   end Gmst_Value;

   function Greenwich_Mean_Sidereal_Time
     (Jd_Ut1 : Real) return Real_Results.Result
   is
      E : constant Error := Check_Jd ("jd_ut1", Jd_Ut1);
   begin
      if E.Kind /= Ok then
         return (Ok => False, Fault => E);
      end if;
      return (Ok => True, Value => Gmst_Value (Jd_Ut1));
   end Greenwich_Mean_Sidereal_Time;

   procedure Greenwich_Mean_Sidereal_Time_Batch
     (Jd_Ut1 : Sky.Real_Array; Output : out Sky.Real_Array;
      Bad_Index : out Integer; Fault : out Error)
   is
      Out_Off : constant Natural := Output'First;
   begin
      Bad_Index := -1;
      Fault := (Kind => Ok);
      for K in 0 .. Jd_Ut1'Length - 1 loop
         declare
            A : constant Real := Jd_Ut1 (Jd_Ut1'First + K);
            E : constant Error := Check_Jd ("jd_ut1", A);
         begin
            if E.Kind = Ok then
               Output (Out_Off + K) := Gmst_Value (A);
            else
               Output (Out_Off + K) := M.Nan;
               if Bad_Index < 0 then
                  Bad_Index := K;
                  Fault := E;
               end if;
            end if;
         end;
      end loop;
   end Greenwich_Mean_Sidereal_Time_Batch;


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

   --  Numbers with an uncertainty: forward-mode derivatives of the same
   --  formulas (as src/frames.rs); the value is the plain result.

   Inf : constant Real := Real'Last;

   subtype Grad4 is U.Gradient_Array (1 .. 4);
   type Dual is record
      V : Real;
      G : Grad4;
   end record;

      function Var (X : Real; I : Positive) return Dual is
     ((X, [for J in 1 .. 4 => (if J = I then 1.0 else 0.0)]));
   function Lin (A, B : Dual; Ka, Kb, V : Real) return Dual is
     ((V, [for J in 1 .. 4 => Ka * A.G (J) + Kb * B.G (J)]));

   function "+" (A, B : Dual) return Dual is (Lin (A, B, 1.0, 1.0, A.V + B.V));
   function "-" (A, B : Dual) return Dual is
     (Lin (A, B, 1.0, -1.0, A.V - B.V));
   function "*" (A, B : Dual) return Dual is
     (Lin (A, B, B.V, A.V, A.V * B.V));
   function "*" (A : Dual; X : Real) return Dual is
     (Lin (A, A, X, 0.0, A.V * X));
   function "+" (A : Dual; X : Real) return Dual is ((A.V + X, A.G));
   function "-" (A : Dual; X : Real) return Dual is ((A.V - X, A.G));
   function "/" (A : Dual; X : Real) return Dual is
     (Lin (A, A, 1.0 / X, 0.0, A.V / X));
   function "-" (A : Dual) return Dual is (Lin (A, A, -1.0, 0.0, -A.V));

   function Sin (A : Dual) return Dual is
     (Lin (A, A, Cos (A.V), 0.0, Sin (A.V)));
   function Cos (A : Dual) return Dual is
     (Lin (A, A, -Sin (A.V), 0.0, Cos (A.V)));
   function Hypot (A, B : Dual) return Dual is
     (Lin (A, B, A.V / Hypot (A.V, B.V), B.V / Hypot (A.V, B.V),
           Hypot (A.V, B.V)));
   function Atan2 (Y, X : Dual) return Dual is
     (Lin (Y, X, X.V / Hypot (X.V, Y.V) / Hypot (X.V, Y.V),
           -Y.V / Hypot (X.V, Y.V) / Hypot (X.V, Y.V), Atan2 (Y.V, X.V)));
   function Deg_Rad (A : Dual) return Dual is
     (Lin (A, A, C (Sky.Pi_64 / 180.0), 0.0, M.Deg_To_Rad (A.V)));

   function Cent (Jd : Dual) return Dual is
     ((Jd - Sky.J2000) / Sky.Days_Per_Julian_Century);

   function Obliquity_D (Jd : Dual) return Dual is
      T : constant Dual := Cent (Jd);
   begin
      return (((T * 0.001_813 + (-0.000_59)) * T + (-46.815_0)) * T
              + 84_381.448) * Arcsec;
   end Obliquity_D;

   procedure Nutation_D (Jd : Dual; Dpsi, Deps : out Dual) is
      T     : constant Dual := Cent (Jd);
      Omega : constant Dual :=
        Deg_Rad (((T / 450_000.0 + 0.002_070_8) * T + (-1_934.136_261)) * T
                 + 125.044_52);
      Sun   : constant Dual := Deg_Rad (T * 36_000.769_8 + 280.466_5);
      Moon  : constant Dual := Deg_Rad (T * 481_267.881_3 + 218.316_5);
   begin
      Dpsi := (Sin (Omega) * (-17.20) + Sin (Sun * 2.0) * (-1.32)
               + Sin (Moon * 2.0) * (-0.23) + Sin (Omega * 2.0) * 0.21)
              * Arcsec;
      Deps := (Cos (Omega) * 9.20 + Cos (Sun * 2.0) * 0.57
               + Cos (Moon * 2.0) * 0.10 + Cos (Omega * 2.0) * (-0.09))
              * Arcsec;
   end Nutation_D;

   function Gmst_D (Jd : Dual) return Dual is
      D : constant Dual := Jd - Sky.J2000;
      T : constant Dual := D / Sky.Days_Per_Julian_Century;
      Fraction : constant Dual := D - M.Floor (D.V);
   begin
      return Deg_Rad
        ((Fraction * 360.0 + 280.460_618_37) + D * 0.985_647_366_29
         + T * T * ((T / 38_710_000.0) * (-1.0) + 0.000_387_933));
   end Gmst_D;

   --  Range and name of one input.
   type Spec is record
      Lo, Hi : Real;
      Name   : U.Text;
   end record;
   type Spec_Array is array (Positive range <>) of Spec;
   type Measured_Array is array (Positive range <>) of Measured;

   function Any_Of (N : String) return Spec is (-Inf, Inf, U.Name_Of (N));
   function Lat_Of (N : String) return Spec is
     (-Half_Pi, Half_Pi, U.Name_Of (N));
   function Jd_Of (N : String) return Spec is
     (Sky.J2000 - Sky.Jd_Span, Sky.J2000 + Sky.Jd_Span, U.Name_Of (N));

   procedure Fail (F : Error) is
   begin
      raise U.Binding_Error with Error_Text (F);
   end Fail;

   function Fin
     (Raw : Real; D : Dual; Ms : Measured_Array; Sp : Spec_Array;
      Corr : Matrix) return Propagated
   is
      N : constant Positive := Ms'Length;
      X, Sd, Lo, Hi : U.Gradient_Array (1 .. N);
      Names : U.Name_Array (1 .. N);
   begin
      for I in 1 .. N loop
         X (I) := Ms (Ms'First + I - 1).Value;
         Sd (I) := Ms (Ms'First + I - 1).Std_Dev;
         Lo (I) := Sp (Sp'First + I - 1).Lo;
         Hi (I) := Sp (Sp'First + I - 1).Hi;
         Names (I) := Sp (Sp'First + I - 1).Name;
      end loop;
      for I in 1 .. N loop
         if Sd (I) > 0.0 and then Sd (I) <= Inf
           and then not (abs D.G (I) <= Inf)
         then
            raise U.Binding_Error with
              "unavailable: no single slope with respect to "
              & Ada.Strings.Fixed.Trim (Names (I), Ada.Strings.Right);
         end if;
      end loop;
      return U.Build (Raw, D.G (1 .. N), X, Sd, Lo, Hi, Names, Corr);
   end Fin;

   function Fin2
     (Ra, Rb : Real; Da, Db : Dual; Ms : Measured_Array; Sp : Spec_Array;
      Corr : Matrix) return Pair
   is
      A : constant Propagated := Fin (Ra, Da, Ms, Sp, Corr);
      B : constant Propagated := Fin (Rb, Db, Ms, Sp, Corr);
   begin
      return (N => A.N, A => A, B => B);
   end Fin2;

   function Mean_Obliquity
     (Jd_Tt : Measured; Corr : Matrix := U.No_Corr) return Propagated
   is
      P : constant Real_Results.Result := Mean_Obliquity (Jd_Tt.Value);
   begin
      if not P.Ok then
         Fail (P.Fault);
      end if;
      return Fin (P.Value, Obliquity_D (Var (Jd_Tt.Value, 1)), [Jd_Tt],
                  [Jd_Of ("jd_tt")], Corr);
   end Mean_Obliquity;

   function Nutation
     (Jd_Tt : Measured; Corr : Matrix := U.No_Corr) return Pair
   is
      P : constant Nutation_Results.Result := Nutation (Jd_Tt.Value);
      Dp, De : Dual;
   begin
      if not P.Ok then
         Fail (P.Fault);
      end if;
      Nutation_D (Var (Jd_Tt.Value, 1), Dp, De);
      return Fin2 (P.Value.Longitude, P.Value.Obliquity, Dp, De, [Jd_Tt],
                   [Jd_Of ("jd_tt")], Corr);
   end Nutation;

   function Ecliptic_To_Equatorial
     (Longitude, Latitude, Obliquity : Measured; Corr : Matrix := U.No_Corr)
      return Pair
   is
      P : constant Equatorial_Results.Result :=
        Ecliptic_To_Equatorial
          (Longitude.Value, Latitude.Value, Obliquity.Value);
   begin
      if not P.Ok then
         Fail (P.Fault);
      end if;
      declare
         L : constant Dual := Var (Longitude.Value, 1);
         B : constant Dual := Var (Latitude.Value, 2);
         E : constant Dual := Var (Obliquity.Value, 3);
         X : constant Dual := Cos (B) * Cos (L);
         Y : constant Dual := Cos (B) * Sin (L) * Cos (E) - Sin (B) * Sin (E);
         Z : constant Dual := Sin (B) * Cos (E) + Cos (B) * Sin (E) * Sin (L);
      begin
         return Fin2 (P.Value.Right_Ascension, P.Value.Declination,
                      Atan2 (Y, X), Atan2 (Z, Hypot (X, Y)),
                      [Longitude, Latitude, Obliquity],
                      [Any_Of ("longitude"), Lat_Of ("latitude"),
                       Lat_Of ("obliquity")], Corr);
      end;
   end Ecliptic_To_Equatorial;

   function Equatorial_To_Ecliptic
     (Right_Ascension, Declination, Obliquity : Measured;
      Corr : Matrix := U.No_Corr) return Pair
   is
      P : constant Ecliptic_Results.Result :=
        Equatorial_To_Ecliptic
          (Right_Ascension.Value, Declination.Value, Obliquity.Value);
   begin
      if not P.Ok then
         Fail (P.Fault);
      end if;
      declare
         A : constant Dual := Var (Right_Ascension.Value, 1);
         D : constant Dual := Var (Declination.Value, 2);
         E : constant Dual := Var (Obliquity.Value, 3);
         X : constant Dual := Cos (D) * Cos (A);
         Y : constant Dual := Cos (D) * Sin (A) * Cos (E) + Sin (D) * Sin (E);
         Z : constant Dual := Sin (D) * Cos (E) - Cos (D) * Sin (A) * Sin (E);
      begin
         return Fin2 (P.Value.Longitude, P.Value.Latitude,
                      Atan2 (Y, X), Atan2 (Z, Hypot (X, Y)),
                      [Right_Ascension, Declination, Obliquity],
                      [Any_Of ("right_ascension"), Lat_Of ("declination"),
                       Lat_Of ("obliquity")], Corr);
      end;
   end Equatorial_To_Ecliptic;

   function Equatorial_To_Horizontal
     (Hour_Angle, Declination, Latitude : Measured;
      Corr : Matrix := U.No_Corr) return Pair
   is
      P : constant Horizontal_Results.Result :=
        Equatorial_To_Horizontal
          (Hour_Angle.Value, Declination.Value, Latitude.Value);
   begin
      if not P.Ok then
         Fail (P.Fault);
      end if;
      declare
         H  : constant Dual := Var (Hour_Angle.Value, 1);
         D  : constant Dual := Var (Declination.Value, 2);
         Ph : constant Dual := Var (Latitude.Value, 3);
         X  : constant Dual :=
           Sin (D) * Cos (Ph) - Cos (D) * Sin (Ph) * Cos (H);
         Y  : constant Dual := -(Cos (D) * Sin (H));
         Z  : constant Dual :=
           Sin (Ph) * Sin (D) + Cos (Ph) * Cos (D) * Cos (H);
      begin
         return Fin2 (P.Value.Azimuth, P.Value.Altitude,
                      Atan2 (Y, X), Atan2 (Z, Hypot (X, Y)),
                      [Hour_Angle, Declination, Latitude],
                      [Any_Of ("hour_angle"), Lat_Of ("declination"),
                       Lat_Of ("latitude")], Corr);
      end;
   end Equatorial_To_Horizontal;

   function Horizontal_To_Equatorial
     (Azimuth, Altitude, Latitude : Measured; Corr : Matrix := U.No_Corr)
      return Pair
   is
      P : constant Hour_Angle_Results.Result :=
        Horizontal_To_Equatorial
          (Azimuth.Value, Altitude.Value, Latitude.Value);
   begin
      if not P.Ok then
         Fail (P.Fault);
      end if;
      declare
         A  : constant Dual := Var (Azimuth.Value, 1);
         H  : constant Dual := Var (Altitude.Value, 2);
         Ph : constant Dual := Var (Latitude.Value, 3);
         X  : constant Dual := Cos (H) * Cos (A);
         Y  : constant Dual := Cos (H) * Sin (A);
         Sd : constant Dual := Cos (Ph) * X + Sin (Ph) * Sin (H);
         Ch : constant Dual := -(Sin (Ph) * X) + Cos (Ph) * Sin (H);
      begin
         return Fin2 (P.Value.Hour_Angle, P.Value.Declination,
                      Atan2 (-Y, Ch), Atan2 (Sd, Hypot (Y, Ch)),
                      [Azimuth, Altitude, Latitude],
                      [Any_Of ("azimuth"), Lat_Of ("altitude"),
                       Lat_Of ("latitude")], Corr);
      end;
   end Horizontal_To_Equatorial;

   function Parallactic_Angle
     (Hour_Angle, Declination, Latitude : Measured;
      Corr : Matrix := U.No_Corr) return Propagated
   is
      P : constant Real_Results.Result :=
        Parallactic_Angle
          (Hour_Angle.Value, Declination.Value, Latitude.Value);
   begin
      if not P.Ok then
         Fail (P.Fault);
      end if;
      declare
         H  : constant Dual := Var (Hour_Angle.Value, 1);
         D  : constant Dual := Var (Declination.Value, 2);
         Ph : constant Dual := Var (Latitude.Value, 3);
      begin
         return Fin (P.Value,
                     Atan2 (Sin (H) * Cos (Ph),
                            Sin (Ph) * Cos (D) - Cos (Ph) * Sin (D) * Cos (H)),
                     [Hour_Angle, Declination, Latitude],
                     [Any_Of ("hour_angle"), Lat_Of ("declination"),
                      Lat_Of ("latitude")], Corr);
      end;
   end Parallactic_Angle;

   function Greenwich_Mean_Sidereal_Time
     (Jd_Ut1 : Measured; Corr : Matrix := U.No_Corr) return Propagated
   is
      P : constant Real_Results.Result :=
        Greenwich_Mean_Sidereal_Time (Jd_Ut1.Value);
   begin
      if not P.Ok then
         Fail (P.Fault);
      end if;
      return Fin (P.Value, Gmst_D (Var (Jd_Ut1.Value, 1)), [Jd_Ut1],
                  [Jd_Of ("jd_ut1")], Corr);
   end Greenwich_Mean_Sidereal_Time;

   function Greenwich_Apparent_Sidereal_Time
     (Jd_Ut1, Jd_Tt : Measured; Corr : Matrix := U.No_Corr)
      return Propagated
   is
      P : constant Real_Results.Result :=
        Greenwich_Apparent_Sidereal_Time (Jd_Ut1.Value, Jd_Tt.Value);
   begin
      if not P.Ok then
         Fail (P.Fault);
      end if;
      declare
         B : constant Dual := Var (Jd_Tt.Value, 2);
         Dpsi, Deps : Dual;
      begin
         Nutation_D (B, Dpsi, Deps);
         return Fin (P.Value,
                     Gmst_D (Var (Jd_Ut1.Value, 1))
                     + Dpsi * Cos (Obliquity_D (B) + Deps),
                     [Jd_Ut1, Jd_Tt], [Jd_Of ("jd_ut1"), Jd_Of ("jd_tt")],
                     Corr);
      end;
   end Greenwich_Apparent_Sidereal_Time;

   function Angular_Separation
     (Ra1, Dec1, Ra2, Dec2 : Measured; Corr : Matrix := U.No_Corr)
      return Propagated
   is
      P : constant Real_Results.Result :=
        Angular_Separation (Ra1.Value, Dec1.Value, Ra2.Value, Dec2.Value);
   begin
      if not P.Ok then
         Fail (P.Fault);
      end if;
      declare
         A1 : constant Dual := Var (Ra1.Value, 1);
         D1 : constant Dual := Var (Dec1.Value, 2);
         A2 : constant Dual := Var (Ra2.Value, 3);
         D2 : constant Dual := Var (Dec2.Value, 4);
         Da : constant Dual := A2 - A1;
         Num : constant Dual :=
           Hypot (Cos (D2) * Sin (Da),
                  Cos (D1) * Sin (D2) - Sin (D1) * Cos (D2) * Cos (Da));
      begin
         return Fin (P.Value,
                     Atan2 (Num, Sin (D1) * Sin (D2)
                                 + Cos (D1) * Cos (D2) * Cos (Da)),
                     [Ra1, Dec1, Ra2, Dec2],
                     [Any_Of ("ra1"), Lat_Of ("dec1"), Any_Of ("ra2"),
                      Lat_Of ("dec2")], Corr);
      end;
   end Angular_Separation;

   function Precess_Equatorial
     (Right_Ascension, Declination, Jd_Tt_From, Jd_Tt_To : Measured;
      Corr : Matrix := U.No_Corr) return Pair
   is
      P : constant Equatorial_Results.Result :=
        Precess_Equatorial
          (Right_Ascension.Value, Declination.Value, Jd_Tt_From.Value,
           Jd_Tt_To.Value);
   begin
      if not P.Ok then
         Fail (P.Fault);
      end if;
      declare
         Ra   : constant Dual := Var (Right_Ascension.Value, 1);
         Dec  : constant Dual := Var (Declination.Value, 2);
         T0   : constant Dual := Cent (Var (Jd_Tt_From.Value, 3));
         T    : constant Dual := Cent (Var (Jd_Tt_To.Value, 4)) - T0;
         Base : constant Dual :=
           ((T0 * (-0.000_139) + 1.396_56) * T0) + 2_306.218_1;
         Zeta : constant Dual :=
           ((((T * 0.017_998 + (T0 * (-0.000_344) + 0.301_88)) * T) + Base)
            * T) * Arcsec;
         Z    : constant Dual :=
           ((((T * 0.018_203 + (T0 * 0.000_066 + 1.094_68)) * T) + Base)
            * T) * Arcsec;
         Tb   : constant Dual :=
           ((T0 * (-0.000_217) + (-0.853_30)) * T0) + 2_004.310_9;
         Th   : constant Dual :=
           ((((T * (-0.041_833) - (T0 * 0.000_217 + 0.426_65)) * T) + Tb)
            * T) * Arcsec;
         A    : constant Dual := Ra + Zeta;
         X1   : constant Dual := Cos (Dec) * Cos (A);
         Y1   : constant Dual := Cos (Dec) * Sin (A);
         Z1   : constant Dual := Sin (Dec);
         X2   : constant Dual := Cos (Th) * X1 - Sin (Th) * Z1;
         Z2   : constant Dual := Sin (Th) * X1 + Cos (Th) * Z1;
         X3   : constant Dual := Cos (Z) * X2 - Sin (Z) * Y1;
         Y3   : constant Dual := Sin (Z) * X2 + Cos (Z) * Y1;
      begin
         return Fin2 (P.Value.Right_Ascension, P.Value.Declination,
                      Atan2 (Y3, X3), Atan2 (Z2, Hypot (X3, Y3)),
                      [Right_Ascension, Declination, Jd_Tt_From, Jd_Tt_To],
                      [Any_Of ("right_ascension"), Lat_Of ("declination"),
                       Jd_Of ("jd_tt_from"), Jd_Of ("jd_tt_to")], Corr);
      end;
   end Precess_Equatorial;

   function Equatorial_To_Galactic
     (Right_Ascension, Declination : Measured; Corr : Matrix := U.No_Corr)
      return Pair
   is
      P : constant Galactic_Results.Result :=
        Equatorial_To_Galactic (Right_Ascension.Value, Declination.Value);
   begin
      if not P.Ok then
         Fail (P.Fault);
      end if;
      declare
         Ra  : constant Dual := Var (Right_Ascension.Value, 1);
         Dec : constant Dual := Var (Declination.Value, 2);
         Ap  : constant Real := Deg (Pole_Ra_Deg);
         Dp  : constant Real := Deg (Pole_Dec_Deg);
         Da  : constant Dual := (Ra.V - Ap, Ra.G);
         X1  : constant Dual := Cos (Dec) * Cos (Da);
         Y1  : constant Dual := Cos (Dec) * Sin (Da);
         Sp  : constant Real := Sin (Dp);
         Cp  : constant Real := Cos (Dp);
         X2  : constant Dual := X1 * Sp - Sin (Dec) * Cp;
         Z2  : constant Dual := X1 * Cp + Sin (Dec) * Sp;
         L   : constant Dual := -(Atan2 (Y1, -X2));
      begin
         return Fin2 (P.Value.Longitude, P.Value.Latitude,
                      (L.V + Deg (Ncp_Lon_Deg), L.G),
                      Atan2 (Z2, Hypot (X2, Y1)),
                      [Right_Ascension, Declination],
                      [Any_Of ("right_ascension"), Lat_Of ("declination")],
                      Corr);
      end;
   end Equatorial_To_Galactic;

   function Galactic_To_Equatorial
     (Longitude, Latitude : Measured; Corr : Matrix := U.No_Corr)
      return Pair
   is
      P : constant Equatorial_Results.Result :=
        Galactic_To_Equatorial (Longitude.Value, Latitude.Value);
   begin
      if not P.Ok then
         Fail (P.Fault);
      end if;
      declare
         L   : constant Dual := Var (Longitude.Value, 1);
         B   : constant Dual := Var (Latitude.Value, 2);
         Ap  : constant Real := Deg (Pole_Ra_Deg);
         Dp  : constant Real := Deg (Pole_Dec_Deg);
         Phi : constant Dual := -L + Deg (Ncp_Lon_Deg);
         X2  : constant Dual := -(Cos (B) * Cos (Phi));
         Y2  : constant Dual := Cos (B) * Sin (Phi);
         Sp  : constant Real := Sin (Dp);
         Cp  : constant Real := Cos (Dp);
         X1  : constant Dual := X2 * Sp + Sin (B) * Cp;
         Z1  : constant Dual := Sin (B) * Sp - X2 * Cp;
         Sa  : constant Real := Sin (Ap);
         Ca  : constant Real := Cos (Ap);
         X3  : constant Dual := X1 * Ca - Y2 * Sa;
         Y3  : constant Dual := X1 * Sa + Y2 * Ca;
      begin
         return Fin2 (P.Value.Right_Ascension, P.Value.Declination,
                      Atan2 (Y3, X3), Atan2 (Z1, Hypot (X3, Y3)),
                      [Longitude, Latitude],
                      [Any_Of ("longitude"), Lat_Of ("latitude")], Corr);
      end;
   end Galactic_To_Equatorial;

end Ricemath_Sky.Frames;
