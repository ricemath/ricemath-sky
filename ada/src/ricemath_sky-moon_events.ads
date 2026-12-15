with Ricemath_Sky.Types;
with Ricemath_Sky.Riseset;
generic
   type Real is digits <>;
   with package Sky is new Ricemath_Sky.Types (Real);
package Ricemath_Sky.Moon_Events
  with SPARK_Mode => Off  --  float arithmetic and a callback
is
   package Rs is new Ricemath_Sky.Riseset (Real, Sky);
   --  Hourly lunar search with altitude 0.7275*parallax - 0.5667 degrees.
   --  UT1 start days, delta_t seconds, latitude/longitude radians.
   --  First rise, transit and set in UT1 days; missing events are absent.
   --  Errors: jd_ut1_start, delta_t, latitude, longitude, then sampled
   --  jd_tt or jd_ut1. Body errors propagate unchanged; see Riseset.
   function Moon_Rise_Set
     (Jd_Ut1_Start, Delta_T, Latitude, Longitude : Real)
      return Rs.Events_Results.Result;
end Ricemath_Sky.Moon_Events;
