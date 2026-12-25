with Ricemath_Sky.Math;
with Ricemath_Sky.Sun;
with Ricemath_Sky.Moon;
with Ricemath_Sky.Illumination;
with Ricemath_Sky.Parallax;
with Ricemath_Sky.Time;
package body Ricemath_Sky.Phases with SPARK_Mode => Off is  --  float math
   package Math is new Ricemath_Sky.Math (Real);
   package P is new Ricemath_Sky.Parallax (Real, Sky);
   package T is new Ricemath_Sky.Time (Real, Sky);
   package S is new Ricemath_Sky.Sun (Real, Sky);
   package M is new Ricemath_Sky.Moon (Real, Sky);
   package I is new Ricemath_Sky.Illumination (Real, Sky);
   Pi : constant Real := Real (Sky.Pi_64);
   Tau : constant Real := Real (2.0 * Sky.Pi_64);
   Half_Pi : constant Real := Real (Sky.Pi_64 / 2.0);
   Width : constant Real := Real (Long_Float'(1.0 / 1_073_741_824.0));
   function Moon_Illumination (Jd_Tt : Real)
      return Illumination_Results.Result
   is
      E : constant Error := F.Check_Jd ("jd_tt", Jd_Tt);
      Solar : S.Position_Results.Result;
      Lunar : M.Position_Results.Result;
      Elongation : F.Real_Results.Result;
      Angle, Fraction : I.Result;
   begin
      if E.Kind /= Ok then return (False, E); end if;
      Solar := S.Sun_Position (Jd_Tt);
      if not Solar.Ok then return (False, Solar.Fault); end if;
      Lunar := M.Moon_Position (Jd_Tt);
      if not Lunar.Ok then return (False, Lunar.Fault); end if;
      Elongation := F.Angular_Separation
        (Solar.Value.Apparent_Longitude, 0.0,
         Lunar.Value.Apparent_Longitude, Lunar.Value.Latitude);
      if not Elongation.Ok then return (False, Elongation.Fault); end if;
      Angle := I.Phase_Angle (Elongation.Value,
        Solar.Value.Distance * Sky.Astronomical_Unit_Km, Lunar.Value.Distance);
      if not Angle.Ok then return (False, Angle.Fault); end if;
      Fraction := I.Illuminated_Fraction (Angle.Value);
      if not Fraction.Ok then return (False, Fraction.Fault); end if;
      return (True, (Elongation.Value, Angle.Value, Fraction.Value));
   end Moon_Illumination;
   function Longitude_Difference (Jd : Real) return F.Real_Results.Result is
      Lunar : constant M.Position_Results.Result := M.Moon_Position (Jd);
      Solar : S.Position_Results.Result;
   begin
      if not Lunar.Ok then return (False, Lunar.Fault); end if;
      Solar := S.Sun_Position (Jd);
      if not Solar.Ok then return (False, Solar.Fault); end if;
      return (True, Math.Wrap_Tau
        (Lunar.Value.Apparent_Longitude - Solar.Value.Apparent_Longitude));
   end Longitude_Difference;
   function Residual (Jd, Target : Real) return F.Real_Results.Result is
      D : constant F.Real_Results.Result := Longitude_Difference (Jd);
      R : Real;
   begin
      if not D.Ok then return D; end if;
      R := Math.Wrap_Tau (D.Value - Target);
      return (True, (if R > Pi then R - Tau else R));
   end Residual;
   --  Shared sign-change bisection for phase searches. Coarse Real types
   --  stop when the bracket has no representable interior Julian day.
   function Bisect
     (Left, Right : Real; Rising : Boolean;
      Value : not null access function (Jd : Real)
        return F.Real_Results.Result)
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
         G := Value (Mid);
         if not G.Ok then return G; end if;
         if (G.Value < 0.0) = Rising then A := Mid;
         else B := Mid; end if;
      end loop;
      return (True, (A + B) / 2.0);
   end Bisect;
   function Next_Moon_Quarter (Jd_Tt : Real) return Quarter_Results.Result is
      E : constant Error := F.Check_Jd ("jd_tt", Jd_Tt);
      Q, Ga, Gb, Root : F.Real_Results.Result;
      K : Positive := 1;
      Target, A, B : Real;
      function Value (Jd : Real) return F.Real_Results.Result is
        (Residual (Jd, Target));
   begin
      if E.Kind /= Ok then return (False, E); end if;
      Q := Longitude_Difference (Jd_Tt);
      if not Q.Ok then return (False, Q.Fault); end if;
      for J in 1 .. 3 loop
         if Q.Value >= Real (J) * Half_Pi then K := K + 1; end if;
      end loop;
      Target := Real (K) * Half_Pi;
      A := Jd_Tt;
      Ga := Value (A);
      if not Ga.Ok then return (False, Ga.Fault); end if;
      for J in 1 .. 10 loop
         B := A + 1.0;
         Gb := Value (B);
         if not Gb.Ok then return (False, Gb.Fault); end if;
         if Ga.Value < 0.0 and then Gb.Value >= 0.0 then
            Root := Bisect (A, B, True, Value'Access);
            if not Root.Ok then return (False, Root.Fault); end if;
            return (True, (Sky.Quarter'Val (K mod 4), Root.Value));
         end if;
         A := B;
         Ga := Gb;
      end loop;
      return (False, No_Convergence_Error
        ("no lunar quarter bracketed in ten days"));
   end Next_Moon_Quarter;

   function Lunar_Shadow_Radii (Jd_Tt : Real) return Shadow_Results.Result is
      E : constant Error := F.Check_Jd ("jd_tt", Jd_Tt);
      Lunar : M.Position_Results.Result;
      Solar : S.Position_Results.Result;
      Parallax, Semidiameter : Real;
   begin
      if E.Kind /= Ok then return (False, E); end if;
      Lunar := M.Moon_Position (Jd_Tt);
      if not Lunar.Ok then return (False, Lunar.Fault); end if;
      Solar := S.Sun_Position (Jd_Tt);
      if not Solar.Ok then return (False, Solar.Fault); end if;
      Parallax := Lunar.Value.Parallax + Math.Elementary.Arcsin
        (6378.14 / (Solar.Value.Distance * Sky.Astronomical_Unit_Km));
      Semidiameter := 959.63 * Pi / (180.0 * 3600.0 * Solar.Value.Distance);
      return (True, (1.02 * (Parallax - Semidiameter),
                     1.02 * (Parallax + Semidiameter)));
   end Lunar_Shadow_Radii;

   type Crossing is record
      Jd : Real;
      Rising : Boolean;
   end record;
   package Crossing_Results is new F.Results (Crossing);

   --  Shared scan and bisection of the apsis and node searches.
   function Lunar_Crossing (Jd_Tt : Real; Apsis : Boolean)
      return Crossing_Results.Result
   is
      E : constant Error := F.Check_Jd ("jd_tt", Jd_Tt);
      Step : constant Real := (if Apsis then 0.25 else 1.0);
      Steps : constant Positive := (if Apsis then 80 else 16);

      function Value (T : Real) return F.Real_Results.Result is
         A, B : M.Position_Results.Result;
      begin
         if not Apsis then
            A := M.Moon_Position (T);
            if not A.Ok then return (False, A.Fault); end if;
            return (True, A.Value.Latitude);
         end if;
         A := M.Moon_Position (T + 1.0 / 128.0);
         if not A.Ok then return (False, A.Fault); end if;
         B := M.Moon_Position (T - 1.0 / 128.0);
         if not B.Ok then return (False, B.Fault); end if;
         return (True, A.Value.Distance - B.Value.Distance);
      end Value;

      A : Real := Jd_Tt;
      B, Mid : Real;
      Ga, Gb, G : F.Real_Results.Result;
      Rising : Boolean;
   begin
      if E.Kind /= Ok then return (False, E); end if;
      Ga := Value (A);
      if not Ga.Ok then return (False, Ga.Fault); end if;
      for J in 1 .. Steps loop
         B := A + Step;
         Gb := Value (B);
         if not Gb.Ok then return (False, Gb.Fault); end if;
         if (Ga.Value < 0.0 and then Gb.Value >= 0.0)
           or else (Ga.Value > 0.0 and then Gb.Value <= 0.0)
         then
            Rising := Ga.Value < 0.0;
            while B - A > Width loop
               Mid := (A + B) / 2.0;
               exit when Mid = A or else Mid = B;
               G := Value (Mid);
               if not G.Ok then return (False, G.Fault); end if;
               if (G.Value < 0.0) = Rising then A := Mid;
               else B := Mid; end if;
            end loop;
            return (True, ((A + B) / 2.0, Rising));
         end if;
         A := B;
         Ga := Gb;
      end loop;
      return (False, No_Convergence_Error
        ("no lunar event bracketed within the scan limit"));
   end Lunar_Crossing;

   function Next_Moon_Apsis (Jd_Tt : Real) return Apsis_Results.Result is
      C : constant Crossing_Results.Result := Lunar_Crossing (Jd_Tt, True);
      L : M.Position_Results.Result;
   begin
      if not C.Ok then return (False, C.Fault); end if;
      L := M.Moon_Position (C.Value.Jd);
      if not L.Ok then return (False, L.Fault); end if;
      return (True, (C.Value.Rising, C.Value.Jd, L.Value.Distance));
   end Next_Moon_Apsis;

   function Next_Moon_Node (Jd_Tt : Real) return Node_Results.Result is
      C : constant Crossing_Results.Result := Lunar_Crossing (Jd_Tt, False);
   begin
      if not C.Ok then return (False, C.Fault); end if;
      return (True, (C.Value.Rising, C.Value.Jd));
   end Next_Moon_Node;

   use type Sky.Quarter;
   Sun_Radius_Km : constant Real := 695_700.0;
   Moon_Radius_Km : constant Real := 1_737.4;
   type Vector is array (1 .. 3) of Real;
   function Dot (A, B : Vector) return Real is
     (A (1) * B (1) + A (2) * B (2) + A (3) * B (3));
   --  Local circumstances, as src/phases.rs; disk angles in radians.
   type Disks is record
      Separation, Sun, Moon, Sun_Altitude : Real;
   end record;
   function Local_Solar_Eclipse
     (Jd_Tt, Delta_T, Latitude, Longitude, Height_M : Real)
      return Local_Results.Result
   is
      E : constant Error := F.First
        ([F.Check_Jd ("jd_tt", Jd_Tt), T.Check_Delta_T (Delta_T),
          F.Check_Latitude ("latitude", Latitude),
          F.Check_Finite ("longitude", Longitude)]);
      Place : constant P.Observer_Results.Result :=
        P.Geocentric_Observer (Latitude, Height_M);
      Fault : Error := (Kind => Ok);
      Failed : exception;
      procedure Fail (Cause : Error) is
      begin
         Fault := Cause;
         raise Failed;
      end Fail;
      function Look (Jd : Real) return Disks is
         use Math.Elementary;
         Lunar : constant M.Position_Results.Result := M.Moon_Position (Jd);
         Solar : constant S.Position_Results.Result := S.Sun_Position (Jd);
         Mean : constant F.Real_Results.Result := F.Mean_Obliquity (Jd);
         Nut : constant F.Nutation_Results.Result := F.Nutation (Jd);
         Ut1 : constant T.Real_Results.Result := T.Ut1_From_Tt (Jd, Delta_T);
         Gast : F.Real_Results.Result;
      begin
         if not Lunar.Ok then Fail (Lunar.Fault); end if;
         if not Solar.Ok then Fail (Solar.Fault); end if;
         if not Mean.Ok then Fail (Mean.Fault); end if;
         if not Nut.Ok then Fail (Nut.Fault); end if;
         if not Ut1.Ok then Fail (Ut1.Fault); end if;
         Gast := F.Greenwich_Apparent_Sidereal_Time (Ut1.Value, Jd);
         if not Gast.Ok then Fail (Gast.Fault); end if;
         declare
            Obliquity : constant Real := Mean.Value + Nut.Value.Obliquity;
            Se : constant Real := Sin (Obliquity);
            Ce : constant Real := Cos (Obliquity);
            Lst : constant Real := Gast.Value + Math.Wrap_Tau (Longitude);
            St : constant Real := Sin (Lst); Ct : constant Real := Cos (Lst);
            Sp : constant Real := Sin (Latitude);
            Cp : constant Real := Cos (Latitude);
            Radius : constant Real := Sky.Earth_Equatorial_Radius_Km;
            Here : constant Vector :=
              [Radius * Place.Value.Rho_Cos * Ct,
               Radius * Place.Value.Rho_Cos * St,
               Radius * Place.Value.Rho_Sin];
            --  Ecliptic place to equatorial vector, seen from the observer.
            function Seen (Lon, Lat, Distance : Real) return Vector is
               X : constant Real := Cos (Lat) * Cos (Lon);
               Y : constant Real := Cos (Lat) * Sin (Lon);
               Z : constant Real := Sin (Lat);
            begin
               return [Distance * X - Here (1),
                       Distance * (Y * Ce - Z * Se) - Here (2),
                       Distance * (Y * Se + Z * Ce) - Here (3)];
            end Seen;
            Sv : constant Vector := Seen (Solar.Value.Apparent_Longitude, 0.0,
              Solar.Value.Distance * Sky.Astronomical_Unit_Km);
            Mv : constant Vector := Seen (Lunar.Value.Apparent_Longitude,
              Lunar.Value.Latitude, Lunar.Value.Distance);
            Cross : constant Vector :=
              [Sv (2) * Mv (3) - Sv (3) * Mv (2),
               Sv (3) * Mv (1) - Sv (1) * Mv (3),
               Sv (1) * Mv (2) - Sv (2) * Mv (1)];
            Sun_Range : constant Real := Sqrt (Dot (Sv, Sv));
         begin
            return
              (Separation =>
              Math.Atan2 (Sqrt (Dot (Cross, Cross)), Dot (Sv, Mv)),
               Sun => Arcsin (Sun_Radius_Km / Sun_Range),
               Moon => Arcsin (Moon_Radius_Km / Sqrt (Dot (Mv, Mv))),
               Sun_Altitude => Arcsin
                 (Dot (Sv, [Cp * Ct, Cp * St, Sp]) / Sun_Range));
         end;
      end Look;

      function Contact_At (Jd : Real) return Local_Contact is
        ((Jd, Look (Jd).Sun_Altitude));

      --  Halve [Inside, Outside] until Width, keeping Test true at Inside.
      generic
         with function Test (Jd : Real) return Boolean;
      function Narrow (Inside, Outside : Real) return Real;
      function Narrow (Inside, Outside : Real) return Real is
         In_Jd : Real := Inside;
         Out_Jd, Mid : Real := Outside;
      begin
         while abs (Out_Jd - In_Jd) > Width loop
            Mid := (In_Jd + Out_Jd) / 2.0;
            exit when Mid = In_Jd or else Mid = Out_Jd;
            if Test (Mid) then In_Jd := Mid; else Out_Jd := Mid; end if;
         end loop;
         return (In_Jd + Out_Jd) / 2.0;
      end Narrow;

      --  The contact between maximum Top and Last.
      function Contact (Top, Last : Real; Inner : Boolean)
         return Local_Contact
      is
         function Gap (Jd : Real) return Real is
            D : constant Disks := Look (Jd);
         begin
            return D.Separation -
              (if Inner then abs (D.Moon - D.Sun) else D.Sun + D.Moon);
         end Gap;
         function Inside (Jd : Real) return Boolean is (Gap (Jd) < 0.0);
         function Find is new Narrow (Inside);
      begin
         if Gap (Last) <= 0.0 then
            Fail (No_Convergence_Error
              ("a contact is outside the search window"));
         end if;
         return Contact_At (Find (Top, Last));
      end Contact;

      --  The time of least separation within Jd_Tt +/- 0.25 day.
      function Maximum return Real is
         function Square (Jd : Real) return Real is
           (Look (Jd).Separation ** 2);
         Step : constant Real := 1.0 / 96.0;
         H : constant Real := 1.0 / 65_536.0;
         Best, Time : Real := Jd_Tt;
         Least, Value : Real := Real'Last;
         function Falling (Jd : Real) return Boolean is
           (Square (Jd + H) < Square (Jd - H));
         function Find is new Narrow (Falling);
      begin
         for I in -24 .. 24 loop
            Time := Jd_Tt + Real (I) * Step;
            Value := Square (Time);
            if Value < Least then
               Best := Time;
               Least := Value;
            end if;
         end loop;
         return Find (Best - Step, Best + Step);
      end Maximum;
   begin
      if E.Kind /= Ok then return (False, E); end if;
      if not Place.Ok then return (False, Place.Fault); end if;
      declare
         Top : constant Real := Maximum;
         D : constant Disks := Look (Top);
         Central : constant Boolean := D.Separation < abs (D.Moon - D.Sun);
         C : Local_Solar_Eclipse_Value (True);
      begin
         if D.Separation >= D.Sun + D.Moon then
            return (True, (Has_Eclipse => False));
         end if;
         C.Kind := (if not Central then Partial
                    elsif D.Moon > D.Sun then Total else Annular);
         C.Maximum := Contact_At (Top);
         C.Magnitude := (D.Sun + D.Moon - D.Separation) / (2.0 * D.Sun);
         C.Moon_Sun_Ratio := D.Moon / D.Sun;
         C.Has_Inner := Central;
         C.First_Contact := Contact (Top, Top - 0.25, False);
         C.Second_Contact :=
           (if Central then Contact (Top, Top - 0.25, True) else C.Maximum);
         C.Third_Contact :=
           (if Central then Contact (Top, Top + 0.25, True) else C.Maximum);
         C.Fourth_Contact := Contact (Top, Top + 0.25, False);
         return (True, C);
      end;
   exception
      when Failed => return (False, Fault);
   end Local_Solar_Eclipse;

   --  Next lunar and solar eclipses, as src/phases.rs.
   function Shadow_Separation (Jd : Real) return F.Real_Results.Result is
      Lunar : constant M.Position_Results.Result := M.Moon_Position (Jd);
      Solar : S.Position_Results.Result;
   begin
      if not Lunar.Ok then return (False, Lunar.Fault); end if;
      Solar := S.Sun_Position (Jd);
      if not Solar.Ok then return (False, Solar.Fault); end if;
      return F.Angular_Separation
        (Lunar.Value.Apparent_Longitude, Lunar.Value.Latitude,
         Math.Wrap_Tau (Solar.Value.Apparent_Longitude + Pi), 0.0);
   end Shadow_Separation;

   --  Bisection of a falling-to-rising slope of Func within Centre +/- 0.25.
   function Minimum
     (Centre : Real; What : String;
      Func : not null access function (Jd : Real)
        return F.Real_Results.Result)
      return F.Real_Results.Result
   is
      function Slope (T : Real) return F.Real_Results.Result is
         Hi : constant F.Real_Results.Result := Func (T + 1.0 / 128.0);
         Lo : F.Real_Results.Result;
      begin
         if not Hi.Ok then return Hi; end if;
         Lo := Func (T - 1.0 / 128.0);
         if not Lo.Ok then return Lo; end if;
         return (True, Hi.Value - Lo.Value);
      end Slope;
      A : Real := Centre - 0.25;
      B : Real := Centre + 0.25;
      Mid : Real;
      Sa : constant F.Real_Results.Result := Slope (A);
      Sb : constant F.Real_Results.Result :=
        (if Sa.Ok then Slope (B) else Sa);
      G : F.Real_Results.Result;
   begin
      if not Sa.Ok then return Sa; end if;
      if not Sb.Ok then return Sb; end if;
      if Sa.Value >= 0.0 or else Sb.Value <= 0.0 then
         return (False, No_Convergence_Error (What));
      end if;
      while B - A > Width loop
         Mid := (A + B) / 2.0;
         exit when Mid = A or else Mid = B;
         G := Slope (Mid);
         if not G.Ok then return G; end if;
         if G.Value < 0.0 then A := Mid; else B := Mid; end if;
      end loop;
      return (True, (A + B) / 2.0);
   end Minimum;

   function Next_Lunar_Eclipse (Jd_Tt : Real)
      return Lunar_Eclipse_Results.Result
   is
      E : constant Error := F.Check_Jd ("jd_tt", Jd_Tt);
      Cursor : Real := Jd_Tt;
   begin
      if E.Kind /= Ok then return (False, E); end if;
      for Round in 1 .. 8 loop
         declare
            Full : Real;
         begin
            loop
               declare
                  Q : constant Quarter_Results.Result :=
                    Next_Moon_Quarter (Cursor);
               begin
                  if not Q.Ok then return (False, Q.Fault); end if;
                  Cursor := Q.Value.Jd_Tt + 1.0E-7;
                  if Q.Value.Phase = Sky.Full then
                     Full := Q.Value.Jd_Tt;
                     exit;
                  end if;
               end;
            end loop;
            declare
               Best : constant F.Real_Results.Result := Minimum
                 (Full, "no shadow minimum bracketed near full Moon",
                  Shadow_Separation'Access);
               Sep : F.Real_Results.Result;
               Radii : Shadow_Results.Result;
               Lunar : M.Position_Results.Result;
               Radius : Real;
               C : Lunar_Eclipse;
            begin
               if not Best.Ok then return (False, Best.Fault); end if;
               Sep := Shadow_Separation (Best.Value);
               if not Sep.Ok then return (False, Sep.Fault); end if;
               Radii := Lunar_Shadow_Radii (Best.Value);
               if not Radii.Ok then return (False, Radii.Fault); end if;
               Lunar := M.Moon_Position (Best.Value);
               if not Lunar.Ok then return (False, Lunar.Fault); end if;
               Radius := Math.Elementary.Arcsin
                 (1737.4 / Lunar.Value.Distance);
               C.Jd_Tt := Best.Value;
               C.Separation := Sep.Value;
               C.Kind :=
                 (if Sep.Value <= Radii.Value.Umbra - Radius then Total
                  elsif Sep.Value < Radii.Value.Umbra + Radius then Partial
                  else Penumbral);
               C.Umbral_Magnitude :=
                 (Radii.Value.Umbra + Radius - Sep.Value) / (2.0 * Radius);
               C.Penumbral_Magnitude :=
                 (Radii.Value.Penumbra + Radius - Sep.Value) / (2.0 * Radius);
               if C.Jd_Tt > Jd_Tt and then C.Penumbral_Magnitude > 0.0 then
                  return (True, C);
               end if;
            end;
         end;
      end loop;
      return (False, No_Convergence_Error
        ("no lunar eclipse among eight full Moons"));
   end Next_Lunar_Eclipse;

   type Axis is record
      Perp, Length, Behind : Real;
   end record;
   package Axis_Results is new F.Results (Axis);

   function Axis_Geometry (Jd : Real) return Axis_Results.Result is
      use Math.Elementary;
      Lunar : constant M.Position_Results.Result := M.Moon_Position (Jd);
      Solar : S.Position_Results.Result;
   begin
      if not Lunar.Ok then return (False, Lunar.Fault); end if;
      Solar := S.Sun_Position (Jd);
      if not Solar.Ok then return (False, Solar.Fault); end if;
      declare
         Rs : constant Real :=
           Solar.Value.Distance * Sky.Astronomical_Unit_Km;
         Sl : constant Real := Sin (Solar.Value.Apparent_Longitude);
         Scl : constant Real := Cos (Solar.Value.Apparent_Longitude);
         Ml : constant Real := Sin (Lunar.Value.Apparent_Longitude);
         Mcl : constant Real := Cos (Lunar.Value.Apparent_Longitude);
         Lat_S : constant Real := Sin (Lunar.Value.Latitude);
         Lat_C : constant Real := Cos (Lunar.Value.Latitude);
         Sv : constant Vector := [Rs * Scl, Rs * Sl, 0.0];
         Mv : constant Vector :=
           [Lunar.Value.Distance * Lat_C * Mcl,
            Lunar.Value.Distance * Lat_C * Ml,
            Lunar.Value.Distance * Lat_S];
         W : constant Vector :=
           [Mv (1) - Sv (1), Mv (2) - Sv (2), Mv (3) - Sv (3)];
         Len : constant Real := Sqrt (Dot (W, W));
         D : constant Vector := [W (1) / Len, W (2) / Len, W (3) / Len];
         Along : constant Real := Dot (Mv, D);
         P : constant Vector :=
           [Mv (1) - Along * D (1), Mv (2) - Along * D (2),
            Mv (3) - Along * D (3)];
      begin
         return (True, (Sqrt (Dot (P, P)), Len, -Along));
      end;
   end Axis_Geometry;

   function Axis_Distance (Jd : Real) return F.Real_Results.Result is
      G : constant Axis_Results.Result := Axis_Geometry (Jd);
   begin
      if not G.Ok then return (False, G.Fault); end if;
      return (True, G.Value.Perp / Sky.Earth_Equatorial_Radius_Km);
   end Axis_Distance;

   function Next_Solar_Eclipse (Jd_Tt : Real)
      return Solar_Eclipse_Results.Result
   is
      use Math.Elementary;
      E : constant Error := F.Check_Jd ("jd_tt", Jd_Tt);
      Cursor : Real := Jd_Tt;
      Earth : constant Real := Sky.Earth_Equatorial_Radius_Km;
   begin
      if E.Kind /= Ok then return (False, E); end if;
      for Round in 1 .. 8 loop
         declare
            New_Day : Real;
         begin
            loop
               declare
                  Q : constant Quarter_Results.Result :=
                    Next_Moon_Quarter (Cursor);
               begin
                  if not Q.Ok then return (False, Q.Fault); end if;
                  Cursor := Q.Value.Jd_Tt + 1.0E-7;
                  if Q.Value.Phase = Sky.New_Moon then
                     New_Day := Q.Value.Jd_Tt;
                     exit;
                  end if;
               end;
            end loop;
            declare
               Best : constant F.Real_Results.Result := Minimum
                 (New_Day, "no axis minimum bracketed near new Moon",
                  Axis_Distance'Access);
               G : Axis_Results.Result;
               C : Solar_Eclipse;
               Radius, Distance : Real;
            begin
               if not Best.Ok then return (False, Best.Fault); end if;
               G := Axis_Geometry (Best.Value);
               if not G.Ok then return (False, G.Fault); end if;
               Distance := G.Value.Perp / Earth;
               Radius := Moon_Radius_Km + G.Value.Behind
                 * (Sun_Radius_Km + Moon_Radius_Km) / G.Value.Length;
               C.Jd_Tt := Best.Value;
               C.Axis_Distance := Distance;
               if Distance >= 1.0 or else G.Value.Perp >= Earth then
                  C.Kind := Partial;
               else
                  declare
                     Near : constant Real := G.Value.Behind
                       - Sqrt (Earth * Earth - G.Value.Perp * G.Value.Perp);
                  begin
                     C.Kind :=
                       (if Moon_Radius_Km * (Near + G.Value.Length)
                          > Sun_Radius_Km * Near then Total else Annular);
                  end;
               end if;
               if C.Jd_Tt > Jd_Tt and then G.Value.Perp < Earth + Radius then
                  return (True, C);
               end if;
            end;
         end;
      end loop;
      return (False, No_Convergence_Error
        ("no solar eclipse among eight new Moons"));
   end Next_Solar_Eclipse;

   --  Numeric-gradient overload (see the spec).
   package U renames F.U;
   U_Jd_Lo   : constant Real := Sky.J2000 - Sky.Jd_Span;
   U_Jd_Hi   : constant Real := Sky.J2000 + Sky.Jd_Span;

   function U_Name (S : String) return U.Text is (U.Name_Of (S));


   function Raise_Fault (E : Error) return U.Gradient_Array is
   begin
      raise U.Binding_Error with Error_Text (E);
      return [0.0];
   end Raise_Fault;

   function Moon_Illumination
     (Jd_Tt : Measured; Corr : Matrix := F.U.No_Corr)
      return Illumination_Propagated
   is
      Pl : constant Illumination_Results.Result :=
        Moon_Illumination (Jd_Tt.Value);

      function Ev (X : U.Gradient_Array) return U.Gradient_Array is
         R : constant Illumination_Results.Result :=
           Moon_Illumination (X (X'First));
      begin
         if not R.Ok then
            return Raise_Fault (R.Fault);
         end if;
         return [R.Value.Elongation, R.Value.Phase_Angle,
                 R.Value.Illuminated_Fraction];
      end Ev;

      function One (Index : Positive; Raw : Real) return Propagated is
        (U.Num_Propagate
           (Ev'Access, Index, Raw, [Jd_Tt.Value], [Jd_Tt.Std_Dev], [0.01],
            0.0, [U_Jd_Lo], [U_Jd_Hi], [U_Name ("jd_tt")], Corr));
   begin
      if not Pl.Ok then
         raise U.Binding_Error with Error_Text (Pl.Fault);
      end if;
      if not U.Is_Valid_Std (Jd_Tt.Std_Dev) then
         raise U.Binding_Error with
           "std_dev of jd_tt must be finite and at least 0";
      end if;
      return
        (Elongation           => One (1, Pl.Value.Elongation),
         Phase_Angle          => One (2, Pl.Value.Phase_Angle),
         Illuminated_Fraction => One (3, Pl.Value.Illuminated_Fraction));
   end Moon_Illumination;

   function Next_Moon_Quarter
     (Jd_Tt : Measured; Corr : Matrix := F.U.No_Corr)
      return Quarter_Propagated
   is
      Pl : constant Quarter_Results.Result := Next_Moon_Quarter (Jd_Tt.Value);

      function Moved (D : Real) return Boolean is
         R : constant Quarter_Results.Result :=
           Next_Moon_Quarter (Jd_Tt.Value + D);
      begin
         return R.Ok and then abs (R.Value.Jd_Tt - Pl.Value.Jd_Tt) > 1.0E-3;
      end Moved;
   begin
      if not Pl.Ok then
         raise U.Binding_Error with Error_Text (Pl.Fault);
      end if;
      if not U.Is_Valid_Std (Jd_Tt.Std_Dev) then
         raise U.Binding_Error with
           "std_dev of jd_tt must be finite and at least 0";
      end if;
      if Jd_Tt.Std_Dev > 0.0
        and then (Moved (-2.0 * Jd_Tt.Std_Dev)
                  or else Moved (2.0 * Jd_Tt.Std_Dev))
      then
         raise U.Binding_Error with
           "unavailable: the selected event changes within 2 standard"
           & " deviations of the start day";
      end if;
      return
        (Quarter => Pl.Value.Phase,
         Jd_Tt   => U.Build
           (Pl.Value.Jd_Tt, [0.0], [Jd_Tt.Value], [Jd_Tt.Std_Dev],
            [U_Jd_Lo], [U_Jd_Hi], [U_Name ("jd_tt")], Corr));
   end Next_Moon_Quarter;

   function Lunar_Shadow_Radii
     (Jd_Tt : Measured; Corr : Matrix := F.U.No_Corr)
      return Shadow_Propagated
   is
      Pl : constant Shadow_Results.Result := Lunar_Shadow_Radii (Jd_Tt.Value);

      function Ev (X : U.Gradient_Array) return U.Gradient_Array is
         R : constant Shadow_Results.Result :=
           Lunar_Shadow_Radii (X (X'First));
      begin
         if not R.Ok then
            return Raise_Fault (R.Fault);
         end if;
         return [R.Value.Umbra, R.Value.Penumbra];
      end Ev;

      function One (Index : Positive; Raw : Real) return Propagated is
        (U.Num_Propagate
           (Ev'Access, Index, Raw, [Jd_Tt.Value], [Jd_Tt.Std_Dev], [0.01],
            0.0, [U_Jd_Lo], [U_Jd_Hi], [U_Name ("jd_tt")], Corr));
   begin
      if not Pl.Ok then
         raise U.Binding_Error with Error_Text (Pl.Fault);
      end if;
      if not U.Is_Valid_Std (Jd_Tt.Std_Dev) then
         raise U.Binding_Error with
           "std_dev of jd_tt must be finite and at least 0";
      end if;
      return (Umbra    => One (1, Pl.Value.Umbra),
              Penumbra => One (2, Pl.Value.Penumbra));
   end Lunar_Shadow_Radii;

   --  The start day only selects the event: the outputs have gradient 0.
   --  Unavailable when the selected event moves within 2 std_dev.
   procedure Check_Start
     (Jd_Tt : Measured; Moved : not null access function (D : Real)
                                  return Boolean) is
   begin
      if not U.Is_Valid_Std (Jd_Tt.Std_Dev) then
         raise U.Binding_Error with
           "std_dev of jd_tt must be finite and at least 0";
      end if;
      if Jd_Tt.Std_Dev > 0.0
        and then (Moved (-2.0 * Jd_Tt.Std_Dev)
                  or else Moved (2.0 * Jd_Tt.Std_Dev))
      then
         raise U.Binding_Error with
           "unavailable: the selected event changes within 2 standard"
           & " deviations of the start day";
      end if;
   end Check_Start;

   function Next_Moon_Apsis
     (Jd_Tt : Measured; Corr : Matrix := F.U.No_Corr)
      return Apsis_Propagated
   is
      Pl : constant Apsis_Results.Result := Next_Moon_Apsis (Jd_Tt.Value);

      function Moved (D : Real) return Boolean is
         R : constant Apsis_Results.Result :=
           Next_Moon_Apsis (Jd_Tt.Value + D);
      begin
         return R.Ok and then abs (R.Value.Jd_Tt - Pl.Value.Jd_Tt) > 1.0E-3;
      end Moved;

      function One (Raw : Real) return Propagated is
        (U.Build (Raw, [0.0], [Jd_Tt.Value], [Jd_Tt.Std_Dev],
                  [U_Jd_Lo], [U_Jd_Hi], [U_Name ("jd_tt")], Corr));
   begin
      if not Pl.Ok then
         raise U.Binding_Error with Error_Text (Pl.Fault);
      end if;
      Check_Start (Jd_Tt, Moved'Access);
      return (Perigee  => Pl.Value.Perigee,
              Jd_Tt    => One (Pl.Value.Jd_Tt),
              Distance => One (Pl.Value.Distance));
   end Next_Moon_Apsis;

   function Next_Moon_Node
     (Jd_Tt : Measured; Corr : Matrix := F.U.No_Corr)
      return Node_Propagated
   is
      Pl : constant Node_Results.Result := Next_Moon_Node (Jd_Tt.Value);

      function Moved (D : Real) return Boolean is
         R : constant Node_Results.Result :=
           Next_Moon_Node (Jd_Tt.Value + D);
      begin
         return R.Ok and then abs (R.Value.Jd_Tt - Pl.Value.Jd_Tt) > 1.0E-3;
      end Moved;
   begin
      if not Pl.Ok then
         raise U.Binding_Error with Error_Text (Pl.Fault);
      end if;
      Check_Start (Jd_Tt, Moved'Access);
      return (Ascending => Pl.Value.Ascending,
              Jd_Tt     => U.Build
                (Pl.Value.Jd_Tt, [0.0], [Jd_Tt.Value], [Jd_Tt.Std_Dev],
                 [U_Jd_Lo], [U_Jd_Hi], [U_Name ("jd_tt")], Corr));
   end Next_Moon_Node;

   function Next_Lunar_Eclipse
     (Jd_Tt : Measured; Corr : Matrix := F.U.No_Corr)
      return Lunar_Eclipse_Propagated
   is
      Pl : constant Lunar_Eclipse_Results.Result :=
        Next_Lunar_Eclipse (Jd_Tt.Value);

      function Moved (D : Real) return Boolean is
         R : constant Lunar_Eclipse_Results.Result :=
           Next_Lunar_Eclipse (Jd_Tt.Value + D);
      begin
         return R.Ok and then abs (R.Value.Jd_Tt - Pl.Value.Jd_Tt) > 1.0E-3;
      end Moved;

      function One (Raw : Real) return Propagated is
        (U.Build (Raw, [0.0], [Jd_Tt.Value], [Jd_Tt.Std_Dev],
                  [U_Jd_Lo], [U_Jd_Hi], [U_Name ("jd_tt")], Corr));
   begin
      if not Pl.Ok then
         raise U.Binding_Error with Error_Text (Pl.Fault);
      end if;
      Check_Start (Jd_Tt, Moved'Access);
      return (Kind => Pl.Value.Kind,
              Jd_Tt => One (Pl.Value.Jd_Tt),
              Separation => One (Pl.Value.Separation),
              Umbral_Magnitude => One (Pl.Value.Umbral_Magnitude),
              Penumbral_Magnitude => One (Pl.Value.Penumbral_Magnitude));
   end Next_Lunar_Eclipse;

   function Next_Solar_Eclipse
     (Jd_Tt : Measured; Corr : Matrix := F.U.No_Corr)
      return Solar_Eclipse_Propagated
   is
      Pl : constant Solar_Eclipse_Results.Result :=
        Next_Solar_Eclipse (Jd_Tt.Value);

      function Moved (D : Real) return Boolean is
         R : constant Solar_Eclipse_Results.Result :=
           Next_Solar_Eclipse (Jd_Tt.Value + D);
      begin
         return R.Ok and then abs (R.Value.Jd_Tt - Pl.Value.Jd_Tt) > 1.0E-3;
      end Moved;

      function One (Raw : Real) return Propagated is
        (U.Build (Raw, [0.0], [Jd_Tt.Value], [Jd_Tt.Std_Dev],
                  [U_Jd_Lo], [U_Jd_Hi], [U_Name ("jd_tt")], Corr));
   begin
      if not Pl.Ok then
         raise U.Binding_Error with Error_Text (Pl.Fault);
      end if;
      Check_Start (Jd_Tt, Moved'Access);
      return (Kind => Pl.Value.Kind,
              Jd_Tt => One (Pl.Value.Jd_Tt),
              Axis_Distance => One (Pl.Value.Axis_Distance));
   end Next_Solar_Eclipse;
end Ricemath_Sky.Phases;
