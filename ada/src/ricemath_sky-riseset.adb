with Ricemath_Sky.Frames;
with Ricemath_Sky.Math;
package body Ricemath_Sky.Riseset
  with SPARK_Mode => Off  --  float order of operations
is

   package M is new Ricemath_Sky.Math (Real);
   package F is new Ricemath_Sky.Frames (Real, Sky);

   --  A constant that Rust builds from an f64.
   function C (X : Long_Float) return Real is (Real (X));

   Pi            : constant Real := C (Sky.Pi_64);
   Tau           : constant Real := C (2.0 * Sky.Pi_64);
   Half_Pi       : constant Real := C (Sky.Pi_64 / 2.0);
   Max_Bracket   : constant Real := C (1.0 / 1_073_741_824.0);
   Delta_T_Limit : constant Real := C (1.0E6);

   type Place_Value is record
      Gap        : Real;
      Hour_Angle : Real;
   end record;

   package Place_Results is new Results (Place_Value);
   package Real_Results is new Results (Real);

   function Is_Finite (X : Real) return Boolean is
     (X = X and then abs X <= Real'Last);

   --  An angle in radians reduced to (-pi, pi].
   function Wrap_Pi (Angle : Real) return Real is
      Reduced : constant Real := M.Wrap_Tau (Angle);
   begin
      return (if Reduced > Pi then Reduced - Tau else Reduced);
   end Wrap_Pi;

   function Check_Inputs
     (Jd, Delta_T, Latitude, Longitude : Real) return Error is
   begin
      if not (Is_Finite (Jd) and then abs (Jd - Sky.J2000) <= Sky.Jd_Span)
      then
         return Invalid
           ("jd_ut1_start",
            "must be finite and within 365250 days of J2000.0");
      elsif not (Is_Finite (Delta_T) and then abs Delta_T <= Delta_T_Limit)
      then
         return Invalid
           ("delta_t", "must be finite and at most 1e6 seconds in magnitude");
      elsif not (Is_Finite (Latitude) and then Latitude >= -Half_Pi
                 and then Latitude <= Half_Pi)
      then
         return Invalid ("latitude", "must be finite and in [-pi/2, pi/2]");
      elsif not (Is_Finite (Longitude) and then abs Longitude <= Tau) then
         return Invalid
           ("longitude", "must be finite and at most 2 pi in magnitude");
      end if;
      return (Kind => Ok);
   end Check_Inputs;

   --  Altitude minus the standard altitude, and the hour angle in
   --  (-pi, pi], at one UT1 time: H = longitude + gast - right ascension.
   function Place
     (T_Ut1, Delta_T, Latitude, Longitude : Real;
      Body_At : not null access function (Jd_Tt : Real)
        return Body_Results.Result)
      return Place_Results.Result
   is
      Jd_Tt : constant Real := T_Ut1 + Delta_T / Sky.Seconds_Per_Day;
      B     : constant Body_Results.Result := Body_At (Jd_Tt);
   begin
      if not B.Ok then
         return (Ok => False, Fault => B.Fault);
      end if;
      declare
         S : constant Sky.Body_State := B.Value;
      begin
         if not (Is_Finite (S.Right_Ascension)
                 and then Is_Finite (S.Declination)
                 and then Is_Finite (S.Standard_Altitude)
                 and then abs S.Declination <= Half_Pi)
         then
            return
              (Ok    => False,
               Fault => No_Value_Error
                 ("the body state must be finite and the declination at "
                  & "most pi/2 in magnitude"));
         end if;
         declare
            G : constant F.Real_Results.Result :=
              F.Greenwich_Apparent_Sidereal_Time (T_Ut1, Jd_Tt);
         begin
            if not G.Ok then
               return (Ok => False, Fault => G.Fault);
            end if;
            declare
               H : constant Real :=
                 Wrap_Pi (Longitude + G.Value - S.Right_Ascension);
               Z : constant F.Horizontal_Results.Result :=
                 F.Equatorial_To_Horizontal (H, S.Declination, Latitude);
            begin
               if not Z.Ok then
                  return (Ok => False, Fault => Z.Fault);
               end if;
               return
                 (Ok    => True,
                  Value => (Gap        => Z.Value.Altitude
                                           - S.Standard_Altitude,
                            Hour_Angle => H));
            end;
         end;
      end;
   end Place;

   --  The middle of a sign-change bracket. Rising keeps a negative value on
   --  the left (rise and transit); a set keeps a non-negative value there.
   --  Use_Gap picks the altitude gap, else the hour angle.
   function Bisect
     (A0, B0 : Real; Rising, Use_Gap : Boolean;
      Delta_T, Latitude, Longitude : Real;
      Body_At : not null access function (Jd_Tt : Real)
        return Body_Results.Result)
      return Real_Results.Result
   is
      A : Real := A0;
      B : Real := B0;
   begin
      while B - A > Max_Bracket loop
         declare
            Mid : constant Real := (A + B) / 2.0;
            P   : constant Place_Results.Result :=
              Place (Mid, Delta_T, Latitude, Longitude, Body_At);
         begin
            --  A coarse Real can have no representable interior day.
            exit when Mid = A or else Mid = B;
            if not P.Ok then
               return (Ok => False, Fault => P.Fault);
            end if;
            if ((if Use_Gap then P.Value.Gap else P.Value.Hour_Angle) < 0.0)
              = Rising
            then
               A := Mid;
            else
               B := Mid;
            end if;
         end;
      end loop;
      return (Ok => True, Value => (A + B) / 2.0);
   end Bisect;

   function Rise_Transit_Set
     (Jd_Ut1_Start, Delta_T, Latitude, Longitude : Real;
      Body_At : not null access function (Jd_Tt : Real)
        return Body_Results.Result)
      return Events_Results.Result
   is
      E  : constant Error :=
        Check_Inputs (Jd_Ut1_Start, Delta_T, Latitude, Longitude);
      P0 : Place_Results.Result;
      P1 : Place_Results.Result;
      T0 : Real := Jd_Ut1_Start;
      T1 : Real;
      Events : Sky.Day_Events;

      --  Find one event in the bracket [T0, T1]; false on an error.
      procedure Find
        (Slot : in out Sky.Optional_Time; Rising, Use_Gap : Boolean;
         Failed : in out Error)
      is
         R : constant Real_Results.Result :=
           Bisect (T0, T1, Rising, Use_Gap, Delta_T, Latitude, Longitude,
                   Body_At);
      begin
         if R.Ok then
            Slot := (Present => True, Jd => R.Value);
         else
            Failed := R.Fault;
         end if;
      end Find;

      Failed : Error := (Kind => Ok);
   begin
      if E.Kind /= Ok then
         return (Ok => False, Fault => E);
      end if;
      P0 := Place (T0, Delta_T, Latitude, Longitude, Body_At);
      if not P0.Ok then
         return (Ok => False, Fault => P0.Fault);
      end if;
      for I in 1 .. 24 loop
         T1 := Jd_Ut1_Start + Real (I) / 24.0;
         P1 := Place (T1, Delta_T, Latitude, Longitude, Body_At);
         if not P1.Ok then
            return (Ok => False, Fault => P1.Fault);
         end if;
         if not Events.Rise.Present and then P0.Value.Gap < 0.0
           and then P1.Value.Gap >= 0.0
         then
            Find (Events.Rise, True, True, Failed);
         end if;
         if Failed.Kind = Ok and then not Events.The_Set.Present
           and then P0.Value.Gap >= 0.0 and then P1.Value.Gap < 0.0
         then
            Find (Events.The_Set, False, True, Failed);
         end if;
         if Failed.Kind = Ok and then not Events.Transit.Present
           and then P0.Value.Hour_Angle < 0.0
           and then P1.Value.Hour_Angle >= 0.0
           and then (P1.Value.Hour_Angle - P0.Value.Hour_Angle) < Pi
         then
            Find (Events.Transit, True, False, Failed);
         end if;
         if Failed.Kind /= Ok then
            return (Ok => False, Fault => Failed);
         end if;
         T0 := T1;
         P0 := P1;
      end loop;
      return (Ok => True, Value => Events);
   end Rise_Transit_Set;

end Ricemath_Sky.Riseset;
