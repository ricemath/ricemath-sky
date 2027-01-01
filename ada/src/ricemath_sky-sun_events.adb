with Ricemath_Sky.Sun;
with Ricemath_Sky.Math;
with Ricemath_Sky.Time;
package body Ricemath_Sky.Sun_Events with SPARK_Mode => Off is  --  float math
   package S is new Ricemath_Sky.Sun (Real, Sky);
   package Math is new Ricemath_Sky.Math (Real);
   package D is new Ricemath_Sky.Time (Real, Sky);
   Pi : constant Real := Real (Sky.Pi_64);
   Tau : constant Real := Real (2.0 * Sky.Pi_64);
   Radians : constant Long_Float := Sky.Pi_64 / 180.0;
   Half_Pi : constant Long_Float := Sky.Pi_64 / 2.0;
   Width : constant Real := Real (Long_Float'(1.0 / 1_073_741_824.0));
   function Sun_Body (Jd_Tt, Altitude : Real) return Rs.Body_Results.Result is
      G : constant S.Position_Results.Result := S.Sun_Position (Jd_Tt);
   begin
      if not G.Ok then return (False, G.Fault); end if;
      return (True, (G.Value.Right_Ascension, G.Value.Declination, Altitude));
   end Sun_Body;
   function Sun_Rise_Set
     (Jd_Ut1_Start, Delta_T, Latitude, Longitude : Real)
      return Rs.Events_Results.Result
   is
      function Body_At (Jd : Real) return Rs.Body_Results.Result is
        (Sun_Body (Jd, Sky.Sun_Rise_Set_Altitude));
   begin
      return Rs.Rise_Transit_Set
        (Jd_Ut1_Start, Delta_T, Latitude, Longitude, Body_At'Access);
   end Sun_Rise_Set;
   function Twilight
     (Jd_Ut1_Start, Delta_T, Latitude, Longitude : Real; Kind : Sky.Twilight)
      return Rs.Events_Results.Result
   is
      Degrees : constant Real :=
        (case Kind is when Sky.Civil => -6.0, when Sky.Nautical => -12.0,
         when Sky.Astronomical => -18.0);
      Altitude : constant Real := Degrees * Real (Radians);
      function Body_At (Jd : Real) return Rs.Body_Results.Result is
        (Sun_Body (Jd, Altitude));
   begin
      return Rs.Rise_Transit_Set
        (Jd_Ut1_Start, Delta_T, Latitude, Longitude, Body_At'Access);
   end Twilight;
   function Residual (Jd, Target : Real) return F.Real_Results.Result is
      G : constant S.Position_Results.Result := S.Sun_Position (Jd);
      R : Real;
   begin
      if not G.Ok then return (False, G.Fault); end if;
      R := Math.Wrap_Tau (G.Value.Apparent_Longitude - Target);
      return (True, (if R > Pi then R - Tau else R));
   end Residual;
   function Bisect (Left, Right, Target : Real)
      return F.Real_Results.Result
   is
      A : Real := Left;
      B : Real := Right;
      Mid : Real;
      G : F.Real_Results.Result;
   begin
      while B - A > Width loop
         Mid := (A + B) / 2.0;
         exit when Mid = A or else Mid = B;
         G := Residual (Mid, Target);
         if not G.Ok then return G; end if;
         if G.Value < 0.0 then A := Mid; else B := Mid; end if;
      end loop;
      return (True, (A + B) / 2.0);
   end Bisect;
   function Next_Solar_Longitude (Jd_Tt, Longitude : Real)
      return F.Real_Results.Result
   is
      E : Error := F.Check_Jd ("jd_tt", Jd_Tt);
      Target, A, B : Real;
      Ga, Gb : F.Real_Results.Result;
   begin
      if E.Kind /= Ok then return (False, E); end if;
      E := F.Check_Finite ("longitude", Longitude);
      if E.Kind /= Ok then return (False, E); end if;
      Target := Math.Wrap_Tau (Longitude);
      A := Jd_Tt;
      Ga := Residual (A, Target);
      if not Ga.Ok then return Ga; end if;
      for J in 1 .. 370 loop
         B := A + 1.0;
         Gb := Residual (B, Target);
         if not Gb.Ok then return Gb; end if;
         if Ga.Value < 0.0 and then Gb.Value >= 0.0
           and then Gb.Value - Ga.Value < 1.0
         then
            return Bisect (A, B, Target);
         end if;
         A := B;
         Ga := Gb;
      end loop;
      return (False, No_Convergence_Error
        ("no solar longitude crossing bracketed in 370 days"));
   end Next_Solar_Longitude;
   function Equinox_Solstice (Year : Integer; K : Long_Long_Integer)
      return F.Real_Results.Result
   is
      Jd : D.Real_Results.Result;
   begin
      if Year not in -9999 .. 9999 then
         return (False, Invalid ("year", "must be in -9999 ..= 9999"));
      end if;
      if K not in 0 .. 3 then
         return (False, Invalid ("k", "must be in 0 ..= 3"));
      end if;
      Jd := D.Julian_Day (Year, 3 + 3 * Integer (K), 1.0);
      if not Jd.Ok then return (False, Jd.Fault); end if;
      return Next_Solar_Longitude (Jd.Value, Real (K) * Real (Half_Pi));
   end Equinox_Solstice;

   function Next_Solar_Longitude
     (Jd_Tt, Longitude : Measured; Corr : Matrix := F.U.No_Corr)
      return Propagated
   is
      Pl : constant F.Real_Results.Result :=
        Next_Solar_Longitude (Jd_Tt.Value, Longitude.Value);
      Target : constant Real := Math.Wrap_Tau (Longitude.Value);
      Big : constant Real := 1.0E30;

      function Moved (D : Real) return Boolean is
         R : constant F.Real_Results.Result :=
           Next_Solar_Longitude (Jd_Tt.Value + D, Longitude.Value);
      begin
         return R.Ok and then abs (R.Value - Pl.Value) > 1.0E-3;
      end Moved;

      --  Slope of the wrapped residual at the event, per day.
      function Slope return Real is
         H  : constant Real := 0.01;
         Ra : constant F.Real_Results.Result :=
           Residual (Pl.Value - H, Target);
         Rb : constant F.Real_Results.Result :=
           Residual (Pl.Value + H, Target);
      begin
         if not (Ra.Ok and then Rb.Ok) then
            raise F.U.Binding_Error with
              "unavailable: the slope is not defined";
         end if;
         return (Rb.Value - Ra.Value) / (2.0 * H);
      end Slope;
   begin
      if not Pl.Ok then
         raise F.U.Binding_Error with Error_Text (Pl.Fault);
      end if;
      if not (F.U.Is_Valid_Std (Jd_Tt.Std_Dev)
              and then F.U.Is_Valid_Std (Longitude.Std_Dev))
      then
         raise F.U.Binding_Error with
           "std_dev must be finite and at least 0";
      end if;
      if Jd_Tt.Std_Dev > 0.0
        and then (Moved (-2.0 * Jd_Tt.Std_Dev)
                  or else Moved (2.0 * Jd_Tt.Std_Dev))
      then
         raise F.U.Binding_Error with
           "unavailable: the selected event changes within 2 standard"
           & " deviations of the start day";
      end if;
      return F.U.Build
        (Pl.Value, [0.0, 1.0 / Slope], [Jd_Tt.Value, Longitude.Value],
         [Jd_Tt.Std_Dev, Longitude.Std_Dev],
         [Sky.J2000 - Sky.Jd_Span, -Big], [Sky.J2000 + Sky.Jd_Span, Big],
         [F.U.Name_Of ("jd_tt"), F.U.Name_Of ("longitude")], Corr);
   end Next_Solar_Longitude;
   function Sun_Times
     (Year, Month, Day : Integer;
      Utc_Offset_Hours, Latitude_Deg, Longitude_Deg : Real)
      return Sun_Times_Results.Result
   is
      Jd : constant D.Real_Results.Result :=
        D.Julian_Day (Year, Month, Real (Day));
      Dt : D.Real_Results.Result;
      Main, Civil, Nautical, Astro : Rs.Events_Results.Result;
      Start, Lat, Lon, Mid : Real;
      V : Sun_Times_Values;
      Pos : S.Position_Results.Result;
      --  Reject NaN and infinities as well as finite out-of-range values.
      function In_Range (X, Limit : Real) return Boolean is
        (X >= -Limit and then X <= Limit);
      function Hour (Event : Sky.Optional_Time) return Sky.Optional_Time is
        (if Event.Present then (True, (Event.Jd - Start) * 24.0)
         else (Present => False));
   begin
      if not Jd.Ok then return (False, Jd.Fault); end if;
      if not In_Range (Utc_Offset_Hours, 14.0) then
         return (False, Invalid ("utc_offset_hours", "outside range"));
      end if;
      if not In_Range (Latitude_Deg, 90.0) then
         return (False, Invalid ("latitude_deg", "outside range"));
      end if;
      if not In_Range (Longitude_Deg, 180.0) then
         return (False, Invalid ("longitude_deg", "outside range"));
      end if;
      Dt := D.Delta_T (Real (Year) + (Real (Month) - 0.5) / 12.0);
      if not Dt.Ok then return (False, Dt.Fault); end if;
      Start := Jd.Value - Utc_Offset_Hours / 24.0;
      Lat := Latitude_Deg * Real (Radians);
      Lon := Longitude_Deg * Real (Radians);
      Main := Sun_Rise_Set (Start, Dt.Value, Lat, Lon);
      if not Main.Ok then return (False, Main.Fault); end if;
      Civil := Twilight (Start, Dt.Value, Lat, Lon, Sky.Civil);
      if not Civil.Ok then return (False, Civil.Fault); end if;
      Nautical := Twilight (Start, Dt.Value, Lat, Lon, Sky.Nautical);
      if not Nautical.Ok then return (False, Nautical.Fault); end if;
      Astro := Twilight (Start, Dt.Value, Lat, Lon, Sky.Astronomical);
      if not Astro.Ok then return (False, Astro.Fault); end if;
      V := (Hour (Main.Value.Rise), Hour (Main.Value.Transit),
            Hour (Main.Value.The_Set), Hour (Civil.Value.Rise),
            Hour (Civil.Value.The_Set), Hour (Nautical.Value.Rise),
            Hour (Nautical.Value.The_Set), Hour (Astro.Value.Rise),
            Hour (Astro.Value.The_Set), 0.0, Dt.Value, Normal);
      if V.Sunrise.Present and then V.Sunset.Present then
         V.Day_Length := V.Sunset.Jd - V.Sunrise.Jd;
         if V.Sunset.Jd <= V.Sunrise.Jd then
            V.Day_Length := V.Day_Length + 24.0;
         end if;
      elsif V.Sunrise.Present then
         V.Day_Length := 24.0 - V.Sunrise.Jd;
      elsif V.Sunset.Present then
         V.Day_Length := V.Sunset.Jd;
      else
         Mid := (if V.Noon.Present then V.Noon.Jd else 12.0);
         Pos := S.Sun_Position (Start + Mid / 24.0 + Dt.Value / 86_400.0);
         if not Pos.Ok then return (False, Pos.Fault); end if;
         if Pi / 2.0 - abs (Lat - Pos.Value.Declination)
           > Sky.Sun_Rise_Set_Altitude
         then
            V.Kind := Polar_Day;
            V.Day_Length := 24.0;
         else
            V.Kind := Polar_Night;
         end if;
      end if;
      return (True, V);
   end Sun_Times;
end Ricemath_Sky.Sun_Events;
