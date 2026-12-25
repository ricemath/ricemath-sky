with Ada.Strings.Fixed;
with Ricemath_Sky.Math;
with Ricemath_Sky.Time;
package body Ricemath_Sky.Sun with SPARK_Mode => Off is  --  float math
   package M is new Ricemath_Sky.Math (Real);
   package Tm is new Ricemath_Sky.Time (Real, Sky);
   function C (X : Long_Float) return Real is (Real (X));
   function Local_Error (Jd, Dt, Lat, Lon : Real) return Error is
     (F.First ([F.Check_Jd ("jd_ut1", Jd), Tm.Check_Delta_T (Dt),
                F.Check_Latitude ("latitude", Lat),
                F.Check_Finite ("longitude", Lon)]));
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
      E : constant Error := Local_Error (Jd_Ut1, Delta_T, 0.0, Longitude);
      Tt : constant Tm.Real_Results.Result := Tm.Tt_From_Ut1 (Jd_Ut1, Delta_T);
   begin
      if E.Kind /= Ok then
         return (Ok => False, Fault => E);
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
      E : constant Error :=
        Local_Error (Jd_Ut1, Delta_T, Latitude, Longitude);
      Tt : constant Tm.Real_Results.Result := Tm.Tt_From_Ut1 (Jd_Ut1, Delta_T);
   begin
      if E.Kind /= Ok then
         return (Ok => False, Fault => E);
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

   --  Derivatives of the formulas of Sun_Position by the chain rule (as
   --  src/sun.rs): T in centuries, the output per day is the slope / 36525.
   function Sun_Position
     (Jd_Tt : Measured; Corr : Matrix := F.U.No_Corr)
      return Position_Propagated
   is
      Pl : constant Position_Results.Result := Sun_Position (Jd_Tt.Value);
      K  : constant Real := C (Sky.Pi_64 / 180.0);
   begin
      if not Pl.Ok then
         raise F.U.Binding_Error with Error_Text (Pl.Fault);
      end if;
      declare
         Per_Day : constant Real := 1.0 / Sky.Days_Per_Julian_Century;
         T  : constant Real :=
           (Jd_Tt.Value - Sky.J2000) / Sky.Days_Per_Julian_Century;
         Mr : constant Real :=
           M.Deg_To_Rad
             (C (357.52911) + C (35999.05029) * T - C (0.0001537) * T * T);
         Dm : constant Real := K * (C (35999.05029) - C (0.0003074) * T);
         C1 : constant Real :=
           C (1.914602) - C (0.004817) * T - C (0.000014) * T * T;
         C2 : constant Real := C (0.019993) - C (0.000101) * T;
         Dc : constant Real :=
           (-C (0.004817) - C (0.000028) * T) * Sin (Mr)
           + C1 * Cos (Mr) * Dm
           - C (0.000101) * Sin (2.0 * Mr)
           + C2 * 2.0 * Cos (2.0 * Mr) * Dm
           + C (0.000289) * 3.0 * Cos (3.0 * Mr) * Dm;
         Dl0 : constant Real := C (36000.76983) + C (0.0006064) * T;
         D_True : constant Real := Dl0 + Dc;
         E  : constant Real := C (0.016708634) - C (0.000042037) * T
           - C (0.0000001267) * T * T;
         De : constant Real := -C (0.000042037) - C (0.0000002534) * T;
         Centre : constant Real :=
           C1 * Sin (Mr) + (C2 * Sin (2.0 * Mr)
                            + C (0.000289) * Sin (3.0 * Mr));
         V  : constant Real := Mr + Centre * K;
         Dv : constant Real := Dm + Dc * K;
         Den : constant Real := 1.0 + E * Cos (V);
         Dden : constant Real := De * Cos (V) - E * Sin (V) * Dv;
         D_Dist : constant Real :=
           C (1.000001018)
           * (-2.0 * E * De / Den - (1.0 - E * E) * Dden / (Den * Den));
         Om : constant Real := M.Deg_To_Rad (C (125.04) - C (1934.136) * T);
         Dom : constant Real := -C (1934.136) * K;
         D_App : constant Real := K * (D_True - C (0.00478) * Cos (Om) * Dom);
         Mo : constant Propagated := F.Mean_Obliquity ((Jd_Tt.Value, 0.0));
         D_Obl : constant Real :=
           Mo.Gradient (1)
           - K * C (0.00256) * Sin (Om) * Dom * Per_Day;
         Raw_Obl : constant Real :=
           Mo.Raw + M.Deg_To_Rad (C (0.00256) * Cos (Om));
         Eq : constant F.Pair :=
           F.Ecliptic_To_Equatorial
             ((Pl.Value.Apparent_Longitude, 0.0), (0.0, 0.0),
              (Raw_Obl, 0.0));
         X  : constant F.U.Gradient_Array (1 .. 1) := [Jd_Tt.Value];
         Sd : constant F.U.Gradient_Array (1 .. 1) := [Jd_Tt.Std_Dev];
         Lo : constant F.U.Gradient_Array (1 .. 1) :=
           [Sky.J2000 - Sky.Jd_Span];
         Hi : constant F.U.Gradient_Array (1 .. 1) :=
           [Sky.J2000 + Sky.Jd_Span];
         Nm : constant F.U.Name_Array (1 .. 1) := [F.U.Name_Of ("jd_tt")];

         function One (Raw, Slope : Real) return Propagated is
           (F.U.Build (Raw, [Slope], X, Sd, Lo, Hi, Nm, Corr));
      begin
         if not F.U.Is_Valid_Std (Jd_Tt.Std_Dev) then
            raise F.U.Binding_Error with
              "std_dev of jd_tt must be finite and at least 0";
         end if;
         return
           (True_Longitude     => One (Pl.Value.True_Longitude,
                                       K * D_True * Per_Day),
            Apparent_Longitude => One (Pl.Value.Apparent_Longitude,
                                       D_App * Per_Day),
            Distance           => One (Pl.Value.Distance, D_Dist * Per_Day),
            Right_Ascension    =>
              One (Pl.Value.Right_Ascension,
                   Eq.A.Gradient (1) * D_App * Per_Day
                   + Eq.A.Gradient (3) * D_Obl),
            Declination        =>
              One (Pl.Value.Declination,
                   Eq.B.Gradient (1) * D_App * Per_Day
                   + Eq.B.Gradient (3) * D_Obl));
      end;
   end Sun_Position;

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

   function Equation_Of_Time
     (Jd_Tt : Measured; Corr : Matrix := F.U.No_Corr) return Propagated
   is
      P : constant F.Real_Results.Result := Equation_Of_Time (Jd_Tt.Value);

      function Ev (X : U.Gradient_Array) return U.Gradient_Array is
         R : constant F.Real_Results.Result := Equation_Of_Time (X (X'First));
      begin
         if not R.Ok then
            return Raise_Fault (R.Fault);
         end if;
         return [R.Value];
      end Ev;
   begin
      if not P.Ok then
         raise U.Binding_Error with Error_Text (P.Fault);
      end if;
      return U.Num_Propagate
        (Ev'Access, 1, P.Value, [Jd_Tt.Value], [Jd_Tt.Std_Dev], [0.01],
         U_Tau, [U_Jd_Lo], [U_Jd_Hi], [U_Name ("jd_tt")], Corr);
   end Equation_Of_Time;

   function Sun_Hour_Angle
     (Jd_Ut1, Delta_T, Longitude : Measured; Corr : Matrix := F.U.No_Corr)
      return Propagated
   is
      P : constant F.Real_Results.Result :=
        Sun_Hour_Angle (Jd_Ut1.Value, Delta_T.Value, Longitude.Value);

      function Ev (X : U.Gradient_Array) return U.Gradient_Array is
         R : constant F.Real_Results.Result :=
           Sun_Hour_Angle (X (X'First), X (X'First + 1), X (X'First + 2));
      begin
         if not R.Ok then
            return Raise_Fault (R.Fault);
         end if;
         return [R.Value];
      end Ev;
   begin
      if not P.Ok then
         raise U.Binding_Error with Error_Text (P.Fault);
      end if;
      return U.Num_Propagate
        (Ev'Access, 1, P.Value,
         [Jd_Ut1.Value, Delta_T.Value, Longitude.Value],
         [Jd_Ut1.Std_Dev, Delta_T.Std_Dev, Longitude.Std_Dev],
         [0.01, 1.0, 1.0E-4], U_Tau,
         [U_Jd_Lo, -Real (1.0E6), -U_Inf], [U_Jd_Hi, Real (1.0E6), U_Inf],
         [U_Name ("jd_ut1"), U_Name ("delta_t"), U_Name ("longitude")], Corr);
   end Sun_Hour_Angle;

   function Sun_Horizontal
     (Jd_Ut1, Delta_T, Latitude, Longitude : Measured;
      Corr : Matrix := F.U.No_Corr) return F.Pair
   is
      P : constant F.Horizontal_Results.Result :=
        Sun_Horizontal
          (Jd_Ut1.Value, Delta_T.Value, Latitude.Value, Longitude.Value);

      function Ev (X : U.Gradient_Array) return U.Gradient_Array is
         R : constant F.Horizontal_Results.Result :=
           Sun_Horizontal
             (X (X'First), X (X'First + 1), X (X'First + 2),
              X (X'First + 3));
      begin
         if not R.Ok then
            return Raise_Fault (R.Fault);
         end if;
         return [R.Value.Azimuth, R.Value.Altitude];
      end Ev;

      X  : constant U.Gradient_Array (1 .. 4) :=
        [Jd_Ut1.Value, Delta_T.Value, Latitude.Value, Longitude.Value];
      Sd : constant U.Gradient_Array (1 .. 4) :=
        [Jd_Ut1.Std_Dev, Delta_T.Std_Dev, Latitude.Std_Dev,
         Longitude.Std_Dev];
      St : constant U.Gradient_Array (1 .. 4) := [0.01, 1.0, 1.0E-4, 1.0E-4];
      Lo : constant U.Gradient_Array (1 .. 4) :=
        [U_Jd_Lo, -Real (1.0E6), -U_Half_Pi, -U_Inf];
      Hi : constant U.Gradient_Array (1 .. 4) :=
        [U_Jd_Hi, Real (1.0E6), U_Half_Pi, U_Inf];
      Nm : constant U.Name_Array (1 .. 4) :=
        [U_Name ("jd_ut1"), U_Name ("delta_t"), U_Name ("latitude"),
         U_Name ("longitude")];
   begin
      if not P.Ok then
         raise U.Binding_Error with Error_Text (P.Fault);
      end if;
      for I in Sd'Range loop
         if not U.Is_Valid_Std (Sd (I)) then
            raise U.Binding_Error with
              "std_dev of " & Ada.Strings.Fixed.Trim
                (Nm (I), Ada.Strings.Right)
              & " must be finite and at least 0";
         end if;
      end loop;
      if abs (U_Half_Pi - abs P.Value.Altitude) < Real (1.0E-9)
        and then (for some I in Sd'Range => Sd (I) > 0.0)
      then
         raise U.Binding_Error with
           "unavailable: the azimuth has no slope at the zenith";
      end if;
      declare
         A : constant Propagated :=
           U.Num_Propagate
             (Ev'Access, 1, P.Value.Azimuth, X, Sd, St, U_Tau, Lo, Hi, Nm,
              Corr);
         B : constant Propagated :=
           U.Num_Propagate
             (Ev'Access, 2, P.Value.Altitude, X, Sd, St, 0.0, Lo, Hi, Nm,
              Corr);
      begin
         return (N => 4, A => A, B => B);
      end;
   end Sun_Horizontal;
end Ricemath_Sky.Sun;
