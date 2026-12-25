with Ada.Strings.Fixed;
with Ricemath_Sky.Math;
package body Ricemath_Sky.Parallax
  with SPARK_Mode => Off  --  float order of operations
is

   package M is new Ricemath_Sky.Math (Real);

   function C (X : Long_Float) return Real is (Real (X));

   Half_Pi       : constant Real := C (Sky.Pi_64 / 2.0);
   Height_Min    : constant Real := C (-10_000.0);
   Height_Max    : constant Real := C (100_000.0);
   Distance_Min  : constant Real := C (10_000.0);
   Metres_Per_Km : constant Real := C (1_000.0);

   function Is_Finite (X : Real) return Boolean is
     (X = X and then abs X <= Real'Last);

   function Latitude_Error (Name : String; V : Real) return Error is
     (if Is_Finite (V) and then V >= -Half_Pi and then V <= Half_Pi
      then (Kind => Ok)
      else Invalid (Name, "must be finite and in [-pi/2, pi/2]"));

   function Finite_Error (Name : String; V : Real) return Error is
     (if Is_Finite (V) then (Kind => Ok)
      else Invalid (Name, "must be finite"));

   function Height_Error (V : Real) return Error is
     (if Is_Finite (V) and then V >= Height_Min and then V <= Height_Max
      then (Kind => Ok)
      else Invalid
        ("height_m", "must be finite and in [-10000, 100000] metres"));

   function Distance_Error (V : Real) return Error is
     (if Is_Finite (V) and then V >= Distance_Min then (Kind => Ok)
      else Invalid ("distance_km", "must be finite and at least 10000 km"));

   function Observer_Position
     (Latitude, Height_M : Real) return Sky.Observer_Position
   is
      Sin_Lat     : constant Real := M.Elementary.Sin (Latitude);
      Cos_Lat     : constant Real := M.Elementary.Cos (Latitude);
      One_Minus_F : constant Real := 1.0 - Sky.Earth_Flattening;
      U           : constant Real := M.Atan2 (One_Minus_F * Sin_Lat, Cos_Lat);
      H           : constant Real :=
        Height_M / (Sky.Earth_Equatorial_Radius_Km * Metres_Per_Km);
   begin
      return (Rho_Sin => One_Minus_F * M.Elementary.Sin (U) + H * Sin_Lat,
              Rho_Cos => M.Elementary.Cos (U) + H * Cos_Lat);
   end Observer_Position;

   function Geocentric_Observer
     (Latitude, Height_M : Real) return Observer_Results.Result
   is
      E1 : constant Error := Latitude_Error ("latitude", Latitude);
      E2 : constant Error := Height_Error (Height_M);
   begin
      if E1.Kind /= Ok then
         return (Ok => False, Fault => E1);
      elsif E2.Kind /= Ok then
         return (Ok => False, Fault => E2);
      end if;
      return (Ok => True, Value => Observer_Position (Latitude, Height_M));
   end Geocentric_Observer;

   function Topocentric_Equatorial
     (Right_Ascension, Declination, Distance_Km, Latitude, Height_M,
      Local_Sidereal_Time : Real) return Equatorial_Results.Result
   is
      Es : constant array (1 .. 6) of Error :=
        [Finite_Error ("right_ascension", Right_Ascension),
         Latitude_Error ("declination", Declination),
         Distance_Error (Distance_Km),
         Latitude_Error ("latitude", Latitude),
         Height_Error (Height_M),
         Finite_Error ("local_sidereal_time", Local_Sidereal_Time)];
   begin
      for E of Es loop
         if E.Kind /= Ok then
            return (Ok => False, Fault => E);
         end if;
      end loop;
      declare
         Observer : constant Sky.Observer_Position :=
           Observer_Position (Latitude, Height_M);
         Sin_Dec  : constant Real := M.Elementary.Sin (Declination);
         Cos_Dec  : constant Real := M.Elementary.Cos (Declination);
         Hour     : constant Real := Local_Sidereal_Time - Right_Ascension;
         Sin_H    : constant Real := M.Elementary.Sin (Hour);
         Cos_H    : constant Real := M.Elementary.Cos (Hour);
         Scale    : constant Real :=
           Sky.Earth_Equatorial_Radius_Km / Distance_Km;
         X : constant Real := Cos_Dec * Cos_H - Observer.Rho_Cos * Scale;
         Y : constant Real := Cos_Dec * Sin_H;
         Z : constant Real := Sin_Dec - Observer.Rho_Sin * Scale;
      begin
         return
           (Ok    => True,
            Value =>
              (Right_Ascension =>
                 M.Wrap_Tau (Local_Sidereal_Time - M.Atan2 (Y, X)),
               Declination     => M.Atan2 (Z, M.Hypot (X, Y))));
      end;
   end Topocentric_Equatorial;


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

   function Geocentric_Observer
     (Latitude, Height_M : Measured; Corr : Matrix := F.U.No_Corr)
      return F.Pair
   is
      P : constant Observer_Results.Result :=
        Geocentric_Observer (Latitude.Value, Height_M.Value);

      function Ev (X : U.Gradient_Array) return U.Gradient_Array is
         R : constant Observer_Results.Result :=
           Geocentric_Observer (X (X'First), X (X'First + 1));
      begin
         if not R.Ok then
            return Raise_Fault (R.Fault);
         end if;
         return [R.Value.Rho_Sin, R.Value.Rho_Cos];
      end Ev;

      X  : constant U.Gradient_Array (1 .. 2) :=
        [Latitude.Value, Height_M.Value];
      Sd : constant U.Gradient_Array (1 .. 2) :=
        [Latitude.Std_Dev, Height_M.Std_Dev];
      St : constant U.Gradient_Array (1 .. 2) := [1.0E-4, 10.0];
      Lo : constant U.Gradient_Array (1 .. 2) :=
        [-U_Half_Pi, -Real (10_000.0)];
      Hi : constant U.Gradient_Array (1 .. 2) :=
        [U_Half_Pi, Real (100_000.0)];
      Nm : constant U.Name_Array (1 .. 2) :=
        [U_Name ("latitude"), U_Name ("height_m")];
   begin
      if not P.Ok then
         raise U.Binding_Error with Error_Text (P.Fault);
      end if;
      Check_Std (Sd, Nm);
      declare
         A : constant Propagated :=
           U.Num_Propagate
             (Ev'Access, 1, P.Value.Rho_Sin, X, Sd, St, 0.0, Lo, Hi, Nm,
              Corr);
         B : constant Propagated :=
           U.Num_Propagate
             (Ev'Access, 2, P.Value.Rho_Cos, X, Sd, St, 0.0, Lo, Hi, Nm,
              Corr);
      begin
         return (N => 2, A => A, B => B);
      end;
   end Geocentric_Observer;

   function Topocentric_Equatorial
     (Right_Ascension, Declination, Distance_Km, Latitude, Height_M,
      Local_Sidereal_Time : Measured; Corr : Matrix := F.U.No_Corr)
      return F.Pair
   is
      P : constant Equatorial_Results.Result :=
        Topocentric_Equatorial
          (Right_Ascension.Value, Declination.Value, Distance_Km.Value,
           Latitude.Value, Height_M.Value, Local_Sidereal_Time.Value);

      function Ev (X : U.Gradient_Array) return U.Gradient_Array is
         R : constant Equatorial_Results.Result :=
           Topocentric_Equatorial
             (X (X'First), X (X'First + 1), X (X'First + 2),
              X (X'First + 3), X (X'First + 4), X (X'First + 5));
      begin
         if not R.Ok then
            return Raise_Fault (R.Fault);
         end if;
         return [R.Value.Right_Ascension, R.Value.Declination];
      end Ev;

      X  : constant U.Gradient_Array (1 .. 6) :=
        [Right_Ascension.Value, Declination.Value, Distance_Km.Value,
         Latitude.Value, Height_M.Value, Local_Sidereal_Time.Value];
      Sd : constant U.Gradient_Array (1 .. 6) :=
        [Right_Ascension.Std_Dev, Declination.Std_Dev, Distance_Km.Std_Dev,
         Latitude.Std_Dev, Height_M.Std_Dev, Local_Sidereal_Time.Std_Dev];
      St : constant U.Gradient_Array (1 .. 6) :=
        [1.0E-4, 1.0E-4, 100.0, 1.0E-4, 10.0, 1.0E-4];
      Lo : constant U.Gradient_Array (1 .. 6) :=
        [-U_Inf, -U_Half_Pi, Real (10_000.0), -U_Half_Pi,
         -Real (10_000.0), -U_Inf];
      Hi : constant U.Gradient_Array (1 .. 6) :=
        [U_Inf, U_Half_Pi, U_Inf, U_Half_Pi, Real (100_000.0), U_Inf];
      Nm : constant U.Name_Array (1 .. 6) :=
        [U_Name ("right_ascension"), U_Name ("declination"),
         U_Name ("distance_km"), U_Name ("latitude"), U_Name ("height_m"),
         U_Name ("local_sidereal_time")];
   begin
      if not P.Ok then
         raise U.Binding_Error with Error_Text (P.Fault);
      end if;
      Check_Std (Sd, Nm);
      declare
         A : constant Propagated :=
           U.Num_Propagate
             (Ev'Access, 1, P.Value.Right_Ascension, X, Sd, St, U_Tau, Lo,
              Hi, Nm, Corr);
         B : constant Propagated :=
           U.Num_Propagate
             (Ev'Access, 2, P.Value.Declination, X, Sd, St, 0.0, Lo, Hi, Nm,
              Corr);
      begin
         return (N => 6, A => A, B => B);
      end;
   end Topocentric_Equatorial;
end Ricemath_Sky.Parallax;
