--  Parallax: the observer on the Earth ellipsoid and the topocentric right
--  ascension and declination of a near body. Angles are in radians. Same
--  checks and same order as src/parallax.rs.
with Ricemath_Sky.Types;
generic
   type Real is digits <>;
   with package Sky is new Ricemath_Sky.Types (Real);
package Ricemath_Sky.Parallax
  with SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   --  A value or an error.
   generic
      type T is private;
   package Results is
      type Result (Ok : Boolean := False) is record
         case Ok is
            when True =>
               Value : T;

            when False =>
               Fault : Error;
         end case;
      end record;
   end Results;

   package Observer_Results is new Results (Sky.Observer_Position);
   package Equatorial_Results is new Results (Sky.Equatorial);

   --  rho sin (phi') and rho cos (phi') in Earth equatorial radii, from
   --  u = atan2 ((1 - f) sin phi, cos phi) and the height h = height_m /
   --  (a * 1000). Inputs: latitude in radians, height_m in metres. Errors:
   --  latitude (finite, in [-pi/2, pi/2]), height_m (finite, in
   --  [-10000, 100000]).
   function Geocentric_Observer
     (Latitude, Height_M : Real) return Observer_Results.Result;

   --  Topocentric right ascension in [0, 2 pi) and declination, radians:
   --  the observer vector is subtracted from the body vector in the
   --  hour-angle frame. Inputs: ra, dec, local sidereal time in radians,
   --  distance_km in km, latitude in radians, height_m in metres. Errors in
   --  argument order: right_ascension, declination, distance_km (finite, at
   --  least 10000), latitude, height_m, local_sidereal_time.
   function Topocentric_Equatorial
     (Right_Ascension, Declination, Distance_Km, Latitude, Height_M,
      Local_Sidereal_Time : Real) return Equatorial_Results.Result;

end Ricemath_Sky.Parallax;
