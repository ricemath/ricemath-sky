with Ricemath_Sky.Types;
with Ricemath_Sky.Riseset;
with Ricemath_Sky.Frames;
generic
   type Real is digits <>;
   with package Sky is new Ricemath_Sky.Types (Real);
package Ricemath_Sky.Sun_Events with SPARK_Mode => Off is  --  float math
   package Rs is new Ricemath_Sky.Riseset (Real, Sky);
   package F is new Ricemath_Sky.Frames (Real, Sky);
   --  Apparent Sun at t + delta_t/86400, standard altitude -50 arcminutes.
   --  UT1 start days, delta_t seconds, geodetic latitude and east longitude
   --  radians; returns first rise, transit and set as optional UT1 days.
   --  Errors in order: jd_ut1_start, delta_t, latitude, longitude;
   --  sampled UT1/TT and solar errors propagate. See Riseset for bounds.
   function Sun_Rise_Set
     (Jd_Ut1_Start, Delta_T, Latitude, Longitude : Real)
      return Rs.Events_Results.Result;
   --  Same hourly search with altitude degrees*(pi/180), where degrees
   --  is -6, -12 or -18 for civil, nautical or astronomical twilight.
   --  Units and errors are as Sun_Rise_Set; rise is dawn, set is dusk.
   function Twilight
     (Jd_Ut1_Start, Delta_T, Latitude, Longitude : Real; Kind : Sky.Twilight)
      return Rs.Events_Results.Result;
   --  First strictly later TT day at apparent solar longitude (radians,
   --  wrapped to [0,2*pi)). Scan 370 daily samples; bisect to 2**(-30)
   --  day or Real resolution. Check jd_tt then finite longitude; sampled
   --  solar errors propagate. No_Convergence if no crossing is bracketed.
   function Next_Solar_Longitude (Jd_Tt, Longitude : Real)
      return F.Real_Results.Result;
   --  Numbers with an uncertainty for Next_Solar_Longitude: a Measured for
   --  Jd_Tt and for Longitude and an optional correlation matrix. The
   --  start day only selects the event (slope 0); the longitude has the
   --  implicit slope 1/L' of the apparent solar longitude at the event.
   --  Binding_Error "unavailable: ..." when the selected event changes
   --  within 2 std_dev of the start day.
   subtype Measured is F.Measured;
   subtype Propagated is F.Propagated;
   subtype Matrix is F.Matrix;

   function Next_Solar_Longitude
     (Jd_Tt, Longitude : Measured; Corr : Matrix := F.U.No_Corr)
      return Propagated;

   --  TT seasonal event from month 3+3*k, day 1, at longitude k*pi/2.
   --  k=0..3 selects March, June, September, December. Errors: year
   --  outside -9999..9999, then k outside 0..3; calendar/search errors
   --  propagate, including a sampled TT day outside the solar model.
   function Equinox_Solstice (Year : Integer; K : Long_Long_Integer)
      return F.Real_Results.Result;
   type Day_Kind is (Normal, Polar_Day, Polar_Night);
   type Sun_Times_Values is record
      Sunrise, Noon, Sunset : Sky.Optional_Time;
      Civil_Dawn, Civil_Dusk : Sky.Optional_Time;
      Nautical_Dawn, Nautical_Dusk : Sky.Optional_Time;
      Astronomical_Dawn, Astronomical_Dusk : Sky.Optional_Time;
      Day_Length, Delta_T : Real;
      Kind : Day_Kind;
   end record;
   package Sun_Times_Results is new F.Results (Sun_Times_Values);
   --  Gregorian date, UTC offset including summer time in [-14,14] hours,
   --  latitude degrees north in [-90,90], longitude east in [-180,180].
   --  Optional_Time.Jd holds local clock hours here, not a Julian day.
   --  Errors: date, offset, latitude, longitude, then called model errors.
   --  Day_Length is hours; Delta_T is seconds; absent events stay absent.
   function Sun_Times
     (Year, Month, Day : Integer;
      Utc_Offset_Hours, Latitude_Deg, Longitude_Deg : Real)
      return Sun_Times_Results.Result;
end Ricemath_Sky.Sun_Events;
