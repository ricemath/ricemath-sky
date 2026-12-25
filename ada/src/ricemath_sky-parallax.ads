--  Parallax: the observer on the Earth ellipsoid and the topocentric right
--  ascension and declination of a near body. Angles are in radians. Same
--  checks and same order as src/parallax.rs.
with Ricemath_Sky.Types;
with Ricemath_Sky.Frames;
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


   --  Numbers with an uncertainty (a Measured for each real input in the
   --  order of the plain call, an optional correlation matrix). The value
   --  has the bits of the plain call; the gradient is a central difference
   --  (one Richardson step) of the plain call; the wrap of an angle is
   --  removed from the difference. No seam. A is the first output (rho sin
   --  or the right ascension) and B the second (rho cos or the declination).
   package F is new Ricemath_Sky.Frames (Real, Sky);
   subtype Measured is F.Measured;
   subtype Propagated is F.Propagated;
   subtype Matrix is F.Matrix;

   function Geocentric_Observer
     (Latitude, Height_M : Measured; Corr : Matrix := F.U.No_Corr)
      return F.Pair;

   function Topocentric_Equatorial
     (Right_Ascension, Declination, Distance_Km, Latitude, Height_M,
      Local_Sidereal_Time : Measured; Corr : Matrix := F.U.No_Corr)
      return F.Pair;
end Ricemath_Sky.Parallax;
