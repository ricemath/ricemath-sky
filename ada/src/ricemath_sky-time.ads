--  Time: the Julian day of a calendar date and back, delta T, the change
--  between UT1 and TT, the weekday, the ordinal day, Easter and Unix time.
--  The calendar is the proleptic Gregorian calendar with astronomical year
--  numbers. Same checks and same order as src/time.rs.
with Ricemath_Sky.Types;
generic
   type Real is digits <>;
   with package Sky is new Ricemath_Sky.Types (Real);
package Ricemath_Sky.Time
  with SPARK_Mode => Off  --  float arithmetic
is

   --  Error delta_t if non-finite or above 1e6 seconds in magnitude.
   function Check_Delta_T (V : Real) return Error;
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

   type Month_Day is record
      Month : Positive;
      Day   : Positive;
   end record;

   package Real_Results is new Results (Real);
   package Date_Results is new Results (Sky.Calendar_Date);
   package Count_Results is new Results (Natural);
   package Month_Day_Results is new Results (Month_Day);

   --  JD = JDN (year, month, floor (day)) - 1/2 + (day - floor (day)).
   --  Inputs: year in -9999 .. 9999, month in 1 .. 12, day with its
   --  fraction. Errors in order: year, month, day.
   function Julian_Day
     (Year : Integer; Month : Integer; Day : Real)
      return Real_Results.Result;

   --  Calendar date of a Julian day by integer arithmetic. Input jd in days.
   --  Error: jd (finite, in the years -9999 .. 9999).
   function Calendar_Date (Jd : Real) return Date_Results.Result;

   --  TT - UT1 in seconds at a decimal year, by the polynomial segments
   --  from 1900 to 2050 and parabolas outside. Error: year (finite, in
   --  [-9999, 9999]).
   function Delta_T (Year : Real) return Real_Results.Result;

   --  jd_ut1 + delta_t / 86400, in days. Errors: jd_ut1, delta_t (seconds,
   --  at most 1e6 in magnitude).
   function Tt_From_Ut1 (Jd_Ut1, Delta_T : Real) return Real_Results.Result;

   --  jd_tt - delta_t / 86400, in days. Errors: jd_tt, delta_t.
   function Ut1_From_Tt (Jd_Tt, Delta_T : Real) return Real_Results.Result;

   --  Weekday, Sunday = 0 .. Saturday = 6, from floor (jd + 1.5) mod 7.
   --  Error: jd as for Calendar_Date.
   function Day_Of_Week (Jd : Real) return Count_Results.Result;

   --  Ordinal day in 1 .. 366. Errors: year, month, day as for Julian_Day.
   function Day_Of_Year
     (Year : Integer; Month : Integer; Day : Integer)
      return Count_Results.Result;

   --  Gregorian Easter Sunday by the integer computus. Error: year (in
   --  1583 .. 9999).
   function Gregorian_Easter (Year : Integer) return Month_Day_Results.Result;

   --  2440587.5 + seconds / 86400, in days. Unix seconds, no leap seconds.
   --  Error: seconds (finite, in the calendar years).
   function Jd_From_Unix (Seconds : Real) return Real_Results.Result;

   --  (jd - 2440587.5) * 86400, in seconds. Error: jd as for Calendar_Date.
   function Unix_From_Jd (Jd : Real) return Real_Results.Result;

end Ricemath_Sky.Time;
