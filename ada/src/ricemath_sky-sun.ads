with Ricemath_Sky.Types;
with Ricemath_Sky.Frames;
generic
   type Real is digits <>;
   with package Sky is new Ricemath_Sky.Types (Real);
package Ricemath_Sky.Sun
  with SPARK_Mode => Off  --  float arithmetic and elementary functions
is
   package F is new Ricemath_Sky.Frames (Real, Sky);
   package Position_Results is new F.Results (Sky.Sun_Position);
   --  Equation of centre through sin(3M). TT days to radians and au.
   --  Error: jd_tt not finite or outside J2000 +/-365250 days.
   function Sun_Position (Jd_Tt : Real) return Position_Results.Result;
   --  L0 - 0.0057183 degrees - RA + dpsi*cos(eps), radians (-pi, pi].
   --  TT days; errors as Sun_Position.
   function Equation_Of_Time (Jd_Tt : Real) return F.Real_Results.Result;
   --  GAST + longitude - RA, radians [0, 2 pi). UT1 days, delta_t seconds.
   --  Errors in order: jd_ut1, delta_t, finite longitude, converted jd_tt.
   function Sun_Hour_Angle (Jd_Ut1, Delta_T, Longitude : Real)
      return F.Real_Results.Result;
   --  Rotate the geocentric Sun to azimuth and altitude, radians.
   --  UT1 days, delta_t seconds, latitude/longitude radians; no refraction.
   --  Errors: jd_ut1, delta_t, latitude, longitude, then converted jd_tt.
   function Sun_Horizontal (Jd_Ut1, Delta_T, Latitude, Longitude : Real)
      return F.Horizontal_Results.Result;
end Ricemath_Sky.Sun;
