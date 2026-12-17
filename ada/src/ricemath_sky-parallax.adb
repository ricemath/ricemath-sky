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

end Ricemath_Sky.Parallax;
