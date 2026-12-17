--  Rise, upper transit and set of any body within one UT1 day. The day is
--  [jd_ut1_start, jd_ut1_start + 1]. Twenty-five hourly samples bracket the
--  events, and bisection halves each bracket to 2^-30 day. Two crossings
--  inside one hour are not found. Same checks and same order as
--  src/riseset.rs.
with Ricemath_Sky.Types;
generic
   type Real is digits <>;
   with package Sky is new Ricemath_Sky.Types (Real);
package Ricemath_Sky.Riseset
  with SPARK_Mode => Off  --  float arithmetic and a callback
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

   package Body_Results is new Results (Sky.Body_State);
   package Events_Results is new Results (Sky.Day_Events);

   --  The first rise, upper transit and set of a body in the UT1 day that
   --  starts at Jd_Ut1_Start. At a UT1 time t, Body_At is called with the TT
   --  day t + delta_t / 86400. The hour angle is H = longitude + gast (t,
   --  t + delta_t / 86400) - right_ascension, reduced to (-pi, pi]. The
   --  rise is the first sample pair with g < 0 <= g, the set the first with
   --  g >= 0 > g, the transit the first with H < 0 <= H and a step below pi,
   --  where g is the altitude minus the standard altitude. Each bracket is
   --  halved while it is wider than 2^-30 day; the result is its middle.
   --  Inputs: UT1 Julian day, delta_t in seconds, latitude and east-positive
   --  longitude in radians. Errors in order: jd_ut1_start, delta_t,
   --  latitude, longitude (at most 2 pi in magnitude). No_Value when a body
   --  state is not finite or its declination exceeds pi/2. An error of
   --  Body_At is returned unchanged.
   function Rise_Transit_Set
     (Jd_Ut1_Start, Delta_T, Latitude, Longitude : Real;
      Body_At : not null access function (Jd_Tt : Real)
        return Body_Results.Result)
      return Events_Results.Result;

end Ricemath_Sky.Riseset;
