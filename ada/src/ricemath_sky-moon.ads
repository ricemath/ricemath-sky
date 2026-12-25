with Ricemath_Sky.Types;
with Ricemath_Sky.Frames;
generic
   type Real is digits <>;
   with package Sky is new Ricemath_Sky.Types (Real);
package Ricemath_Sky.Moon with SPARK_Mode => Off is  --  float math
   package F is new Ricemath_Sky.Frames (Real, Sky);
   package Position_Results is new F.Results (Sky.Moon_Position);
   --  Sixty longitude/distance and sixty latitude terms, plus additives.
   --  TT days to radians and km; parallax = asin(6378.14/distance).
   --  Error: jd_tt not finite or outside J2000 +/-365250 days.
   function Moon_Position (Jd_Tt : Real) return Position_Results.Result;
   --  Ellipsoid parallax correction of apparent RA and declination, radians.
   --  UT1 days, delta_t seconds, latitude/longitude radians, height_m metres.
   --  Errors in order: jd_ut1, delta_t, latitude, longitude, height_m,
   --  converted jd_tt. No refraction. Core parallax errors propagate.
   function Moon_Topocentric
     (Jd_Ut1, Delta_T, Latitude, Longitude, Height_M : Real)
      return F.Equatorial_Results.Result;
   --  Rotate the topocentric direction to azimuth and altitude, radians.
   --  Units and errors as Moon_Topocentric; no refraction.
   function Moon_Horizontal
     (Jd_Ut1, Delta_T, Latitude, Longitude, Height_M : Real)
      return F.Horizontal_Results.Result;

   --  Numbers with an uncertainty (a Measured for each real input in the
   --  order of the plain call, an optional correlation matrix). Same rules
   --  as Sun: the value has the bits of the plain call, the gradient is a
   --  central difference (one Richardson step) of the plain call, the wrap
   --  of an angle is removed from the difference. Moon_Horizontal raises
   --  Binding_Error "unavailable: ..." at the zenith when an input has
   --  std_dev > 0.
   subtype Measured is F.Measured;
   subtype Propagated is F.Propagated;
   subtype Matrix is F.Matrix;

   type Position_Propagated is record
      Longitude          : Propagated (1);
      Latitude           : Propagated (1);
      Distance           : Propagated (1);
      Parallax           : Propagated (1);
      Apparent_Longitude : Propagated (1);
      Right_Ascension    : Propagated (1);
      Declination        : Propagated (1);
   end record;

   function Moon_Position
     (Jd_Tt : Measured; Corr : Matrix := F.U.No_Corr)
      return Position_Propagated;

   --  A is the right ascension and B the declination.
   function Moon_Topocentric
     (Jd_Ut1, Delta_T, Latitude, Longitude, Height_M : Measured;
      Corr : Matrix := F.U.No_Corr) return F.Pair;

   --  A is the azimuth and B the altitude.
   function Moon_Horizontal
     (Jd_Ut1, Delta_T, Latitude, Longitude, Height_M : Measured;
      Corr : Matrix := F.U.No_Corr) return F.Pair;
end Ricemath_Sky.Moon;
