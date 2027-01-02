--  Frames: the obliquity, the nutation, ecliptic, equatorial, horizontal and
--  galactic changes, the sidereal time and the angle between two directions.
--  All angles are in radians. Same checks and same order as src/frames.rs.
with Ricemath_Sky.Types;
with Ricemath_Sky.Uncertain;
generic
   type Real is digits <>;
   with package Sky is new Ricemath_Sky.Types (Real);
package Ricemath_Sky.Frames
  with SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   type Error_List is array (Positive range <>) of Error;
   --  Checks have no side effects. Return the first failure or Ok.
   function First (Es : Error_List) return Error;
   --  Shared input checks; return the named error or Ok.
   function Check_Jd (Name : String; Jd : Real) return Error;
   function Check_Finite (Name : String; V : Real) return Error;
   function Check_Latitude (Name : String; V : Real) return Error;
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

   package Real_Results is new Results (Real);
   package Equatorial_Results is new Results (Sky.Equatorial);
   package Ecliptic_Results is new Results (Sky.Ecliptic);
   package Horizontal_Results is new Results (Sky.Horizontal);
   package Hour_Angle_Results is new Results (Sky.Hour_Angle_Declination);
   package Nutation_Results is new Results (Sky.Nutation);
   package Galactic_Results is new Results (Sky.Galactic);

   --  Mean obliquity, radians. Input jd_tt in days. Error: jd_tt not finite
   --  or more than 365250 days from J2000.0.
   function Mean_Obliquity (Jd_Tt : Real) return Real_Results.Result;

   --  Batch form of Mean_Obliquity. Output has the length of the input table. An
   --  element with an invalid input is NaN in Output; the others are still
   --  computed. Bad_Index is the position (from 0) of the first invalid
   --  element, or -1; Fault is its error, or Ok.
   procedure Mean_Obliquity_Batch
     (Jd_Tt : Sky.Real_Array; Output : out Sky.Real_Array;
      Bad_Index : out Integer; Fault : out Error)
   with Pre => Output'Length = Jd_Tt'Length;

   --  Nutation in longitude and obliquity, radians (short series of five
   --  terms). Input jd_tt in days. Errors as Mean_Obliquity.
   function Nutation (Jd_Tt : Real) return Nutation_Results.Result;

   --  ra = atan2 (y, x), dec = atan2 (z, hypot (x, y)) of the rotated unit
   --  vector. Inputs in radians. Errors: longitude, latitude, obliquity.
   function Ecliptic_To_Equatorial
     (Longitude, Latitude, Obliquity : Real)
      return Equatorial_Results.Result;

   --  Inverse rotation. Errors: right_ascension, declination, obliquity.
   function Equatorial_To_Ecliptic
     (Right_Ascension, Declination, Obliquity : Real)
      return Ecliptic_Results.Result;

   --  Azimuth from the north towards the east, altitude, radians. Errors:
   --  hour_angle, declination, latitude.
   function Equatorial_To_Horizontal
     (Hour_Angle, Declination, Latitude : Real)
      return Horizontal_Results.Result;

   --  Inverse of the above. Errors: azimuth, altitude, latitude.
   function Horizontal_To_Equatorial
     (Azimuth, Altitude, Latitude : Real)
      return Hour_Angle_Results.Result;

   --  Angle between the vertical and the pole at the object, radians.
   --  Errors: hour_angle, declination, latitude.
   function Parallactic_Angle
     (Hour_Angle, Declination, Latitude : Real) return Real_Results.Result;

   --  Mean sidereal time at Greenwich, radians in [0, 2 pi). Input jd_ut1 in
   --  days. Error: jd_ut1.
   function Greenwich_Mean_Sidereal_Time
     (Jd_Ut1 : Real) return Real_Results.Result;

   --  Batch form of Greenwich_Mean_Sidereal_Time. Output has the length of the input table. An
   --  element with an invalid input is NaN in Output; the others are still
   --  computed. Bad_Index is the position (from 0) of the first invalid
   --  element, or -1; Fault is its error, or Ok.
   procedure Greenwich_Mean_Sidereal_Time_Batch
     (Jd_Ut1 : Sky.Real_Array; Output : out Sky.Real_Array;
      Bad_Index : out Integer; Fault : out Error)
   with Pre => Output'Length = Jd_Ut1'Length;

   --  Apparent sidereal time: mean time plus the equation of the equinoxes.
   --  Inputs in days. Errors: jd_ut1, then jd_tt.
   function Greenwich_Apparent_Sidereal_Time
     (Jd_Ut1, Jd_Tt : Real) return Real_Results.Result;

   --  Angle between two directions, radians in [0, pi]. Errors: ra1, dec1,
   --  ra2, dec2 in this order.
   function Angular_Separation
     (Ra1, Dec1, Ra2, Dec2 : Real) return Real_Results.Result;

   --  Precession of an equatorial direction between two epochs. Errors:
   --  right_ascension, declination, jd_tt_from, jd_tt_to.
   function Precess_Equatorial
     (Right_Ascension, Declination, Jd_Tt_From, Jd_Tt_To : Real)
      return Equatorial_Results.Result;

   --  Galactic longitude and latitude (J2000 pole). Errors:
   --  right_ascension, declination.
   function Equatorial_To_Galactic
     (Right_Ascension, Declination : Real) return Galactic_Results.Result;

   --  Inverse of the above. Errors: longitude, latitude.
   function Galactic_To_Equatorial
     (Longitude, Latitude : Real) return Equatorial_Results.Result;

   --  Numbers with an uncertainty: same names, a Measured (value, std_dev)
   --  for each real input in the order of the plain call, and an optional
   --  correlation matrix (the identity when it is left out). The value has
   --  the bits of the plain call; the std_dev uses the exact gradient of
   --  the same formulas and the full correlation matrix. A bad std_dev or
   --  correlation matrix, or a core error, raises Binding_Error. A gradient
   --  that is not finite for an input with a std_dev above 0 (the azimuth
   --  at the zenith) raises Binding_Error "unavailable: ...". The near_limit
   --  note names the first input whose value +- 2 std_dev leaves its range
   --  (an angle: -pi/2 .. pi/2 for a latitude or declination; a Julian day:
   --  365250 days around J2000.0). The wrap of an angle changes a value by
   --  a whole turn and no derivative; no function here has a seam.
   package U is new Ricemath_Sky.Uncertain (Real);
   subtype Measured is U.Measured;
   subtype Propagated is U.Propagated;
   subtype Matrix is U.Matrix;

   --  Two outputs, each with its own std_dev and gradient: A is the first
   --  output of the plain record (longitude, right ascension, azimuth, hour
   --  angle) and B the second.
   type Pair (N : Positive) is record
      A : Propagated (N);
      B : Propagated (N);
   end record;

   function Mean_Obliquity
     (Jd_Tt : Measured; Corr : Matrix := U.No_Corr) return Propagated;

   function Nutation
     (Jd_Tt : Measured; Corr : Matrix := U.No_Corr) return Pair;

   function Ecliptic_To_Equatorial
     (Longitude, Latitude, Obliquity : Measured; Corr : Matrix := U.No_Corr)
      return Pair;

   function Equatorial_To_Ecliptic
     (Right_Ascension, Declination, Obliquity : Measured;
      Corr : Matrix := U.No_Corr) return Pair;

   function Equatorial_To_Horizontal
     (Hour_Angle, Declination, Latitude : Measured;
      Corr : Matrix := U.No_Corr) return Pair;

   function Horizontal_To_Equatorial
     (Azimuth, Altitude, Latitude : Measured; Corr : Matrix := U.No_Corr)
      return Pair;

   function Parallactic_Angle
     (Hour_Angle, Declination, Latitude : Measured;
      Corr : Matrix := U.No_Corr) return Propagated;

   function Greenwich_Mean_Sidereal_Time
     (Jd_Ut1 : Measured; Corr : Matrix := U.No_Corr) return Propagated;

   function Greenwich_Apparent_Sidereal_Time
     (Jd_Ut1, Jd_Tt : Measured; Corr : Matrix := U.No_Corr)
      return Propagated;

   function Angular_Separation
     (Ra1, Dec1, Ra2, Dec2 : Measured; Corr : Matrix := U.No_Corr)
      return Propagated;

   function Precess_Equatorial
     (Right_Ascension, Declination, Jd_Tt_From, Jd_Tt_To : Measured;
      Corr : Matrix := U.No_Corr) return Pair;

   function Equatorial_To_Galactic
     (Right_Ascension, Declination : Measured; Corr : Matrix := U.No_Corr)
      return Pair;

   function Galactic_To_Equatorial
     (Longitude, Latitude : Measured; Corr : Matrix := U.No_Corr)
      return Pair;

end Ricemath_Sky.Frames;
