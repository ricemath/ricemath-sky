with Ricemath_Sky.Types;
with Ricemath_Sky.Frames;
generic
   type Real is digits <>;
   with package Sky is new Ricemath_Sky.Types (Real);
package Ricemath_Sky.Moon
  with SPARK_Mode => Off  --  float arithmetic and elementary functions
is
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
end Ricemath_Sky.Moon;
