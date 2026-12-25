--  Planet apsides (perihelion, aphelion) and planetary transits across the
--  Sun. The crate has no planet theory: the caller gives the orbit or the
--  positions. Times are TT Julian days, angles radians, distances au. Same
--  checks, same order and same method as src/planet_events.rs.
--  Citation: source: none (no external source text was read);
--  locator: missing; read: none.
with Ricemath_Sky.Types;
with Ricemath_Sky.Frames;
generic
   type Real is digits <>;
   with package Sky is new Ricemath_Sky.Types (Real);
package Ricemath_Sky.Planet_Events
  with SPARK_Mode => Off  --  float arithmetic and callbacks
is

   package F is new Ricemath_Sky.Frames (Real, Sky);

   type Apsis is (Perihelion, Aphelion);

   --  Mean elements of an elliptic orbit. Mean_Motion is in radians per day.
   type Orbit is record
      Epoch_Jd_Tt     : Real;
      Mean_Anomaly    : Real;
      Mean_Motion     : Real;
      Semi_Major_Axis : Real;
      Eccentricity    : Real;
   end record;

   type Apsis_Event is record
      Jd_Tt    : Real;
      Distance : Real;
   end record;

   --  A geocentric place of the Sun or of a planet.
   type Sky_Position is record
      Right_Ascension : Real;
      Declination     : Real;
      Distance        : Real;
   end record;

   --  The window (at most 30 days) and the radii of the bodies.
   type Transit_Query is record
      Jd_Tt_Start      : Real;
      Jd_Tt_End        : Real;
      Sun_Radius_Km    : Real;
      Planet_Radius_Km : Real;
   end record;

   --  Found is False when there is no transit. Has_Interior is False for a
   --  grazing transit. The other fields have a meaning only when set.
   type Transit is record
      Found            : Boolean := False;
      Has_Interior     : Boolean := False;
      Exterior_Ingress : Real := 0.0;
      Interior_Ingress : Real := 0.0;
      Greatest         : Real := 0.0;
      Interior_Egress  : Real := 0.0;
      Exterior_Egress  : Real := 0.0;
      Min_Separation   : Real := 0.0;
   end record;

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

   package Apsis_Results is new Results (Apsis_Event);
   package Distance_Results is new Results (Real);
   package Position_Results is new Results (Sky_Position);
   package Transit_Results is new Results (Transit);

   --  The first apsis at or after Jd_Tt of a two-body (Kepler) orbit.
   function Next_Apsis_Kepler
     (Jd_Tt : Real; Kind : Apsis; Elements : Orbit)
      return Apsis_Results.Result;

   --  Numbers with an uncertainty for Next_Apsis_Kepler: a Measured for
   --  Jd_Tt and for each element, in the order jd_tt, epoch_jd_tt,
   --  mean_anomaly, mean_motion, semi_major_axis, eccentricity, and an
   --  optional correlation matrix. The values have the bits of the plain
   --  call. The time has the note Unavailable (Value raises) where it jumps
   --  by one orbital period within 2 std_dev of the apsis.
   subtype Measured is F.Measured;
   subtype Propagated is F.Propagated;
   subtype Matrix is F.Matrix;

   type Orbit_Measured is record
      Epoch_Jd_Tt     : Measured;
      Mean_Anomaly    : Measured;
      Mean_Motion     : Measured;
      Semi_Major_Axis : Measured;
      Eccentricity    : Measured;
   end record;

   type Apsis_Propagated is record
      Jd_Tt    : Propagated (6);
      Distance : Propagated (6);
   end record;

   function Next_Apsis_Kepler
     (Jd_Tt    : Measured;
      Kind     : Apsis;
      Elements : Orbit_Measured;
      Corr     : Matrix := F.U.No_Corr)
      return Apsis_Propagated;

   --  The first apsis at or after Jd_Tt as the extremum of the distance that
   --  Distance_Au gives. Step_Days is in (0, 10000]. An error of Distance_Au
   --  is returned unchanged.
   function Next_Apsis_Search
     (Jd_Tt       : Real;
      Kind        : Apsis;
      Step_Days   : Real;
      Distance_Au : not null access function (Jd_Tt : Real)
        return Distance_Results.Result)
      return Apsis_Results.Result;

   --  The geocentric transit of a planet across the Sun in a time window.
   --  An error of Sun or Planet is returned unchanged.
   function Planet_Transit_Search
     (Query  : Transit_Query;
      Sun    : not null access function (Jd_Tt : Real)
        return Position_Results.Result;
      Planet : not null access function (Jd_Tt : Real)
        return Position_Results.Result)
      return Transit_Results.Result;

end Ricemath_Sky.Planet_Events;
