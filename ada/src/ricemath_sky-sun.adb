with Ricemath_Sky.Math;
with Ricemath_Sky.Time;
package body Ricemath_Sky.Sun
  with SPARK_Mode => Off  --  float order of operations
is
   package M is new Ricemath_Sky.Math (Real);
   package Tm is new Ricemath_Sky.Time (Real, Sky);
   function C (X : Long_Float) return Real is (Real (X));
   function Check_Ut1 (Jd : Real) return Error is
     (if Jd = Jd and then abs Jd <= Real'Last
         and then abs (Jd - Sky.J2000) <= Sky.Jd_Span
      then (Kind => Ok) else Invalid
        ("jd_ut1", "must be finite and within 365250 days of J2000.0"));
   function Sin (X : Real) return Real renames M.Elementary.Sin;
   function Cos (X : Real) return Real renames M.Elementary.Cos;
   function Mean_Longitude (T : Real) return Real is
     (C (280.46646) + C (36000.76983) * T + C (0.0003032) * T * T);

   function Sun_Position (Jd_Tt : Real) return Position_Results.Result is
      Check : constant F.Real_Results.Result := F.Mean_Obliquity (Jd_Tt);
   begin
      if not Check.Ok then
         return (Ok => False, Fault => Check.Fault);
      end if;
      declare
         T : constant Real :=
           (Jd_Tt - Sky.J2000) / Sky.Days_Per_Julian_Century;
         L0 : constant Real := Mean_Longitude (T);
         Anomaly : constant Real := M.Deg_To_Rad
           (C (357.52911) + C (35999.05029) * T - C (0.0001537) * T * T);
         E : constant Real := C (0.016708634) - C (0.000042037) * T
           - C (0.0000001267) * T * T;
         Centre : constant Real :=
           (C (1.914602) - C (0.004817) * T - C (0.000014) * T * T)
           * Sin (Anomaly) + ((C (0.019993) - C (0.000101) * T)
           * Sin (2.0 * Anomaly) + C (0.000289) * Sin (3.0 * Anomaly));
         True_Deg : constant Real := M.Modulo (L0, 360.0) + Centre;
         V : constant Real := Anomaly + Centre * C (Sky.Pi_64 / 180.0);
         Distance : constant Real :=
           C (1.000001018) * (1.0 - E * E) / (1.0 + E * Cos (V));
         Omega : constant Real := M.Deg_To_Rad (C (125.04) - C (1934.136) * T);
         Apparent : constant Real := M.Wrap_Tau (M.Deg_To_Rad
           (True_Deg - C (0.00569) - C (0.00478) * Sin (Omega)));
         Obliquity : constant Real := Check.Value
           + M.Deg_To_Rad (C (0.00256) * Cos (Omega));
         Eq : constant F.Equatorial_Results.Result :=
           F.Ecliptic_To_Equatorial (Apparent, 0.0, Obliquity);
      begin
         if not Eq.Ok then
            return (Ok => False, Fault => Eq.Fault);
         end if;
         return (Ok => True, Value =>
           (M.Wrap_Tau (M.Deg_To_Rad (True_Deg)), Apparent, Distance,
            Eq.Value.Right_Ascension, Eq.Value.Declination));
      end;
   end Sun_Position;

   function Equation_Of_Time (Jd_Tt : Real) return F.Real_Results.Result is
      S : constant Position_Results.Result := Sun_Position (Jd_Tt);
   begin
      if not S.Ok then
         return (Ok => False, Fault => S.Fault);
      end if;
      declare
         T : constant Real :=
           (Jd_Tt - Sky.J2000) / Sky.Days_Per_Julian_Century;
         N : constant Sky.Nutation := F.Nutation (Jd_Tt).Value;
         Eps : constant Real := F.Mean_Obliquity (Jd_Tt).Value + N.Obliquity;
         E : constant Real := M.Wrap_Tau
           (M.Deg_To_Rad (Mean_Longitude (T)) - M.Deg_To_Rad (C (0.0057183))
            - S.Value.Right_Ascension + N.Longitude * Cos (Eps));
      begin
         return (Ok => True, Value =>
           (if E > C (Sky.Pi_64) then E - C (2.0 * Sky.Pi_64) else E));
      end;
   end Equation_Of_Time;

   function Sun_Hour_Angle (Jd_Ut1, Delta_T, Longitude : Real)
      return F.Real_Results.Result
   is
      Jd_Error : constant Error := Check_Ut1 (Jd_Ut1);
      Tt : constant Tm.Real_Results.Result := Tm.Tt_From_Ut1 (Jd_Ut1, Delta_T);
   begin
      if Jd_Error.Kind /= Ok then
         return (Ok => False, Fault => Jd_Error);
      elsif not Tt.Ok then
         return (Ok => False, Fault => Tt.Fault);
      elsif Longitude /= Longitude or else abs Longitude > Real'Last then
         return (Ok => False, Fault =>
           Invalid ("longitude", "must be finite"));
      end if;
      declare
         S : constant Position_Results.Result := Sun_Position (Tt.Value);
      begin
         if not S.Ok then
            return (Ok => False, Fault => S.Fault);
         end if;
         return (Ok => True, Value => M.Wrap_Tau
           (F.Greenwich_Apparent_Sidereal_Time (Jd_Ut1, Tt.Value).Value
            + M.Wrap_Tau (Longitude) - S.Value.Right_Ascension));
      end;
   end Sun_Hour_Angle;

   function Sun_Horizontal (Jd_Ut1, Delta_T, Latitude, Longitude : Real)
      return F.Horizontal_Results.Result
   is
      Jd_Error : constant Error := Check_Ut1 (Jd_Ut1);
      Tt : constant Tm.Real_Results.Result := Tm.Tt_From_Ut1 (Jd_Ut1, Delta_T);
      Lat : constant F.Horizontal_Results.Result :=
        F.Equatorial_To_Horizontal (0.0, 0.0, Latitude);
   begin
      if Jd_Error.Kind /= Ok then
         return (Ok => False, Fault => Jd_Error);
      elsif not Tt.Ok then
         return (Ok => False, Fault => Tt.Fault);
      elsif not Lat.Ok then
         return (Ok => False, Fault => Lat.Fault);
      end if;
      declare
         H : constant F.Real_Results.Result :=
           Sun_Hour_Angle (Jd_Ut1, Delta_T, Longitude);
      begin
         if not H.Ok then
            return (Ok => False, Fault => H.Fault);
         end if;
         return F.Equatorial_To_Horizontal
           (H.Value, Sun_Position (Tt.Value).Value.Declination, Latitude);
      end;
   end Sun_Horizontal;
end Ricemath_Sky.Sun;
